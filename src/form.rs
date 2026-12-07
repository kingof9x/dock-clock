//! The settings form shown in Command Palette, as an Adaptive Card.
//!
//! `card` turns the saved settings into a form. `apply` turns a submitted form back into
//! settings. Neither touches Windows, so both are covered by ordinary tests.
//!
//! Picker values are short keys with no commas: the card format uses a comma to separate
//! several picked values, so a value such as "dddd, MMMM d" comes back empty.

use serde_json::{Map, Value, json};

use crate::config::{CLOCK_COUNT, Clock, Color, Config, Position};

/// A time zone Windows knows: its Windows name and its friendly description.
pub struct Zone {
    pub id: String,
    pub name: String,
}

/// Picker key, saved format, text shown.
const TIME_FORMATS: &[(&str, &str, &str)] = &[
    ("windows", "", "Follow my Windows setting"),
    ("12", "h:mm tt", "12-hour: 3:42 PM"),
    ("24", "HH:mm", "24-hour: 15:42"),
];

const DATE_FORMATS: &[(&str, &str, &str)] = &[
    ("long", "dddd, MMMM d", "Sunday, December 6"),
    ("short", "ddd, MMM d", "Sun, Dec 6"),
    ("weekday", "dddd", "Sunday"),
    ("mdy", "M/d/yyyy", "12/6/2026 (month/day/year)"),
    ("dmy", "d/M/yyyy", "6/12/2026 (day/month/year)"),
    ("iso", "yyyy-MM-dd", "2026-12-06"),
    ("none", "", "No date"),
];

const WEIGHTS: &[(&str, &str)] = &[
    ("300", "Light"),
    ("400", "Regular"),
    ("600", "Semibold"),
    ("700", "Bold"),
];

const COLORS: &[(&str, &str)] = &[
    ("auto", "Match Windows light or dark"),
    ("white", "White"),
    ("black", "Black"),
    ("custom", "Custom"),
];

const POSITIONS: &[(&str, &str)] = &[("left", "Left"), ("center", "Middle"), ("right", "Right")];

