//! Read-only expansion of a UTC event draft. No instance rows or jobs.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 86_400;

/// The first occurrence supplies DTSTART and the optional duration. Neither
/// creation time nor the first visible date can substitute for the anchor.
#[derive(Clone, Copy)]
pub struct SeriesDraft<'a> {
    pub guild_id: &'a str,
    pub timezone: &'a str,
    pub start_at: SystemTime,
    pub end_at: Option<SystemTime>,
    pub recurrence_rule: &'a str,
}

/// A time slot only. There is no stored instance or signup identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Occurrence {
    pub start_at: SystemTime,
    pub end_at: Option<SystemTime>,
}

/// Preview daily or weekly RRULE values in the selected guild. Accept
/// INTERVAL, COUNT and simple weekday lists for WEEKLY. Unsupported or
/// ambiguous rules (including a DTSTART outside BYDAY) and non-UTC zones
/// return None. An empty list means a valid rule has no visible starts.
///
/// For display, include starts from 30 days ago up to, but excluding,
/// this clock time 12 calendar months ahead. Clip a Feb 29 anniversary
/// to Feb 28. These bounds are not a scheduling or delivery decision.
pub fn preview_series(
    trusted_guild_id: &str,
    draft: SeriesDraft<'_>,
    now: SystemTime,
) -> Option<Vec<Occurrence>> {
    if !crate::valid_key_segment(trusted_guild_id)
        || draft.guild_id != trusted_guild_id
        || draft.timezone != "UTC"
    {
        return None;
    }
    let weekday = ordinal(draft.start_at)? % 7;
    let rule = Rule::parse(draft.recurrence_rule, weekday)?;
    if let Some(end) = draft.end_at {
        ordinal(end)?;
        if end <= draft.start_at {
            return None;
        }
    }

    let lower = now.checked_sub(Duration::from_secs(30 * DAY))?;
    let upper = anniversary(now)?;
    let mut result = Vec::new();
    if draft.start_at >= upper {
        return Some(result);
    }

    // Jump to the day containing the lower bound, preserving the phase
    // and all COUNT entries consumed before the visible range. Never
    // iterate to COUNT or from the creation of a long-running series.
    let first = lower
        .duration_since(draft.start_at)
        .unwrap_or_default()
        .as_secs()
        / DAY;
    let last = upper.duration_since(draft.start_at).ok()?.as_secs() / DAY;
    for day in first..=last {
        let offset = Duration::from_secs(day * DAY);
        let start_at = draft.start_at.checked_add(offset)?;
        if start_at >= lower && start_at < upper && rule.includes(weekday, day) {
            ordinal(start_at)?;
            let end_at = match draft.end_at {
                Some(end) => {
                    let shifted = end.checked_add(offset)?;
                    ordinal(shifted)?;
                    Some(shifted)
                }
                None => None,
            };
            result.push(Occurrence { start_at, end_at });
        }
    }
    Some(result)
}

enum Frequency {
    Daily,
    /// Monday is the low bit. The first week can be partial.
    Weekly(u8),
}

struct Rule {
    frequency: Frequency,
    interval: u64,
    count: Option<u64>,
}

impl Rule {
    fn parse(text: &str, first: u64) -> Option<Self> {
        // Bound before case folding. Ten decimal digits cover RFC 5545's
        // positive integer range, and each weekday may occur once.
        const LONGEST: &str =
            "RRULE:FREQ=WEEKLY;INTERVAL=2147483647;COUNT=2147483647;BYDAY=MO,TU,WE,TH,FR,SA,SU";
        if text.len() > LONGEST.len() || !text.is_ascii() {
            return None;
        }
        let text = text.to_ascii_uppercase();
        let parts = text.strip_prefix("RRULE:").unwrap_or(&text);
        let mut freq = None;
        let mut interval = None;
        let mut count = None;
        let mut days = None;
        for part in parts.split(';') {
            let (key, value) = part.split_once('=')?;
            match key {
                "FREQ" if freq.is_none() => freq = Some(value),
                "INTERVAL" if interval.is_none() => interval = Some(positive(value)?),
                "COUNT" if count.is_none() => count = Some(positive(value)?),
                "BYDAY" if days.is_none() => days = Some(weekdays(value)?),
                _ => return None,
            }
        }
        let frequency = match freq? {
            "DAILY" if days.is_none() => Frequency::Daily,
            "WEEKLY" => {
                let anchor = 1 << first;
                let mask = days.unwrap_or(anchor);
                if mask & anchor == 0 {
                    return None;
                }
                Frequency::Weekly(mask)
            }
            _ => return None,
        };
        Some(Self {
            frequency,
            interval: interval.unwrap_or(1),
            count,
        })
    }

