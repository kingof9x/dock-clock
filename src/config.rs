//! The settings file: a small, forgiving subset of TOML.
//!
//! Settings at the top apply to every clock. Each `[[clock]]` section adds a clock and can
//! override any of them. Anything that can't be understood is reported as a warning and the
//! default is used, so a typo never stops the clock from showing.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// White on a dark Windows theme, near-black on a light one.
    Auto,
    Rgb(u8, u8, u8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    /// Empty for this PC's time zone. Otherwise a Windows name ("GMT Standard Time") or an
    /// IANA name ("Europe/London").
    pub timezone: String,
    /// Optional text shown before the date, such as a city name.
    pub label: String,
    /// Windows time format, such as "h:mm tt" or "HH:mm". Empty follows Windows settings.
    pub time_format: String,
    /// Windows date format, such as "dddd, MMMM d" or "M/d/yyyy". Empty hides the date.
    pub date_format: String,
    pub position: Position,
    pub offset: i32,
    pub font: String,
    /// Height of the time's digits as a percentage of the Dock's height.
    pub time_size: i32,
    /// Height of the date's digits as a percentage of the Dock's height.
    pub date_size: i32,
    pub time_weight: i32,
    pub date_weight: i32,
    pub color: Color,
    /// How solid the date and label are, 0 to 100.
    pub date_opacity: i32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            timezone: String::new(),
            label: String::new(),
            time_format: String::new(),
            date_format: "dddd, MMMM d".into(),
            position: Position::Right,
            offset: 0,
            font: "Segoe UI Variable Display".into(),
            time_size: 62,
            date_size: 28,
            time_weight: 600,
            date_weight: 400,
            color: Color::Auto,
            date_opacity: 75,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub clocks: Vec<Clock>,
    /// Space between the Dock's edge and the nearest clock, in pixels.
    pub margin: i32,
    /// Space between clocks that share a position, in pixels.
    pub gap: i32,
    pub warnings: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            clocks: vec![Clock::default()],
            margin: 8,
            gap: 16,
            warnings: Vec::new(),
        }
    }
}

/// Written to the settings file the first time the app runs.
pub const DEFAULT_TEXT: &str = r##"# Dock Clock settings. Save this file and the clock updates straight away.
# Lines starting with # are notes and are ignored.

# ---- Settings for every clock ----

# Time format. Leave empty ("") to follow your Windows 12/24-hour setting.
#   "h:mm tt"  ->  3:42 PM        "HH:mm"  ->  15:42
time_format = ""

# Date format. Leave empty ("") to hide the date.
#   "dddd, MMMM d"  ->  Sunday, December 6
#   "ddd, MMM d"    ->  Sun, Dec 6
#   "M/d/yyyy"      ->  12/6/2026
#   "d/M/yyyy"      ->  6/12/2026
#   "yyyy-MM-dd"    ->  2026-12-06
date_format = "dddd, MMMM d"

# How tall the digits are, as a percentage of the Dock's height.
time_size = 62
date_size = 28

# Font and boldness (400 = regular, 600 = semibold, 700 = bold).
font = "Segoe UI Variable Display"
time_weight = 600
date_weight = 400

# "auto" follows the Windows light/dark setting. Or use "white", "black" or "#RRGGBB".
color = "auto"

# How solid the date is, 0 to 100.
date_opacity = 75

# Pixels between the Dock's edge and the nearest clock, and between neighbouring clocks.
margin = 8
gap = 16

# ---- The clocks ----
# Each [[clock]] section is one clock. Any setting above can be repeated inside a section to
# change it for that clock only.
#   position = "left", "center" or "right". Clocks that share a position sit side by side.
#   offset   = pixels to nudge this clock right (negative moves it left).

[[clock]]
position = "right"
offset = 0

# More clocks for other time zones: remove the # marks below and edit.
# timezone takes names like "Europe/London", "America/New_York" or "Asia/Tokyo".
# label is shown before the date.

# [[clock]]
# timezone = "Europe/London"
# label = "London"
# date_format = "ddd"
# position = "right"