/// Builds the form for the given settings.
///
/// `describe` says which time zone a typed place name matches, or `None` if it matches
/// nothing. `saved` adds a confirmation line at the top, and `problems` lists anything from
/// the last save that could not be used.
pub fn card(
    config: &Config,
    describe: &dyn Fn(&str) -> Option<String>,
    saved: bool,
    problems: &[String],
) -> Value {
    let clocks = padded(config);
    let shared = &clocks[0];
    let mut body = Vec::new();

    if saved && problems.is_empty() {
        body.push(
            json!({ "type": "TextBlock", "text": "Saved.", "color": "good", "weight": "bolder" }),
        );
    }
    for problem in problems.iter().chain(&config.warnings) {
        body.push(
            json!({ "type": "TextBlock", "text": problem, "color": "attention", "wrap": true }),
        );
    }

    body.push(heading("Time and date"));
    let time_key = format_key(TIME_FORMATS, &shared.time_format);
    let date_key = format_key(DATE_FORMATS, &shared.date_format);
    body.push(row(
        choice(
            "time_format",
            "Time format",
            time_key,
            &format_choices(TIME_FORMATS),
        ),
        choice(
            "date_format",
            "Date format",
            date_key,
            &format_choices(DATE_FORMATS),
        ),
    ));
    body.push(row(
        text(
            "time_format_custom",
            "Custom time format",
            if time_key == "custom" {
                &shared.time_format
            } else {
                ""
            },
            "Only used when Time format is Custom",
        ),
        text(
            "date_format_custom",
            "Custom date format",
            if date_key == "custom" {
                &shared.date_format
            } else {
                ""
            },
            "Only used when Date format is Custom",
        ),
    ));
    body.push(json!({
        "type": "Input.Toggle",
        "id": "show_zone_names",
        "title": "Show the time zone name under each clock",
        "value": config.show_zone_names.to_string(),
    }));

    body.push(heading("Look"));
    body.push(row(
        number(
            "time_size",
            "Time size (% of Dock height)",
            shared.time_size,
            5,
            200,
        ),
        number(
            "label_size",
            "Name size (% of Dock height)",
            shared.label_size,
            5,
            200,
        ),
    ));
    let weight = shared.time_weight.to_string();
    body.push(row(
        text("font", "Font", &shared.font, "Segoe UI Variable Display"),
        choice(
            "time_weight",
            "Time boldness",
            &weight,
            &with_extra(WEIGHTS, &weight),
        ),
    ));
    let (color_key, color_custom) = match shared.color {
        Color::Auto => ("auto", String::new()),
        Color::Rgb(255, 255, 255) => ("white", String::new()),
        Color::Rgb(0, 0, 0) => ("black", String::new()),
        other => ("custom", other.name()),
    };
    body.push(row(
        choice("color", "Color", color_key, &owned(COLORS)),
        text(
            "color_custom",
            "Custom color",
            &color_custom,
            "#FF8800, only used when Color is Custom",
        ),
    ));
    body.push(row(
        number(
            "date_size",
            "Date size (% of Dock height)",
            shared.date_size,
            5,
            200,
        ),
        number(
            "date_opacity",
            "Name and date strength (0 to 100)",
            shared.date_opacity,
            0,
            100,
        ),
    ));
    body.push(row(
        number(
            "gap",
            "Space between clocks (pixels)",
            config.gap,
            -10_000,
            10_000,
        ),
        number(
            "margin",
            "Space at the Dock's edge (pixels)",
            config.margin,
            -10_000,
            10_000,
        ),
    ));

    for (index, clock) in clocks.iter().take(CLOCK_COUNT).enumerate() {
        let n = index + 1;
        if index == 0 {
            body.push(heading("Clock 1: this PC's time"));
            body.push(text(
                "c1_label",
                "Name shown",
                &clock.label,
                "Empty = this PC's time zone",
            ));
        } else {
            body.push(heading(&format!("Clock {n}")));
            body.push(json!({
                "type": "Input.Toggle",
                "id": format!("c{n}_enabled"),
                "title": format!("Show clock {n}"),
                "value": clock.enabled.to_string(),
            }));
            body.push(row(
                text(
                    &format!("c{n}_timezone"),
                    "City or time zone",
                    &clock.timezone,
                    "Hawaii, Eastern, London, Tokyo...",
                ),
                text(
                    &format!("c{n}_label"),
                    "Name shown",
                    &clock.label,
                    "Empty = what you typed",
                ),
            ));
            let query = clock.timezone.trim();
            body.push(match describe(query) {
                _ if query.is_empty() => {
                    hint("No place typed, so this clock shows this PC's time.", false)
                }
                Some(name) => hint(&format!("Using {name}"), false),
                None => hint(
                    &format!(
                        "\"{query}\" isn't a place Windows recognises, so this clock shows this PC's time. Try a large city or a zone name such as Pacific."
                    ),
                    true,
                ),
            });
        }
        body.push(row(
            choice(
                &format!("c{n}_position"),
                "Position on the Dock",
                clock.position.as_str(),
                &owned(POSITIONS),
            ),
            number(
                &format!("c{n}_offset"),
                "Nudge right (pixels, negative = left)",
                clock.offset,
                -100_000,
                100_000,
            ),
        ));
    }

    body.push(json!({
        "type": "TextBlock", "wrap": true, "isSubtle": true, "spacing": "medium",
        "text": "The date is shown once, to the right of clock 1. Clocks on the same side sit next to each other. A clock covers whatever part of the Dock is under it, so keep that part of the Dock empty or nudge the clock. Click a clock to open Notification Center; right-click it to copy the time or date."
    }));

    json!({
        "type": "AdaptiveCard",
        "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
        "version": "1.5",
        "body": body,
        "actions": [
            { "type": "Action.Submit", "title": "Save", "data": { "action": "save" } },
            { "type": "Action.Submit", "title": "Reset everything to defaults", "data": { "action": "reset" } }
        ]
    })
}

