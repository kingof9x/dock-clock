//! The saved settings: a small, forgiving subset of TOML.
//!
//! Settings at the top apply to every clock. Each `[[clock]]` section adds a clock and can
//! override any of them. Anything that can't be understood is reported as a warning and the
//! default is used, so a damaged file never stops the clock from showing.
//!
//! The file is written by the settings page in Command Palette. It can also be edited by hand.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Left,
    Center,
    Right,
}

impl Position {
    pub fn as_str(self) -> &'static str {
        match self {
            Position::Left => "left",
            Position::Center => "center",
            Position::Right => "right",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "left" => Some(Position::Left),
            "center" | "centre" | "middle" => Some(Position::Center),
            "right" => Some(Position::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// White on a dark Windows theme, near-black on a light one.
    Auto,
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn from_name(value: &str) -> Option<Self> {
        let v = value.trim().to_ascii_lowercase();
        match v.as_str() {
            "auto" | "" => return Some(Color::Auto),
            "white" => return Some(Color::Rgb(255, 255, 255)),
            "black" => return Some(Color::Rgb(0, 0, 0)),
            _ => {}
        }
        let hex = v.strip_prefix('#').unwrap_or(&v);
        if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let n = u32::from_str_radix(hex, 16).ok()?;
            return Some(Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
        }
        None
    }

    pub fn name(self) -> String {
        match self {
            Color::Auto => "auto".into(),
            Color::Rgb(r, g, b) => format!("#{r:02X}{g:02X}{b:02X}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    /// Clocks that are switched off keep their settings but are not shown.
    pub enabled: bool,
    /// Empty for this PC's time zone. Otherwise a place as the user typed it, such as
    /// "Hawaii", "Eastern", "Europe/London" or "Tokyo Standard Time".
    pub timezone: String,
    /// The name shown under the time. Empty picks one automatically: this PC's time zone
    /// name, or the place as typed.
    pub label: String,
    /// Windows time format, such as "h:mm tt" or "HH:mm". Empty follows Windows settings.
    pub time_format: String,
    /// Windows date format, such as "dddd, MMMM d" or "M/d/yyyy". Empty hides the date. Only
    /// the first clock shows a date.
    pub date_format: String,
    pub position: Position,
    pub offset: i32,
    pub font: String,
    /// Height of the time's digits as a percentage of the Dock's height.
    pub time_size: i32,
    /// Height of the date's digits as a percentage of the Dock's height.
    pub date_size: i32,
    /// Height of the digits in the name under the time, as a percentage of the Dock's height.
    pub label_size: i32,
    pub time_weight: i32,
    pub date_weight: i32,
    pub color: Color,
    /// How solid the date and label are, 0 to 100.
    pub date_opacity: i32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            enabled: true,
            timezone: String::new(),
            label: String::new(),
            time_format: String::new(),
            date_format: "dddd, MMMM d".into(),
            position: Position::Right,
            offset: 0,
            font: "Segoe UI Variable Display".into(),
            time_size: 50,
            date_size: 28,
            label_size: 20,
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
    /// Whether each clock shows its time zone name under the time.
    pub show_zone_names: bool,
    pub warnings: Vec<String>,
}

/// How many clocks the settings page offers.
pub const CLOCK_COUNT: usize = 3;

impl Default for Config {
    /// One clock for this PC, plus two more that are ready to switch on.
    fn default() -> Self {
        let extra = |timezone: &str| Clock {
            enabled: false,
            timezone: timezone.into(),
            ..Clock::default()
        };
        Self {
            clocks: vec![Clock::default(), extra("London"), extra("Tokyo")],
            margin: 8,
            gap: 16,
            show_zone_names: true,
            warnings: Vec::new(),
        }
    }
}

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
            ("show_zone_names", None) => boolean(&value).map(|v| config.show_zone_names = v),
            ("margin" | "gap" | "show_zone_names", Some(_)) => Err(format!(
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

/// Writes the settings out in full, one `[[clock]]` section per clock.
pub fn to_text(config: &Config) -> String {
    let mut out = String::from(
        "# Dock Clock settings. Change these in Command Palette: Settings > Extensions > Dock Clock.\n\n",
    );
    out.push_str(&format!("margin = {}\n", config.margin));
    out.push_str(&format!("gap = {}\n", config.gap));
    out.push_str(&format!("show_zone_names = {}\n", config.show_zone_names));
    for clock in &config.clocks {
        out.push_str("\n[[clock]]\n");
        out.push_str(&format!("enabled = {}\n", clock.enabled));
        out.push_str(&format!("timezone = {}\n", quote(&clock.timezone)));
        out.push_str(&format!("label = {}\n", quote(&clock.label)));
        out.push_str(&format!("time_format = {}\n", quote(&clock.time_format)));
        out.push_str(&format!("date_format = {}\n", quote(&clock.date_format)));
        out.push_str(&format!("position = \"{}\"\n", clock.position.as_str()));
        out.push_str(&format!("offset = {}\n", clock.offset));
        out.push_str(&format!("font = {}\n", quote(&clock.font)));
        out.push_str(&format!("time_size = {}\n", clock.time_size));
        out.push_str(&format!("date_size = {}\n", clock.date_size));
        out.push_str(&format!("label_size = {}\n", clock.label_size));
        out.push_str(&format!("time_weight = {}\n", clock.time_weight));
        out.push_str(&format!("date_weight = {}\n", clock.date_weight));
        out.push_str(&format!("color = \"{}\"\n", clock.color.name()));
        out.push_str(&format!("date_opacity = {}\n", clock.date_opacity));
    }
    out
}

/// Double quotes can't be stored, so they are swapped for single quotes.
fn quote(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if c == '"' { '\'' } else { c })
        .collect();
    format!("\"{clean}\"")
}

fn apply(clock: &mut Clock, key: &str, value: &str) -> Result<(), String> {
    match key {
        "enabled" => clock.enabled = boolean(value)?,
        "timezone" => clock.timezone = value.to_string(),
        "label" => clock.label = value.to_string(),
        "time_format" => clock.time_format = value.to_string(),
        "date_format" => clock.date_format = value.to_string(),
        "font" => clock.font = value.to_string(),
        "position" => {
            clock.position = Position::from_name(value)
                .ok_or_else(|| format!("position \"{value}\" should be left, center or right."))?
        }
        "offset" => clock.offset = int(value, -100_000, 100_000)?,
        "time_size" => clock.time_size = int(value, 5, 200)?,
        "date_size" => clock.date_size = int(value, 5, 200)?,
        "label_size" => clock.label_size = int(value, 5, 200)?,
        "time_weight" => clock.time_weight = int(value, 100, 900)?,
        "date_weight" => clock.date_weight = int(value, 100, 900)?,
        "date_opacity" => clock.date_opacity = int(value, 0, 100)?,
        "color" | "colour" => {
            clock.color = Color::from_name(value).ok_or_else(|| {
                format!("color \"{value}\" should be auto, white, black or #RRGGBB.")
            })?
        }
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

fn boolean(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("\"{value}\" should be true or false.")),
    }
}

fn int(value: &str, min: i32, max: i32) -> Result<i32, String> {
    match value.trim().parse::<i32>() {
        Ok(v) if (min..=max).contains(&v) => Ok(v),
        Ok(v) => Err(format!("{v} should be between {min} and {max}.")),
        Err(_) => Err(format!("\"{value}\" should be a whole number.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_survive_being_written_and_read_back() {
        let config = Config::default();
        assert_eq!(parse(&to_text(&config)), config);
        assert_eq!(config.clocks.len(), CLOCK_COUNT);
        assert!(config.clocks[0].enabled);
        assert!(!config.clocks[1].enabled);
    }

    #[test]
    fn changed_settings_survive_being_written_and_read_back() {
        let mut config = Config {
            margin: -4,
            gap: 40,
            show_zone_names: false,
            ..Config::default()
        };
        config.clocks[1] = Clock {
            enabled: true,
            timezone: "Europe/London".into(),
            label: "Head office".into(),
            time_format: "HH:mm".into(),
            date_format: "'Week' # ddd".into(),
            position: Position::Center,
            offset: -25,
            font: "Consolas".into(),
            time_size: 80,
            date_size: 20,
            label_size: 15,
            time_weight: 700,
            date_weight: 300,
            color: Color::Rgb(255, 128, 0),
            date_opacity: 40,
        };
        assert_eq!(parse(&to_text(&config)), config);
    }

    #[test]
    fn double_quotes_are_swapped_so_the_file_stays_readable() {
        let mut config = Config::default();
        config.clocks[0].label = "The \"big\" one".into();
        let back = parse(&to_text(&config));
        assert_eq!(back.warnings, Vec::<String>::new());
        assert_eq!(back.clocks[0].label, "The 'big' one");
    }

    #[test]
    fn a_leading_byte_order_mark_is_ignored() {
        let text = format!("\u{feff}{}", to_text(&Config::default()));
        assert_eq!(parse(&text), Config::default());
    }

    #[test]
    fn empty_file_gives_one_default_clock() {
        let config = parse("");
        assert_eq!(config.warnings, Vec::<String>::new());
        assert_eq!(config.clocks, vec![Clock::default()]);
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
            enabled = false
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
        assert!(first.enabled);

        let second = &config.clocks[1];
        assert_eq!(second.timezone, "Europe/London");
        assert_eq!(second.label, "London");
        assert_eq!(second.date_format, "ddd");
        assert_eq!(second.offset, -12);
        assert_eq!(second.position, Position::Right);
        assert_eq!(second.color, Color::Rgb(255, 128, 0));
        assert!(!second.enabled);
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
            "time_size = huge\nposition = \"top\"\nwibble = 1\ncolor = \"#12\"\nfont = \"Arial\nnonsense\n[other]\nenabled = maybe\n",
        );
        assert_eq!(config.warnings.len(), 8);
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
    fn colors_by_name_and_code() {
        assert_eq!(Color::from_name("White"), Some(Color::Rgb(255, 255, 255)));
        assert_eq!(Color::from_name("black"), Some(Color::Rgb(0, 0, 0)));
        assert_eq!(Color::from_name("auto"), Some(Color::Auto));
        assert_eq!(Color::from_name("0a0B0c"), Some(Color::Rgb(10, 11, 12)));
        assert_eq!(Color::from_name("#12"), None);
        assert_eq!(Color::Rgb(10, 11, 12).name(), "#0A0B0C");
    }
}