    fn includes(&self, first: u64, day: u64) -> bool {
        // COUNT includes DTSTART. Compute the zero-based position within
        // the entire series, even when the window opens between weeks.
        let index = match self.frequency {
            Frequency::Daily if day.is_multiple_of(self.interval) => day / self.interval,
            Frequency::Weekly(mask) => {
                let week = (first + day) / 7;
                let weekday = (first + day) % 7;
                if !week.is_multiple_of(self.interval) || mask & (1 << weekday) == 0 {
                    return false;
                }
                let before = |d: u64| u64::from((mask & ((1u8 << d) - 1)).count_ones());
                let prior = (week / self.interval) * u64::from(mask.count_ones());
                prior + before(weekday) - before(first)
            }
            _ => return false,
        };
        self.count.is_none_or(|count| index < count)
    }
}

fn positive(value: &str) -> Option<u64> {
    if value.len() > 10 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|n| (1..=2_147_483_647).contains(n))
}

fn weekdays(value: &str) -> Option<u8> {
    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let mut mask = 0;
    for day in value.split(',') {
        let bit = 1 << DAYS.iter().position(|&name| name == day)?;
        if mask & bit != 0 {
            return None;
        }
        mask |= bit;
    }
    Some(mask)
}

// Zero-based Gregorian day since Monday, 0001-01-01. Use integer floor
// division for times before 1970, including fractions just before midnight.
pub(super) fn ordinal(instant: SystemTime) -> Option<u64> {
    let seconds = match instant.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_secs()).ok()?,
        Err(error) => {
            let before = error.duration();
            -i64::try_from(before.as_secs()).ok()? - i64::from(before.subsec_nanos() != 0)
        }
    };
    let day = u64::try_from(seconds.div_euclid(DAY as i64) + january(1970) as i64).ok()?;
    (day < january(10_000)).then_some(day)
}

fn january(year: u64) -> u64 {
    let prior = year - 1;
    365 * prior + prior / 4 - prior / 100 + prior / 400
}

pub(super) fn anniversary(now: SystemTime) -> Option<SystemTime> {
    let day = ordinal(now)?;
    let (mut year, mut upper) = (1, 10_000);
    while upper - year > 1 {
        let mid = year + (upper - year) / 2;
        if january(mid) <= day {
            year = mid;
        } else {
            upper = mid;
        }
    }

    // From March onward an extra day depends on the next year. For
    // February 29 that also gives the clipped February 28 anniversary.
    let span_year = if day - january(year) < 59 {
        year
    } else {
        year + 1
    };
    let days = january(span_year + 1) - january(span_year);
    now.checked_add(Duration::from_secs(days * DAY))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fraction_before_midnight_belongs_to_the_previous_weekday() {
        let before = UNIX_EPOCH - Duration::from_micros(1);
        assert_eq!(ordinal(before).unwrap() % 7, 2); // Wednesday
        assert_eq!(ordinal(UNIX_EPOCH).unwrap() % 7, 3);
    }

    #[test]
    fn start_consumes_the_first_slot_in_a_partial_week() {
        let first = UNIX_EPOCH + Duration::from_secs(1_834_336_800); // Wed 16 Feb 2028
        let slots = preview_series(
            "a",
            SeriesDraft {
                guild_id: "a",
                timezone: "UTC",
                start_at: first,
                end_at: None,
                recurrence_rule: "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=6",
            },
            first,
        )
        .unwrap();
        let starts: Vec<_> = slots.iter().map(|slot| slot.start_at).collect();
        assert_eq!(
            starts,
            [0, 2, 12, 14, 16, 26].map(|day| first + Duration::from_secs(day * DAY))
        );
    }

    #[test]
    fn interval_spans_leap_years_only_when_the_leap_day_is_between_anniversaries() {
        for (timestamp, days) in [
            (951_739_200, 366),   // Feb 28, 2000
            (951_825_600, 365),   // Feb 29, 2000 clips to Feb 28
            (1_803_902_400, 366), // Mar 1, 2027
            (1_836_734_400, 365), // Mar 15, 2028
            (4_076_049_600, 365), // Mar 1, 2099, no leap day in 2100
        ] {
            let at = UNIX_EPOCH + Duration::from_secs(timestamp);
            assert_eq!(anniversary(at), Some(at + Duration::from_secs(days * DAY)));
        }
    }

    #[test]
    fn a_weekly_anchor_must_be_selected_and_count_survives_a_long_gap() {
        assert!(Rule::parse("FREQ=WEEKLY;BYDAY=SU", 0).is_none());
        let rule = Rule::parse("RRULE:count=3;FREQ=Weekly;BYDAY=su,mo;interval=50000", 6).unwrap();
        assert!(rule.includes(6, 0));
        assert!(!rule.includes(6, 1));
        assert!(rule.includes(6, 350_000 - 6));
        assert!(rule.includes(6, 350_000));
        assert!(!rule.includes(6, 700_000 - 6));
    }
}
