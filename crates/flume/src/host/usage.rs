//! The host's own reading of an account: one JSON document in the file
//! its `usage` names, written whole by something of the host's other than
//! flume, which flume reads and never writes or keeps. Its `read_at` and
//! each window's `resets_at` are RFC 3339 times with their offset, each
//! window's `used` a percentage from 0 to 100, kept in hundredths; every
//! key the form does not know is ignored. A file that is missing or not
//! in the form is no reading, its words naming no path
//! (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).

use chrono::DateTime;
use flume_seams::{doors, HostUsage, Seconds, UsageWindow};
use serde_json::{Map, Value};
use std::io::ErrorKind;
use std::path::Path;

/// The reading in the file at `path`, or why there is none.
pub fn read(path: &Path) -> Result<HostUsage, String> {
    match std::fs::read(path) {
        Ok(bytes) => parse(&bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => Err("the file is missing".into()),
        Err(error) => Err(format!("the file cannot be read: {error}")),
    }
}

/// The reading `bytes` hold in the form, or why they hold none.
pub fn parse(bytes: &[u8]) -> Result<HostUsage, String> {
    let document: Value =
        serde_json::from_slice(bytes).map_err(|error| format!("the file is not JSON: {error}"))?;
    let document = document
        .as_object()
        .ok_or("the file is not a JSON object".to_string())?;
    let read_at = match document.get("read_at") {
        None => return Err("the reading names no read_at".into()),
        Some(time) => time_of(time, "read_at")?,
    };
    let windows = match document.get("windows") {
        None => return Err("the reading names no windows".into()),
        Some(Value::Array(windows)) => windows,
        Some(_) => return Err("windows is not a list".into()),
    };
    let windows = windows
        .iter()
        .enumerate()
        .map(|(n, window)| {
            let at = format!("windows[{n}]");
            let window = window.as_object().ok_or(format!("{at} is not an object"))?;
            window_of(window, &at)
        })
        .collect::<Result<_, String>>()?;
    Ok(HostUsage { read_at, windows })
}

/// One window of the list, `at` naming its place in it.
fn window_of(window: &Map<String, Value>, at: &str) -> Result<UsageWindow, String> {
    let name = match window.get("name") {
        None => return Err(format!("{at} names no name")),
        Some(Value::String(name)) => doors::window(name),
        Some(_) => return Err(format!("{at} name is not a string")),
    };
    let used = match window.get("used") {
        None => return Err(format!("{at} names no used")),
        Some(used) => used
            .as_f64()
            .filter(|used| (0.0..=100.0).contains(used))
            .ok_or(format!("{at} used is not a number from 0 to 100"))?,
    };
    let resets_at = window
        .get("resets_at")
        .map(|time| time_of(time, &format!("{at} resets_at")))
        .transpose()?;
    Ok(UsageWindow {
        name,
        used: (used * 100.0).round() as u32,
        resets_at,
    })
}

/// An RFC 3339 time with its offset, by the host's clock, `key` naming it
/// where it is not one.
fn time_of(time: &Value, key: &str) -> Result<Seconds, String> {
    time.as_str()
        .and_then(|time| DateTime::parse_from_rfc3339(time).ok())
        .and_then(|time| Seconds::try_from(time.timestamp()).ok())
        .ok_or(format!("{key} is not an RFC 3339 time with its offset"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-11-05T14:02:11Z and 2026-11-05T17:00:00Z by the host's
    /// clock.
    const READ_AT: Seconds = 1_793_887_331;
    const FIVE_HOUR: Seconds = 1_793_898_000;

    /// The store-profile spec's form read: its example with a `used` of
    /// 71.5, a window with no `resets_at`, and a key `login` at the top
    /// and `kind` in a window, both ignored.
    #[test]
    fn the_form_read() {
        let file = br#"{
            "read_at": "2026-11-05T14:02:11Z",
            "login": "fine",
            "windows": [
                { "name": "5-hour", "used": 42, "resets_at": "2026-11-05T17:00:00Z", "kind": "all" },
                { "name": "7-day", "used": 71.5 }
            ]
        }"#;
        assert_eq!(
            parse(file),
            Ok(HostUsage {
                read_at: READ_AT,
                windows: vec![
                    UsageWindow {
                        name: "5-hour".into(),
                        used: 4_200,
                        resets_at: Some(FIVE_HOUR),
                    },
                    UsageWindow {
                        name: "7-day".into(),
                        used: 7_150,
                        resets_at: None,
                    },
                ],
            })
        );
    }

    /// Each window gets a name that an event holds, whatever the file says.
    #[test]
    fn a_window_of_a_name_that_no_event_holds() {
        for name in ["n".repeat(201), String::new(), "/a".into(), "a\nb".into()] {
            let window = serde_json::json!({"name": name, "used": 100});
            let file = serde_json::json!({"read_at": "2026-11-05T14:02:11Z", "windows": [window]});
            let read = parse(file.to_string().as_bytes()).expect("the reading");
            let read = &read.windows[0].name;
            let held = flume_seams::limits::Name::asked("the window", read);
            assert!(held.is_ok(), "{name:?} is read as {read:?}: {held:?}");
        }
    }

    /// A host's reading as a reader writes it: a window full at a reset
    /// with its fractions of a second and an offset of `+00:00`, read to
    /// the whole second, and a window at a whole `used` of 0.
    #[test]
    fn a_full_window_and_an_empty_one() {
        let file = br#"{"read_at":"2026-12-15T19:50:44Z","windows":[{"name":"7-day","used":100.0,"resets_at":"2026-12-20T05:00:00.091491+00:00"},{"name":"5-hour","used":0,"resets_at":"2026-12-15T21:00:00+00:00"}]}"#;
        assert_eq!(
            parse(file),
            Ok(HostUsage {
                read_at: 1_797_364_244,
                windows: vec![
                    UsageWindow {
                        name: "7-day".into(),
                        used: 10_000,
                        resets_at: Some(1_797_742_800),
                    },
                    UsageWindow {
                        name: "5-hour".into(),
                        used: 0,
                        resets_at: Some(1_797_368_400),
                    },
                ],
            })
        );
    }

    /// A time with another offset reads as the same moment, and a reading
    /// of no windows is a reading.
    #[test]
    fn an_offset_and_no_windows() {
        assert_eq!(
            parse(br#"{ "read_at": "2026-11-05T15:02:11+01:00", "windows": [] }"#),
            Ok(HostUsage {
                read_at: READ_AT,
                windows: vec![],
            })
        );
    }

    /// The store-profile spec's missing file: its words name no path.
    #[test]
    fn a_missing_file() {
        let path = std::env::temp_dir().join(format!(
            "flume-usage-{}-missing/work-1.json",
            std::process::id()
        ));
        let read = read(&path);
        assert_eq!(read, Err("the file is missing".to_string()));
    }

    /// The store-profile spec's document not in the form: each refusal
    /// names the key, or the window by its place in the list.
    #[test]
    fn a_document_not_in_the_form() {
        let refused = |file: &str| parse(file.as_bytes()).expect_err(file);
        assert!(
            refused("not json").starts_with("the file is not JSON: "),
            "{}",
            refused("not json")
        );
        for (file, words) in [
            ("[1, 2]", "the file is not a JSON object"),
            (r#"{ "windows": [] }"#, "the reading names no read_at"),
            (
                r#"{ "read_at": "2026-11-05T14:02:11", "windows": [] }"#,
                "read_at is not an RFC 3339 time with its offset",
            ),
            (
                r#"{ "read_at": 1793887331, "windows": [] }"#,
                "read_at is not an RFC 3339 time with its offset",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z" }"#,
                "the reading names no windows",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": {} }"#,
                "windows is not a list",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [
                    { "name": "5-hour", "used": 42 },
                    { "name": "7-day", "used": 120 }
                ] }"#,
                "windows[1] used is not a number from 0 to 100",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [{ "name": "5-hour", "used": -1 }] }"#,
                "windows[0] used is not a number from 0 to 100",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [{ "name": "5-hour", "used": "42%" }] }"#,
                "windows[0] used is not a number from 0 to 100",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [{ "name": "5-hour" }] }"#,
                "windows[0] names no used",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [{ "used": 42 }] }"#,
                "windows[0] names no name",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [{ "name": 5, "used": 42 }] }"#,
                "windows[0] name is not a string",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [7] }"#,
                "windows[0] is not an object",
            ),
            (
                r#"{ "read_at": "2026-11-05T14:02:11Z", "windows": [
                    { "name": "5-hour", "used": 42, "resets_at": "at five" }
                ] }"#,
                "windows[0] resets_at is not an RFC 3339 time with its offset",
            ),
        ] {
            assert_eq!(refused(file), words, "{file}");
        }
    }
}
