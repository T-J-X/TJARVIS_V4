//! Offline, pre-authorized metadata only. No lookup or access policy is wired here.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::audit::summary::{
    summarize_alias_events, AliasBatch, AliasEvent, SeverityCounts,
};
use tjarvis_webhooks::WebhookAuditEventKind::{
    self as Kind, AliasCreated, AliasDeleted, AliasFailed, AliasUpdated, AliasUsed,
};

const GUILD: &str = "guild-east";

fn tick(n: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_micros(n)
}

fn event(id: u8, action: Kind, severity: &'static str) -> AliasEvent<'static> {
    AliasEvent {
        event_id: u128::from(id).to_be_bytes(),
        guild_id: GUILD,
        event_name: action.as_str(),
        severity,
        sensitive: false,
        created_at: tick(15),
    }
}

fn complete<'a>(rows: &'a [AliasEvent<'static>]) -> AliasBatch<'a> {
    AliasBatch {
        guild_id: GUILD,
        start: tick(10),
        end: tick(20),
        complete: true,
        rows,
    }
}

fn select(action: Kind, batch: Option<AliasBatch<'_>>) -> Option<SeverityCounts> {
    summarize_alias_events(GUILD, tick(10), tick(20), action.as_str(), batch)
}

#[test]
fn producer_actions_count_recorded_severity_once_per_distinct_event() {
    let first = AliasEvent {
        created_at: tick(10),
        ..event(1, AliasCreated, "warning")
    };
    let last = AliasEvent {
        created_at: tick(19),
        ..event(2, AliasUsed, "info")
    };
    let mut rows = [
        last,
        event(3, AliasUpdated, "debug"),
        first,
        event(4, AliasDeleted, "critical"),
        event(5, AliasFailed, "error"),
        event(6, AliasUsed, "debug"),
        AliasEvent {
            created_at: last.created_at,
            ..event(7, AliasUsed, "info")
        },
        first,
        last,
    ];
    for _ in 0..2 {
        for (action, expected) in [
            (AliasCreated, [0, 0, 1, 0, 0]),
            (AliasUpdated, [1, 0, 0, 0, 0]),
            (AliasDeleted, [0, 0, 0, 0, 1]),
            (AliasUsed, [1, 2, 0, 0, 0]),
            (AliasFailed, [0, 0, 0, 1, 0]),
        ] {
            let counts = select(action, Some(complete(&rows))).unwrap();
            assert!(
                [
                    counts.debug,
                    counts.info,
                    counts.warning,
                    counts.error,
                    counts.critical
                ] == expected
            );
            assert_eq!(format!("{counts:?}"), "SeverityCounts([redacted])");
        }
        rows.reverse();
    }
}

#[test]
fn invalid_unselected_evidence_cannot_be_filtered_out_of_a_private_result() {
    let hit = event(1, AliasFailed, "error");
    let other = event(2, AliasCreated, "info");
    let distinct = event(3, AliasDeleted, "info");
    for bad in [
        AliasEvent {
            event_name: AliasUpdated.as_str(),
            ..other
        },
        AliasEvent {
            severity: "warning",
            ..other
        },
        AliasEvent {
            created_at: tick(16),
            ..other
        },
        AliasEvent {
            guild_id: "guild-west",
            ..distinct
        },
        AliasEvent {
            created_at: tick(20),
            ..distinct
        },
        AliasEvent {
            sensitive: true,
            ..distinct
        },
    ] {
        for rows in [[hit, other, bad], [bad, other, hit]] {
            for action in [AliasFailed, AliasUsed] {
                assert!(select(action, Some(complete(&rows))).is_none());
            }
        }
    }
}

#[test]
fn only_a_complete_read_for_the_requested_window_can_establish_zero_matches() {
    let rows = [event(1, AliasUsed, "info")];
    let batch = complete(&rows);
    // This row fits both substituted windows. Only the caller knows which was requested.
    for evidence in [
        None,
        Some(AliasBatch {
            complete: false,
            ..batch
        }),
        Some(AliasBatch {
            start: tick(11),
            ..batch
        }),
        Some(AliasBatch {
            end: tick(19),
            ..batch
        }),
    ] {
        assert!(select(AliasFailed, evidence).is_none());
    }
    let foreign = [AliasEvent {
        guild_id: "guild-west",
        ..rows[0]
    }];
    let outside = AliasBatch {
        guild_id: "guild-west",
        ..complete(&foreign)
    };
    assert!(select(AliasFailed, Some(outside)).is_none());
    let independent = summarize_alias_events(
        "guild-west",
        tick(10),
        tick(20),
        AliasUsed.as_str(),
        Some(outside),
    );
    assert_eq!(independent.unwrap().info, 1);
    assert_eq!(
        select(AliasFailed, Some(batch)),
        Some(SeverityCounts::default())
    );
}

#[test]
fn fixture_requires_an_independent_decision_before_reading_even_after_a_success() {
    // This gate models an external caller only. The summary cannot grant access.
    let request = (GUILD, tick(10), tick(20), AliasUsed);
    let mut reads = 0;
    let mut review = |decision| {
        if decision != Some((request, true)) {
            return None;
        }
        reads += 1;
        let (guild, start, end, action) = request;
        let rows = [event(1, AliasUsed, "info")];
        summarize_alias_events(guild, start, end, action.as_str(), Some(complete(&rows)))
    };
    assert_eq!(review(Some((request, true))).unwrap().info, 1);
    for decision in [
        None,
        Some((request, false)),
        Some((("guild-west", tick(10), tick(20), AliasUsed), true)),
        Some(((GUILD, tick(11), tick(20), AliasUsed), true)),
        Some(((GUILD, tick(10), tick(19), AliasUsed), true)),
        Some(((GUILD, tick(10), tick(20), AliasFailed), true)),
    ] {
        assert!(review(decision).is_none());
    }
    assert_eq!(reads, 1);
}