# [[clock]]
# timezone = "Asia/Tokyo"
# label = "Tokyo"
# date_format = "ddd"
# position = "right"
"##;

pub fn parse(text: &str) -> Config {
    let mut config = Config {
        clocks: Vec::new(),
        ..Config::default()
    };
    let mut base = Clock::default();
    let mut current: Option<Clock> = None;

    // Notepad and others may put an invisible marker at the very start of the file.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);

    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with('[') {
            let header = strip_comment(line);
            if header == "[[clock]]" {
                if let Some(done) = current.take() {
                    config.clocks.push(done);
                }
                current = Some(base.clone());
            } else {
                config.warnings.push(format!(
                    "Line {line_no}: unknown section {header}. Use [[clock]]."
                ));
            }
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            config
                .warnings
                .push(format!("Line {line_no}: expected name = value."));
            continue;
        };
        let key = key.trim();
        let value = match parse_value(value) {
            Ok(v) => v,
            Err(e) => {
                config.warnings.push(format!("Line {line_no}: {e}"));
                continue;
            }
        };

        let result = match (key, &mut current) {
            ("margin", None) => int(&value, -10_000, 10_000).map(|v| config.margin = v),
            ("gap", None) => int(&value, -10_000, 10_000).map(|v| config.gap = v),
            ("margin" | "gap", Some(_)) => Err(format!(
                "{key} goes at the top of the file, above the first [[clock]]."
            )),
            (_, Some(clock)) => apply(clock, key, &value),
            (_, None) => apply(&mut base, key, &value),
        };
        if let Err(e) = result {
            config.warnings.push(format!("Line {line_no}: {e}"));
        }
    }

    if let Some(done) = current.take() {
        config.clocks.push(done);
    }
    if config.clocks.is_empty() {
        config.clocks.push(base);
    }
    config
}

fn apply(clock: &mut Clock, key: &str, value: &str) -> Result<(), String> {
    match key {
        "timezone" => clock.timezone = value.to_string(),
        "label" => clock.label = value.to_string(),
        "time_format" => clock.time_format = value.to_string(),
        "date_format" => clock.date_format = value.to_string(),
        "font" => clock.font = value.to_string(),
        "position" => {
            clock.position = match value.to_ascii_lowercase().as_str() {
                "left" => Position::Left,
                "center" | "centre" | "middle" => Position::Center,
                "right" => Position::Right,
                _ => {
                    return Err(format!(
                        "position \"{value}\" should be left, center or right."
                    ));
                }
            }
        }
        "offset" => clock.offset = int(value, -100_000, 100_000)?,
        "time_size" => clock.time_size = int(value, 5, 200)?,
        "date_size" => clock.date_size = int(value, 5, 200)?,
        "time_weight" => clock.time_weight = int(value, 100, 900)?,
        "date_weight" => clock.date_weight = int(value, 100, 900)?,
        "date_opacity" => clock.date_opacity = int(value, 0, 100)?,
        "color" | "colour" => clock.color = color(value)?,
        _ => return Err(format!("unknown setting \"{key}\".")),
    }
    Ok(())
}

/// Returns the text of a value: the inside of a quoted string, or a bare word such as a number.
fn parse_value(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('"') {
        let Some(end) = rest.find('"') else {
            return Err("missing closing quote.".into());
        };
        let after = rest[end + 1..].trim();
        if !after.is_empty() && !after.starts_with('#') {
            return Err("unexpected text after the closing quote.".into());
        }
        return Ok(rest[..end].to_string());
    }

    let bare = strip_comment(raw);
    if bare.is_empty() {
        return Err("missing value.".into());
    }
    Ok(bare.to_string())
}

fn strip_comment(s: &str) -> &str {
    s.split('#').next().unwrap_or("").trim()
}

fn int(value: &str, min: i32, max: i32) -> Result<i32, String> {
    match value.trim().parse::<i32>() {
        Ok(v) if (min..=max).contains(&v) => Ok(v),
        Ok(v) => Err(format!("{v} should be between {min} and {max}.")),
        Err(_) => Err(format!("\"{value}\" should be a whole number.")),
    }
}

