//! Test-only RFC 5545 subset. See the proposed Events iCalendar ADR.
//! No files, credentials, participants, calendar providers or writes.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{recurrence::Occurrence, EventInstance};

const MAX_BYTES: usize = 2048;
const PRODUCT: &str = "PRODID:-//TJARVIS//Events Preview//EN";
const A: &str = "Team A";
const B: &str = "Team B, planes; gliders \\ kites\nSecond workshop ✈️ ✈️ ✈️ ✈️ ✈️ ✈️";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Export,
    Review,
}

#[derive(Clone, Copy)]
struct Row {
    event: EventInstance<'static>,
    zone: &'static str,
    slot: Occurrence,
    summary: &'static str,
    modified: SystemTime,
    observed: SystemTime,
}

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        self.event.guild_id == other.event.guild_id
            && self.event.id == other.event.id
            && self.event.status == other.event.status
            && self.zone == other.zone
            && self.slot == other.slot
            && self.summary == other.summary
            && self.modified == other.modified
            && self.observed == other.observed
    }
}
impl Eq for Row {}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Binding {
    row: Row,
    uid: u128, // Preassigned external identity. Never derived from a Discord ID.
}

#[derive(Clone, Copy)]
struct Decision {
    actor: &'static str,
    operation: Operation,
    approved: Binding,
    events_enabled: bool,
    paid: bool,
    authorized: bool,
}

#[derive(Clone)]
struct Request {
    guild: &'static str,
    actor: &'static str,
    instance: &'static str,
    now: SystemTime,
    decisions: Vec<Decision>,
    known: Vec<Binding>,
}

// The platform supplies both observations independently of the calendar.
// A file may never pick a guild, instance, permission or UID mapping.
impl Request {
    fn checked<'a>(
        &self,
        op: Operation,
        lookup: impl FnOnce(&str, &str) -> &'a [Row],
    ) -> Option<Binding> {
        let ([decision], [known]) = (self.decisions.as_slice(), self.known.as_slice()) else {
            return None;
        };
        let row = known.row;
        if [self.guild, self.actor, self.instance]
            .iter()
            .any(|id| id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
            || decision.actor != self.actor
            || decision.operation != op
            || !decision.events_enabled
            || !decision.paid
            || !decision.authorized
            || decision.approved != *known
            || known.uid == 0
            || row.event.guild_id != self.guild
            || row.event.id != self.instance
            || row.observed != self.now
            || row.modified > self.now
            || row.event.status != "scheduled"
            || row.zone != "UTC"
            || row.slot.end_at.is_some_and(|end| end <= row.slot.start_at)
            || !matches!(row.summary, A | B)
        {
            return None;
        }
        (lookup(self.guild, self.instance) == [row]).then_some(*known)
    }

    fn export<'a>(&self, lookup: impl FnOnce(&str, &str) -> &'a [Row]) -> Option<String> {
        let Binding { row, uid } = self.checked(Operation::Export, lookup)?;
        let modified = stamp(row.modified)?;
        let start = stamp(row.slot.start_at)?;
        let mut out = format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{PRODUCT}\r\nBEGIN:VEVENT\r\n\
             UID:{uid:032x}\r\nDTSTAMP:{modified}\r\nDTSTART:{start}\r\n"
        );
        if let Some(end) = row.slot.end_at {
            out.push_str(&format!("DTEND:{}\r\n", stamp(end)?));
        }
        let text = row
            .summary
            .replace('\\', "\\\\")
            .replace(',', "\\,")
            .replace(';', "\\;")
            .replace('\n', "\\n");
        // RFC 5545 §§3.1 and 3.3.11. The continuation space costs one octet.
        let mut width = 0;
        for ch in "SUMMARY:".chars().chain(text.chars()) {
            if width + ch.len_utf8() > 75 {
                out.push_str("\r\n ");
                width = 1;
            }
            out.push(ch);
            width += ch.len_utf8();
        }
        out.push_str("\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
        (out.len() <= MAX_BYTES).then_some(out)
    }

    fn review<'a, 'b>(
        &self,
        lookup: impl FnOnce(&str, &str) -> &'a [Row],
        read: impl FnOnce() -> &'b [u8],
    ) -> Option<(Occurrence, String)> {
        let Binding { row, uid } = self.checked(Operation::Review, lookup)?;
        let file = read();
        if file.len() > MAX_BYTES {
            return None;
        }
        let mut lines = Vec::<String>::new();
        for line in std::str::from_utf8(file)
            .ok()?
            .strip_suffix("\r\n")?
            .split("\r\n")
        {
            let (fold, body) = match line.strip_prefix([' ', '\t']) {
                Some(rest) => (true, rest),
                None => (false, line),
            };
            if body.is_empty() || line.len() > 75 || body.chars().any(char::is_control) {
                return None;
            }
            if fold {
                lines.last_mut()?.push_str(body);
            } else {
                if lines.len() == 11 {
                    return None;
                }
                lines.push(body.into());
            }
        }
        let [calendar, version, product, event, fields @ .., close, end] = lines.as_slice() else {
            return None;
        };
        if calendar != "BEGIN:VCALENDAR"
            || version != "VERSION:2.0"
            || product != PRODUCT
            || event != "BEGIN:VEVENT"
            || close != "END:VEVENT"
            || end != "END:VCALENDAR"
        {
            return None;
        }
        let mut properties = BTreeMap::new();
        for line in fields {
            let (name, value) = line.split_once(':')?;
            if !matches!(name, "UID" | "DTSTAMP" | "DTSTART" | "DTEND" | "SUMMARY")
                || properties.insert(name, value).is_some()
            {
                return None;
            }
        }
        if *properties.get("UID")? != format!("{uid:032x}")
            || parse_stamp(properties.get("DTSTAMP")?)? != row.modified
        {
            return None;
        }
        let slot = Occurrence {
            start_at: parse_stamp(properties.get("DTSTART")?)?,
            end_at: match properties.get("DTEND") {
                Some(value) => Some(parse_stamp(value)?),
                None => None,
            },
        };
        let mut summary = String::new();
        let mut chars = properties.get("SUMMARY")?.chars();
        while let Some(c) = chars.next() {
            summary.push(match c {
                '\\' => match chars.next()? {
                    'n' | 'N' => '\n',
                    quoted @ ('\\' | ';' | ',') => quoted,
                    _ => return None,
                },
                ',' | ';' => return None,
                plain => plain,
            });
        }
        (slot == row.slot && summary == row.summary).then_some((slot, summary))
    }
}