/// Turns a submitted form into settings. Anything missing or unusable keeps its old value and
/// is described in the returned list of problems.
pub fn apply(inputs: &Value, old: &Config) -> (Config, Vec<String>) {
    let empty = Map::new();
    let inputs = inputs.as_object().unwrap_or(&empty);
    let get = |id: &str| inputs.get(id).and_then(Value::as_str).map(str::trim);
    let mut problems = Vec::new();

    let mut clocks = padded(old);
    let old_shared = clocks[0].clone();
    let mut shared = old_shared.clone();

    let mut pick_format =
        |id: &str, what: &str, list: &[(&str, &str, &str)], old: &str| match get(id) {
            Some("custom") => match get(&format!("{id}_custom")) {
                Some(custom) if !custom.is_empty() => custom.to_string(),
                _ => {
                    problems.push(format!(
                        "Custom {what} format was empty, so the {what} format was not changed."
                    ));
                    old.to_string()
                }
            },
            Some(key) => match list.iter().find(|(k, _, _)| *k == key) {
                Some((_, format, _)) => format.to_string(),
                None => old.to_string(),
            },
            None => old.to_string(),
        };
    shared.time_format = pick_format("time_format", "time", TIME_FORMATS, &old_shared.time_format);
    shared.date_format = pick_format("date_format", "date", DATE_FORMATS, &old_shared.date_format);

    let mut whole = |id: &str, label: &str, old: i32, min: i32, max: i32| -> i32 {
        let Some(raw) = get(id) else { return old };
        match raw.parse::<f64>() {
            Ok(v) if v.is_finite() => (v.round() as i64).clamp(min as i64, max as i64) as i32,
            _ => {
                problems.push(format!("{label} needs a number, so it was not changed."));
                old
            }
        }
    };
    shared.time_size = whole("time_size", "Time size", old_shared.time_size, 5, 200);
    shared.date_size = whole("date_size", "Date size", old_shared.date_size, 5, 200);
    shared.label_size = whole("label_size", "Name size", old_shared.label_size, 5, 200);
    shared.time_weight = whole(
        "time_weight",
        "Time boldness",
        old_shared.time_weight,
        100,
        900,
    );
    shared.date_opacity = whole(
        "date_opacity",
        "Date strength",
        old_shared.date_opacity,
        0,
        100,
    );
    let margin = whole("margin", "Dock edge space", old.margin, -10_000, 10_000);
    let gap = whole("gap", "Space between clocks", old.gap, -10_000, 10_000);
    let mut offsets = Vec::new();
    for n in 1..=CLOCK_COUNT {
        offsets.push(whole(
            &format!("c{n}_offset"),
            &format!("Clock {n} nudge"),
            clocks[n - 1].offset,
            -100_000,
            100_000,
        ));
    }

    if let Some(font) = get("font") {
        shared.font = if font.is_empty() {
            Clock::default().font
        } else {
            font.to_string()
        };
    }
    shared.color = match get("color") {
        Some("custom") => match get("color_custom").and_then(Color::from_name) {
            Some(color) => color,
            None => {
                problems.push(
                    "Custom color should look like #FF8800, so the color was not changed.".into(),
                );
                old_shared.color
            }
        },
        Some(name) if !name.is_empty() => Color::from_name(name).unwrap_or(old_shared.color),
        _ => old_shared.color,
    };

    for (index, clock) in clocks.iter_mut().take(CLOCK_COUNT).enumerate() {
        let n = index + 1;
        let was = clock.clone();
        // Every clock shares the formats and the look. Only what follows is its own.
        *clock = Clock {
            enabled: was.enabled,
            timezone: was.timezone.clone(),
            label: was.label.clone(),
            position: was.position,
            offset: offsets[index],
            date_weight: was.date_weight,
            ..shared.clone()
        };

        if index == 0 {
            clock.enabled = true;
            clock.timezone = String::new();
        } else {
            if let Some(value) = get(&format!("c{n}_enabled")) {
                clock.enabled = value.eq_ignore_ascii_case("true");
            }
            if let Some(zone) = get(&format!("c{n}_timezone")) {
                clock.timezone = zone.to_string();
            }
        }
        if let Some(label) = get(&format!("c{n}_label")) {
            clock.label = label.to_string();
        }
        if let Some(position) = get(&format!("c{n}_position")).and_then(Position::from_name) {
            clock.position = position;
        }
    }

    let show_zone_names = match get("show_zone_names") {
        Some(value) if !value.is_empty() => value.eq_ignore_ascii_case("true"),
        _ => old.show_zone_names,
    };

    let config = Config {
        clocks,
        margin,
        gap,
        show_zone_names,
        warnings: Vec::new(),
    };
    (config, problems)
}