fn color(value: &str) -> Result<Color, String> {
    let v = value.trim().to_ascii_lowercase();
    match v.as_str() {
        "auto" | "" => return Ok(Color::Auto),
        "white" => return Ok(Color::Rgb(255, 255, 255)),
        "black" => return Ok(Color::Rgb(0, 0, 0)),
        _ => {}
    }
    let hex = v.strip_prefix('#').unwrap_or(&v);
    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        let n = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
        return Ok(Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
    }
    Err(format!(
        "color \"{value}\" should be auto, white, black or #RRGGBB."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_gives_one_default_clock_and_no_warnings() {
        let config = parse(DEFAULT_TEXT);
        assert_eq!(config.warnings, Vec::<String>::new());
        assert_eq!(config, Config::default());
    }

    #[test]
    fn a_leading_byte_order_mark_is_ignored() {
        let config = parse(&format!("\u{feff}{DEFAULT_TEXT}"));
        assert_eq!(config, Config::default());
    }

    #[test]
    fn empty_file_gives_one_default_clock() {
        assert_eq!(parse(""), Config::default());
    }

    #[test]
    fn top_settings_apply_to_every_clock_and_sections_override() {
        let config = parse(
            r##"
            date_format = "d/M/yyyy"   # day first
            color = "#FF8000"
            gap = 30

            [[clock]]
            position = "left"

            [[clock]]
            timezone = "Europe/London"
            label = "London"
            date_format = "ddd"
            offset = -12
            "##,
        );
        assert_eq!(config.warnings, Vec::<String>::new());
        assert_eq!(config.gap, 30);
        assert_eq!(config.clocks.len(), 2);

        let first = &config.clocks[0];
        assert_eq!(first.date_format, "d/M/yyyy");
        assert_eq!(first.position, Position::Left);
        assert_eq!(first.color, Color::Rgb(255, 128, 0));
        assert_eq!(first.timezone, "");

        let second = &config.clocks[1];
        assert_eq!(second.timezone, "Europe/London");
        assert_eq!(second.label, "London");
        assert_eq!(second.date_format, "ddd");
        assert_eq!(second.offset, -12);
        assert_eq!(second.position, Position::Right);
        assert_eq!(second.color, Color::Rgb(255, 128, 0));
    }

    #[test]
    fn quoted_values_may_contain_hash_and_literal_text() {
        let config = parse("date_format = \"'Week' # ddd\"");
        assert_eq!(config.warnings, Vec::<String>::new());
        assert_eq!(config.clocks[0].date_format, "'Week' # ddd");
    }

    #[test]
    fn empty_date_format_is_allowed() {
        let config = parse("date_format = \"\"");
        assert_eq!(config.warnings, Vec::<String>::new());
        assert_eq!(config.clocks[0].date_format, "");
    }

    #[test]
    fn mistakes_become_warnings_and_defaults_are_kept() {
        let config = parse(
            "time_size = huge\nposition = \"top\"\nwibble = 1\ncolor = \"#12\"\nfont = \"Arial\nnonsense\n[other]\n",
        );
        assert_eq!(config.warnings.len(), 7);
        assert!(config.warnings[0].starts_with("Line 1:"));
        assert_eq!(config.clocks, vec![Clock::default()]);
    }

    #[test]
    fn out_of_range_numbers_are_rejected() {
        let config = parse("time_size = 0\ndate_opacity = 101");
        assert_eq!(config.warnings.len(), 2);
        assert_eq!(config.clocks[0].time_size, Clock::default().time_size);
    }

    #[test]
    fn margin_inside_a_clock_is_a_warning() {
        let config = parse("[[clock]]\nmargin = 3");
        assert_eq!(config.warnings.len(), 1);
        assert_eq!(config.margin, Config::default().margin);
    }

    #[test]
    fn named_colors() {
        assert_eq!(color("White"), Ok(Color::Rgb(255, 255, 255)));
        assert_eq!(color("black"), Ok(Color::Rgb(0, 0, 0)));
        assert_eq!(color("auto"), Ok(Color::Auto));
        assert_eq!(color("0a0B0c"), Ok(Color::Rgb(10, 11, 12)));
    }
}
