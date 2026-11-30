use chrono::{Datelike, Local, Timelike};
use log::Record;
use std::fmt::{Arguments, Write as _};
use thiserror::Error;

pub const DEFAULT_FORMAT: &str = "[$Y-$m-$D $H:$M $LEVEL] $MESSAGE";

#[derive(Error, Debug)]
pub enum LogError {
    #[error("IO Error.")]
    IOError(#[from] std::io::Error),

    #[error("Logger initialization error.")]
    SetLoggerError(log::SetLoggerError),
}

impl LogError {
    pub fn additional_info(&self) -> Option<String> {
        match self {
            Self::IOError(err) => Some(err.to_string()),
            Self::SetLoggerError(err) => Some(err.to_string()),
        }
    }
}

pub fn generate_file_name(title: &str) -> String {
    let now = Local::now();
    let date = format!(
        "{year:04}-{month:02}-{day:02}",
        year = now.year(),
        month = now.month(),
        day = now.day(),
    );

    let title_formatted = title.trim().replace(' ', "-");
    format!("{title_formatted}_{date}.log")
}

pub fn parse_format(format: &str, message: &Arguments, record: &Record) -> String {
    render(
        format,
        &message.to_string(),
        record.level().as_str(),
        record.target(),
        &Local::now(),
    )
}

/// Placeholders, longest first, so `$MESSAGE` is never read as `$M` (minute) + "ESSAGE".
const PLACEHOLDERS: [&str; 9] =
    ["MESSAGE", "TARGET", "LEVEL", "Y", "m", "D", "H", "M", "S"];

/// Single left-to-right pass: every placeholder occurrence is substituted,
/// and substituted values are never scanned again (a `$` in a message stays literal).
fn render(
    format: &str, message: &str, level: &str, target: &str,
    time: &(impl Datelike + Timelike),
) -> String {
    let mut log = String::with_capacity(format.len() + message.len());
    let mut rest = format.trim();

    while let Some(position) = rest.find('$') {
        let (before, after_dollar) = rest.split_at(position);
        log.push_str(before);
        let after_dollar = after_dollar.get(1..).unwrap_or_default();

        let Some(placeholder) = PLACEHOLDERS
            .iter()
            .find(|placeholder| after_dollar.starts_with(*placeholder))
        else {
            // Not a placeholder: keep the `$` as is
            log.push('$');
            rest = after_dollar;
            continue;
        };

        // Writing into a `String` can't fail
        let _ = match *placeholder {
            "MESSAGE" => log.write_str(message),
            "TARGET" => log.write_str(target),
            "LEVEL" => log.write_str(level),
            "Y" => write!(log, "{:0>2}", time.year()),
            "m" => write!(log, "{:0>2}", time.month()),
            "D" => write!(log, "{:0>2}", time.day()),
            "H" => write!(log, "{:0>2}", time.hour()),
            "M" => write!(log, "{:0>2}", time.minute()),
            _ => write!(log, "{:0>2}", time.second()),
        };
        rest = after_dollar.get(placeholder.len()..).unwrap_or_default();
    }
    log.push_str(rest);

    log
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn time() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 3, 7)
            .unwrap()
            .and_hms_opt(4, 5, 9)
            .unwrap()
    }

    fn render_test(format: &str, message: &str) -> String {
        render(format, message, "INFO", "server::ws", &time())
    }

    #[test]
    fn test_default_format() {
        assert_eq!(
            render_test(DEFAULT_FORMAT, "Started"),
            "[2026-03-07 04:05 INFO] Started"
        );
    }

    #[test]
    fn test_message_without_minute() {
        // Previously `$M` (minute) consumed the beginning of `$MESSAGE`
        assert_eq!(render_test("[$LEVEL] $MESSAGE", "Hello"), "[INFO] Hello");
    }

    #[test]
    fn test_all_placeholders() {
        assert_eq!(
            render_test("$Y/$m/$D $H:$M:$S $TARGET $LEVEL: $MESSAGE", "msg"),
            "2026/03/07 04:05:09 server::ws INFO: msg"
        );
    }

    #[test]
    fn test_repeated_placeholder() {
        assert_eq!(render_test("$H $H", ""), "04 04");
    }

    #[test]
    fn test_message_is_not_rescanned() {
        assert_eq!(render_test("$MESSAGE", "cost $M and $"), "cost $M and $");
    }

    #[test]
    fn test_unknown_and_trailing_dollar() {
        assert_eq!(render_test("$X $LEVELS $", ""), "$X INFOS $");
    }
}