/// Finds the time zone a typed place means, from the zones Windows lists.
///
/// Matches a zone's Windows name ("Eastern" finds "Eastern Standard Time") or a word in its
/// description ("Hawaii", "London", "Tokyo"). Returns `None` when nothing fits.
pub fn match_zone<'a>(query: &str, zones: &'a [Zone]) -> Option<&'a Zone> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }

    let exact = zones.iter().find(|z| z.id.to_lowercase() == query);
    let standard = || {
        zones
            .iter()
            .find(|z| z.id.to_lowercase() == format!("{query} standard time"))
    };
    let word = || {
        zones
            .iter()
            .filter(|z| has_words(&strip_offset(&z.name), &query))
            .min_by_key(|z| z.name.len())
    };
    let prefix = || {
        zones
            .iter()
            .filter(|z| z.id.to_lowercase().starts_with(&query))
            .min_by_key(|z| z.id.len())
    };
    let anywhere = || {
        zones
            .iter()
            .filter(|z| {
                z.id.to_lowercase().contains(&query) || z.name.to_lowercase().contains(&query)
            })
            .min_by_key(|z| z.name.len())
    };
    exact
        .or_else(standard)
        .or_else(word)
        .or_else(prefix)
        .or_else(anywhere)
}

/// "(UTC-10:00) Hawaii" without the offset, so typing "10" doesn't match it.
fn strip_offset(name: &str) -> String {
    match name.split_once(')') {
        Some((start, rest)) if start.starts_with('(') => rest.trim().to_lowercase(),
        _ => name.to_lowercase(),
    }
}

/// True if `query` appears in `text` as whole words.
fn has_words(text: &str, query: &str) -> bool {
    let is_edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    text.match_indices(query).any(|(at, found)| {
        is_edge(text[..at].chars().next_back()) && is_edge(text[at + found.len()..].chars().next())
    })
}

/// The saved clocks, topped up with defaults so there are always at least `CLOCK_COUNT`.
fn padded(config: &Config) -> Vec<Clock> {
    let mut clocks = config.clocks.clone();
    let defaults = Config::default().clocks;
    while clocks.len() < CLOCK_COUNT {
        clocks.push(defaults[clocks.len()].clone());
    }
    clocks
}

