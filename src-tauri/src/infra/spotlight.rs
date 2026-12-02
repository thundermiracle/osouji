use std::path::Path;
use std::process::Command;

/// When each app was last opened, as Spotlight records it (`kMDItemLastUsedDate`), in
/// milliseconds since the Unix epoch. Unknown when Spotlight has no date, or when its answer
/// can't be lined up with the apps asked about.
pub fn last_used_ms(apps: &[&Path]) -> Vec<Option<i64>> {
    let unknown = vec![None; apps.len()];
    if apps.is_empty() {
        return unknown;
    }
    let Ok(output) = Command::new("/usr/bin/mdls")
        .args(["-name", "kMDItemLastUsedDate", "-raw"])
        .args(apps)
        .output()
    else {
        return unknown;
    };
    // `-raw` separates the values with NUL, one per file, "(null)" where there is none.
    let text = String::from_utf8_lossy(&output.stdout);
    let values: Vec<Option<i64>> = text.split('\0').map(parse_date).collect();
    if values.len() == apps.len() {
        values
    } else {
        unknown
    }
}

/// Parses a date as mdls prints it, such as `2026-12-01 22:35:01 +0000`, and as docker does,
/// which adds the zone's name after the offset.
pub fn parse_date(text: &str) -> Option<i64> {
    let (date, rest) = text.trim().split_once(' ')?;
    let (time, offset) = rest.split_once(' ')?;
    let numbers = |part: &str, separator: char| -> Option<Vec<i64>> {
        part.split(separator)
            .map(|number| number.parse().ok())
            .collect()
    };
    let [year, month, day] = numbers(date, '-')?[..] else {
        return None;
    };
    let [hour, minute, second] = numbers(time, ':')?[..] else {
        return None;
    };
    let sign = match offset.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let offset_hours: i64 = offset.get(1..3)?.parse().ok()?;
    let offset_minutes: i64 = offset.get(3..5)?.parse().ok()?;
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second
        - sign * (offset_hours * 3_600 + offset_minutes * 60);
    Some(seconds * 1_000)
}

/// Days from 1970-01-01 to a Gregorian date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_from_the_epoch() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2026, 12, 1), 20_788);
    }

    #[test]
    fn parses_mdls_dates_in_any_offset() {
        let utc = parse_date("2026-12-01 22:35:01 +0000");
        assert_eq!(utc, Some(1_796_164_501_000));
        assert_eq!(parse_date("2026-12-02 07:35:01 +0900"), utc);
        assert_eq!(parse_date("2026-12-01 17:35:01 -0500"), utc);
    }

    #[test]
    fn leaves_missing_dates_unknown() {
        assert_eq!(parse_date("(null)"), None);
        assert_eq!(parse_date(""), None);
    }
}