// UTC whole seconds in 1970–9999 only. Unsupported dates never normalize.
fn months(year: u64) -> [u64; 12] {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let feb = 28 + u64::from(leap);
    [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

fn stamp(time: SystemTime) -> Option<String> {
    let elapsed = time.duration_since(UNIX_EPOCH).ok()?;
    if elapsed.subsec_nanos() != 0 {
        return None;
    }
    let seconds = elapsed.as_secs();
    let mut day = seconds / 86_400;
    for year in 1970..=9999 {
        for (index, length) in months(year).into_iter().enumerate() {
            if day < length {
                return Some(format!(
                    "{year:04}{:02}{:02}T{:02}{:02}{:02}Z",
                    index + 1,
                    day + 1,
                    seconds / 3600 % 24,
                    seconds / 60 % 60,
                    seconds % 60
                ));
            }
            day -= length;
        }
    }
    None
}

fn parse_stamp(text: &str) -> Option<SystemTime> {
    let b = text.as_bytes();
    if b.len() != 16
        || b[8] != b'T'
        || b[15] != b'Z'
        || !b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit)
    {
        return None;
    }
    let year = text[..4].parse::<u64>().ok()?;
    let month = text[4..6].parse::<usize>().ok()?.checked_sub(1)?;
    let day = text[6..8].parse::<u64>().ok()?;
    let hour = text[9..11].parse::<u64>().ok()?;
    let minute = text[11..13].parse::<u64>().ok()?;
    let second = text[13..15].parse::<u64>().ok()?;
    let lengths = months(year);
    if year < 1970
        || day == 0
        || day > *lengths.get(month)?
        || hour >= 24
        || minute >= 60
        || second >= 60
    {
        return None;
    }
    let leaps = |y: u64| y / 4 - y / 100 + y / 400;
    let days = (year - 1970) * 365 + leaps(year - 1) - leaps(1969)
        + lengths[..month].iter().sum::<u64>()
        + day
        - 1;
    UNIX_EPOCH.checked_add(Duration::from_secs(
        days * 86_400 + hour * 3600 + minute * 60 + second,
    ))
}

// Reset examples from apps/dashboard/tests/fixtures/reset-slots.json. Only B
// has a synthetic end here, independent of any reminder or roster.
fn fixture(operation: Operation, team: &'static str) -> (Request, [Row; 1]) {
    let (instance, seconds, uid) = match team {
        A => (
            "instance-a",
            1_798_930_800,
            0x1008_94cd_352f_49db_9680_922a_22ca_4e51,
        ),
        B => (
            "instance-b",
            1_798_938_000,
            0x2753_2aa8_89d3_42b2_b792_9176_2170_0533,
        ),
        _ => unreachable!(),
    };
    let instant = |seconds| UNIX_EPOCH + Duration::from_secs(seconds);
    let guild = "guild-a";
    let actor = "reviewer";
    let now = instant(1_798_765_200);
    let row = Row {
        event: EventInstance {
            guild_id: guild,
            id: instance,
            status: "scheduled",
        },
        zone: "UTC",
        slot: Occurrence {
            start_at: instant(seconds),
            end_at: (team == B).then(|| instant(seconds + 3600)),
        },
        summary: team,
        modified: instant(1_798_761_600),
        observed: now,
    };
    let approved = Binding { row, uid };
    let decision = Decision {
        actor,
        operation,
        approved,
        events_enabled: true,
        paid: true,
        authorized: true,
    };
    (
        Request {
            guild,
            actor,
            instance,
            now,
            decisions: vec![decision],
            known: vec![approved],
        },
        [row],
    )
}

// Independently written. The summary is tab-folded and the properties are
// deliberately ordered differently from the writer's output.
const SAMPLE: &str = concat!(
    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//TJARVIS//Events Preview//EN\r\n",
    "BEGIN:VEVENT\r\nSUMMARY:Tea\r\n\tm A\r\nDTSTART:20270102T230000Z\r\n",
    "UID:100894cd352f49db9680922a22ca4e51\r\nDTSTAMP:20270101T000000Z\r\n",
    "END:VEVENT\r\nEND:VCALENDAR\r\n"
);

#[test]
fn the_two_reset_slots_keep_distinct_bindings_and_only_the_approved_fields() {
    for (team, start) in [(A, "20270102T230000Z"), (B, "20270103T010000Z")] {
        let (export, rows) = fixture(Operation::Export, team);
        let (review, _) = fixture(Operation::Review, team);
        let file = export
            .export(|g, id| {
                assert_eq!((g, id), (export.guild, export.instance));
                &rows
            })
            .unwrap();
        assert!(file.contains(&format!("DTSTART:{start}\r\n")));
        assert!(file.split("\r\n").all(|line| line.len() <= 75));
        for private in [export.guild, export.instance, export.actor] {
            assert!(!file.contains(private));
        }
        if team == B {
            assert!(file.contains("DTEND:20270103T020000Z\r\n"));
            assert!(file.contains("Team B\\, planes\\; gliders \\\\ kites\\n"));
            assert!(file.contains("\r\n ✈"));
            let unfolded = file.replace("\r\n ", "");
            assert!(review
                .review(|_, _| &rows, || unfolded.as_bytes())
                .is_none());
            let missing_end = file.replace("DTEND:20270103T020000Z\r\n", "");
            assert!(review
                .review(|_, _| &rows, || missing_end.as_bytes())
                .is_none());
        } else {
            assert!(!file.contains("DTEND"));
            assert_ne!(file, SAMPLE);
            assert_eq!(
                review.review(|_, _| &rows, || SAMPLE.as_bytes()),
                Some((rows[0].slot, A.into()))
            );
        }
        assert_eq!(
            review.review(|_, _| &rows, || file.as_bytes()),
            Some((rows[0].slot, team.into()))
        );
    }
}

#[test]
fn missing_ambiguous_foreign_or_revoked_authority_stops_both_reads() {
    let changes: [fn(&mut Request); 13] = [
        |r| r.decisions.clear(),
        |r| r.decisions.push(r.decisions[0]),
        |r| r.known.clear(),
        |r| r.known.push(r.known[0]),
        |r| r.known[0].uid += 1,
        |r| r.actor = "other",
        |r| r.guild = "guild-b",
        |r| r.instance = "instance-b",
        |r| r.now += Duration::from_secs(1),
        |r| r.decisions[0].paid = false,
        |r| r.decisions[0].events_enabled = false,
        |r| r.decisions[0].authorized = false,
        |r| r.decisions[0].approved.row.slot.end_at = Some(r.now),
    ];
    for op in [Operation::Export, Operation::Review] {
        let (original, _) = fixture(op, A);
        for change in changes {
            let mut request = original.clone();
            change(&mut request);
            assert!(request.export(|_, _| panic!("unauthorized row")).is_none());
            assert!(request
                .review(
                    |_, _| panic!("unauthorized row"),
                    || panic!("unauthorized file")
                )
                .is_none());
        }
        if op == Operation::Export {
            assert!(original.review(|_, _| panic!(), || panic!()).is_none());
        } else {
            assert!(original.export(|_, _| panic!()).is_none());
        }
    }
}

#[test]
fn a_rebound_occurrence_or_old_revision_cannot_supply_a_preview() {
    let (export, [a]) = fixture(Operation::Export, A);
    let (review, _) = fixture(Operation::Review, A);
    let (other, other_rows) = fixture(Operation::Review, B);
    let mut edited = a;
    edited.slot.start_at += Duration::from_secs(1);
    let mut stale = a;
    stale.observed = a.modified;
    let mut foreign = a;
    foreign.event.guild_id = "other";
    for rows in [
        &[][..],
        &[a, a],
        &other_rows,
        &[edited],
        &[stale],
        &[foreign],
    ] {
        assert!(export.export(|_, _| rows).is_none());
        assert!(review
            .review(|_, _| rows, || panic!("stale selection"))
            .is_none());
    }
    assert!(other
        .review(|_, _| &other_rows, || SAMPLE.as_bytes())
        .is_none());
}

#[test]
fn whole_seconds_match_independent_utc_calendar_examples() {
    // UTC datetime differences from the Unix epoch, independent of stamp().
    for (value, seconds) in [
        ("19700101T000000Z", 0),
        ("20000229T235959Z", 951_868_799),
        ("20380119T031408Z", 2_147_483_648),
        ("21000301T000000Z", 4_107_542_400),
        ("24000229T120000Z", 13_574_606_400),
        ("99991231T235959Z", 253_402_300_799),
    ] {
        let time = UNIX_EPOCH + Duration::from_secs(seconds);
        assert_eq!(parse_stamp(value), Some(time));
        assert_eq!(stamp(time).as_deref(), Some(value));
    }
    assert!(stamp(UNIX_EPOCH + Duration::from_secs(253_402_300_800)).is_none());
}

#[test]
fn utc_dates_never_normalize_ambiguous_or_invalid_values() {
    let leap = UNIX_EPOCH + Duration::from_secs(1_709_164_800);
    assert_eq!(parse_stamp("20240229T000000Z"), Some(leap));
    assert_eq!(stamp(leap).as_deref(), Some("20240229T000000Z"));
    assert!(stamp(leap + Duration::from_nanos(1)).is_none());
    for invalid in [
        "19691231T235959Z",
        "20240001T000000Z",
        "20241301T000000Z",
        "20240431T000000Z",
        "20240229T235960Z",
        "21000229T000000Z",
        "20240229T240000Z",
        "20240229T000000",
        "20240229T000000+0000",
    ] {
        assert!(parse_stamp(invalid).is_none());
    }
}

#[test]
fn strict_input_rejects_injection_unsupported_fields_and_malformed_bytes() {
    let (review, rows) = fixture(Operation::Review, A);
    let reject = |bytes: &[u8]| assert!(review.review(|_, _| &rows, || bytes).is_none());
    reject(&[b' '; MAX_BYTES + 1]);
    reject(&[0xff]);
    reject(SAMPLE.trim_end().as_bytes());
    reject(
        SAMPLE
            .replace("DTSTAMP:20270101T000000Z\r\n", "")
            .as_bytes(),
    );
    reject(SAMPLE.replace("\r\n", "\n").as_bytes());
    reject(SAMPLE.replace("Tea", &"x".repeat(76)).as_bytes());
    for (old, new) in [
        ("100894cd", "100894ce"),
        ("20270101T000000Z", "20261231T235959Z"),
        ("20270102T230000Z", "20270103T010000Z"),
        ("20270102T230000Z", "20270229T230000Z"),
        ("DTSTART:", "DTSTART;TZID=UTC:"),
        ("SUMMARY:Tea", "SUMMARY:Te\\q"),
        ("SUMMARY:Tea", "SUMMARY:Tea\rATTENDEE:unsafe"),
        ("SUMMARY:Tea", "SUMMARY:Tea\0"),
        ("SUMMARY:Tea", "SUMMARY:Tea\r\n"),
        ("VERSION:2.0", "VERSION:1.0"),
        ("BEGIN:VEVENT", " BEGIN:VEVENT"),
        ("END:VCALENDAR", "END:VTODO"),
    ] {
        reject(SAMPLE.replace(old, new).as_bytes());
    }
    for extra in [
        "UID:100894cd352f49db9680922a22ca4e51",
        "ATTENDEE:unsafe",
        "ORGANIZER:unsafe",
        "URL:unsafe",
        "ATTACH:unsafe",
        "RRULE:FREQ=DAILY",
        "BEGIN:VALARM",
        "BEGIN:VEVENT",
        "DTEND:20270103T010000Z",
    ] {
        reject(
            SAMPLE
                .replace("END:VEVENT", &format!("{extra}\r\nEND:VEVENT"))
                .as_bytes(),
        );
    }
}