/// The picker key for a saved format, or "custom" if it isn't one of the listed ones.
fn format_key(list: &[(&'static str, &str, &str)], format: &str) -> &'static str {
    list.iter()
        .find(|(_, f, _)| *f == format)
        .map(|(key, _, _)| *key)
        .unwrap_or("custom")
}

fn format_choices(list: &[(&str, &str, &str)]) -> Vec<(String, String)> {
    let mut choices: Vec<(String, String)> = list
        .iter()
        .map(|(key, _, name)| (key.to_string(), name.to_string()))
        .collect();
    choices.push(("custom".into(), "Custom".into()));
    choices
}

fn owned(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(id, name)| (id.to_string(), name.to_string()))
        .collect()
}

fn with_extra(list: &[(&str, &str)], value: &str) -> Vec<(String, String)> {
    let mut choices = owned(list);
    if !choices.iter().any(|(id, _)| id == value) {
        choices.push((value.to_string(), value.to_string()));
    }
    choices
}

fn heading(title: &str) -> Value {
    json!({ "type": "TextBlock", "text": title, "weight": "bolder", "size": "medium", "spacing": "large", "separator": true })
}

fn hint(message: &str, problem: bool) -> Value {
    let mut block = json!({ "type": "TextBlock", "text": message, "wrap": true, "spacing": "small", "size": "small" });
    if problem {
        block["color"] = json!("attention");
    } else {
        block["isSubtle"] = json!(true);
    }
    block
}

/// Two inputs side by side, which halves how far the form has to scroll.
fn row(left: Value, right: Value) -> Value {
    json!({
        "type": "ColumnSet",
        "columns": [
            { "type": "Column", "width": "stretch", "items": [left] },
            { "type": "Column", "width": "stretch", "items": [right] }
        ]
    })
}

fn text(id: &str, label: &str, value: &str, placeholder: &str) -> Value {
    json!({ "type": "Input.Text", "id": id, "label": label, "value": value, "placeholder": placeholder })
}

fn number(id: &str, label: &str, value: i32, min: i32, max: i32) -> Value {
    json!({ "type": "Input.Number", "id": id, "label": label, "value": value, "min": min, "max": max })
}

fn choice(id: &str, label: &str, value: &str, choices: &[(String, String)]) -> Value {
    let choices: Vec<Value> = choices
        .iter()
        .map(|(id, name)| json!({ "title": name, "value": id }))
        .collect();
    json!({ "type": "Input.ChoiceSet", "id": id, "label": label, "style": "compact", "value": value, "choices": choices })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zones() -> Vec<Zone> {
        let zone = |id: &str, name: &str| Zone {
            id: id.into(),
            name: name.into(),
        };
        vec![
            zone("Hawaiian Standard Time", "(UTC-10:00) Hawaii"),
            zone("Aleutian Standard Time", "(UTC-10:00) Aleutian Islands"),
            zone(
                "Pacific Standard Time",
                "(UTC-08:00) Pacific Time (US & Canada)",
            ),
            zone(
                "Pacific Standard Time (Mexico)",
                "(UTC-08:00) Baja California",
            ),
            zone("US Eastern Standard Time", "(UTC-05:00) Indiana (East)"),
            zone(
                "Eastern Standard Time",
                "(UTC-05:00) Eastern Time (US & Canada)",
            ),
            zone("Eastern Standard Time (Mexico)", "(UTC-05:00) Chetumal"),
            zone("E. Europe Standard Time", "(UTC+02:00) Chisinau"),
            zone("UTC", "(UTC) Coordinated Universal Time"),
            zone(
                "GMT Standard Time",
                "(UTC+00:00) Dublin, Edinburgh, Lisbon, London",
            ),
            zone(
                "Romance Standard Time",
                "(UTC+01:00) Brussels, Copenhagen, Madrid, Paris",
            ),
            zone(
                "India Standard Time",
                "(UTC+05:30) Chennai, Kolkata, Mumbai, New Delhi",
            ),
            zone("Tokyo Standard Time", "(UTC+09:00) Osaka, Sapporo, Tokyo"),
            zone(
                "AUS Eastern Standard Time",
                "(UTC+10:00) Canberra, Melbourne, Sydney",
            ),
        ]
    }

    fn describe(query: &str) -> Option<String> {
        match_zone(query, &zones()).map(|z| z.name.clone())
    }

    /// Every input on the card, wherever it sits, with the value it would send back.
    fn collect(item: &Value, inputs: &mut Map<String, Value>) {
        match item {
            Value::Object(object) => {
                let is_input = object
                    .get("type")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.starts_with("Input."));
                if let (true, Some(id)) = (is_input, object.get("id").and_then(Value::as_str)) {
                    let value = match &object["value"] {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    inputs.insert(id.to_string(), Value::String(value));
                }
                object.values().for_each(|v| collect(v, inputs));
            }
            Value::Array(items) => items.iter().for_each(|v| collect(v, inputs)),
            _ => {}
        }
    }

    /// What Command Palette would send back if Save were pressed without changing anything.
    fn inputs_of(card: &Value) -> Value {
        let mut inputs = Map::new();
        collect(&card["body"], &mut inputs);
        Value::Object(inputs)
    }

    fn find<'a>(item: &'a Value, id: &str) -> Option<&'a Value> {
        match item {
            Value::Object(object) if object.get("id").and_then(Value::as_str) == Some(id) => {
                Some(item)
            }
            Value::Object(object) => object.values().find_map(|v| find(v, id)),
            Value::Array(items) => items.iter().find_map(|v| find(v, id)),
            _ => None,
        }
    }

    #[test]
    fn saving_an_untouched_form_changes_nothing() {
        let config = Config::default();
        let inputs = inputs_of(&card(&config, &describe, false, &[]));
        let (applied, problems) = apply(&inputs, &config);
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(applied, config);
    }

    #[test]
    fn saving_an_untouched_customised_form_changes_nothing() {
        let mut config = Config {
            margin: 20,
            show_zone_names: false,
            ..Config::default()
        };
        for clock in &mut config.clocks {
            clock.time_format = "h:mm:ss tt".into();
            clock.date_format = "dddd d MMMM".into();
            clock.color = Color::Rgb(255, 136, 0);
            clock.time_weight = 500;
        }
        config.clocks[0].label = "Home".into();
        config.clocks[1].enabled = true;
        config.clocks[1].timezone = "Europe/London".into();
        config.clocks[1].position = Position::Left;
        config.clocks[1].offset = 40;

        let inputs = inputs_of(&card(&config, &describe, false, &[]));
        let (applied, problems) = apply(&inputs, &config);
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(applied, config);
    }

    #[test]
    fn no_picker_value_contains_a_comma() {
        // A comma in a picker value makes the card send back an empty answer.
        let mut inputs = Map::new();
        collect(
            &card(&Config::default(), &describe, false, &[])["body"],
            &mut inputs,
        );
        let form = card(&Config::default(), &describe, false, &[]);
        for id in inputs.keys() {
            let input = find(&form, id).unwrap();
            if input["type"] == "Input.ChoiceSet" {
                for choice in input["choices"].as_array().unwrap() {
                    assert!(!choice["value"].as_str().unwrap().contains(','), "{id}");
                }
                assert!(!input["value"].as_str().unwrap().contains(','), "{id}");
            }
        }
    }

    #[test]
    fn changes_are_applied_to_every_clock() {
        let config = Config::default();
        let mut inputs = inputs_of(&card(&config, &describe, false, &[]));
        let map = inputs.as_object_mut().unwrap();
        map.insert("time_format".into(), "24".into());
        map.insert("date_format".into(), "dmy".into());
        map.insert("time_size".into(), "80.4".into());
        map.insert("color".into(), "custom".into());
        map.insert("color_custom".into(), "#00ff00".into());
        map.insert("show_zone_names".into(), "false".into());
        map.insert("c2_enabled".into(), "true".into());
        map.insert("c2_timezone".into(), " Hawaii ".into());
        map.insert("c2_label".into(), "Beach office".into());
        map.insert("c2_position".into(), "left".into());
        map.insert("c3_timezone".into(), "Eastern".into());

        let (applied, problems) = apply(&inputs, &config);
        assert_eq!(problems, Vec::<String>::new());
        assert!(!applied.show_zone_names);
        for clock in &applied.clocks {
            assert_eq!(clock.time_format, "HH:mm");
            assert_eq!(clock.date_format, "d/M/yyyy");
            assert_eq!(clock.time_size, 80);
            assert_eq!(clock.color, Color::Rgb(0, 255, 0));
        }
        assert!(applied.clocks[1].enabled);
        assert_eq!(applied.clocks[1].timezone, "Hawaii");
        assert_eq!(applied.clocks[1].label, "Beach office");
        assert_eq!(applied.clocks[1].position, Position::Left);
        assert_eq!(applied.clocks[2].timezone, "Eastern");
        assert_eq!(applied.clocks[2].label, "");
        assert!(!applied.clocks[2].enabled);
    }

    #[test]
    fn an_empty_picker_answer_keeps_the_old_format() {
        let config = Config::default();
        let mut inputs = inputs_of(&card(&config, &describe, false, &[]));
        let map = inputs.as_object_mut().unwrap();
        map.insert("date_format".into(), "".into());
        map.insert("time_format".into(), "".into());
        map.insert("color".into(), "".into());
        let (applied, _) = apply(&inputs, &config);
        assert_eq!(applied, config);
    }

    #[test]
    fn bad_entries_keep_the_old_value_and_are_reported() {
        let config = Config::default();
        let mut inputs = inputs_of(&card(&config, &describe, false, &[]));
        let map = inputs.as_object_mut().unwrap();
        map.insert("time_size".into(), "big".into());
        map.insert("color".into(), "custom".into());
        map.insert("color_custom".into(), "orange-ish".into());
        map.insert("date_format".into(), "custom".into());
        map.insert("date_format_custom".into(), "".into());
        map.insert("date_opacity".into(), "250".into());

        let (applied, problems) = apply(&inputs, &config);
        assert_eq!(problems.len(), 3);
        assert_eq!(applied.clocks[0].time_size, config.clocks[0].time_size);
        assert_eq!(applied.clocks[0].color, Color::Auto);
        assert_eq!(applied.clocks[0].date_format, config.clocks[0].date_format);
        // Out-of-range numbers are pulled back into range.
        assert_eq!(applied.clocks[0].date_opacity, 100);
    }

    #[test]
    fn a_missing_or_empty_submission_changes_nothing() {
        let config = Config::default();
        assert_eq!(apply(&json!({}), &config).0, config);
        assert_eq!(apply(&Value::Null, &config).0, config);
    }

    #[test]
    fn typed_places_find_the_right_zone() {
        let zones = zones();
        let id = |query: &str| match_zone(query, &zones).map(|z| z.id.as_str());
        assert_eq!(id("Hawaii"), Some("Hawaiian Standard Time"));
        assert_eq!(id("eastern"), Some("Eastern Standard Time"));
        assert_eq!(id("Eastern Standard Time"), Some("Eastern Standard Time"));
        assert_eq!(id("pacific"), Some("Pacific Standard Time"));
        assert_eq!(id(" London "), Some("GMT Standard Time"));
        assert_eq!(id("tokyo"), Some("Tokyo Standard Time"));
        assert_eq!(id("New Delhi"), Some("India Standard Time"));
        assert_eq!(id("sydney"), Some("AUS Eastern Standard Time"));
        assert_eq!(id("utc"), Some("UTC"));
        assert_eq!(id("gmt"), Some("GMT Standard Time"));
        assert_eq!(id("Atlantis"), None);
        assert_eq!(id(""), None);
    }

    #[test]
    fn the_form_says_which_zone_a_typed_place_matched() {
        let mut config = Config::default();
        config.clocks[1].timezone = "Hawaii".into();
        config.clocks[2].timezone = "Atlantis".into();
        let text = card(&config, &describe, false, &[]).to_string();
        assert!(text.contains("Using (UTC-10:00) Hawaii"));
        assert!(text.contains("\\\"Atlantis\\\" isn't a place Windows recognises"));
    }

    #[test]
    fn saved_line_and_problems_are_shown() {
        let config = Config::default();
        let form = card(&config, &describe, true, &[]);
        assert_eq!(form["body"][0]["text"], "Saved.");
        let form = card(&config, &describe, true, &["Oops".to_string()]);
        assert_eq!(form["body"][0]["text"], "Oops");
    }
}
