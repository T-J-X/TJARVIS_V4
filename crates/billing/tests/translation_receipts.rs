//! Synthetic, complete snapshots for a single preselected guild and SKU.
//! A replay is a fresh evaluation. Repeating an ID inside a snapshot is ambiguous.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tjarvis_billing::guild_receipts::{
    normalize_translations, GuildReceipt, ReceiptState, TranslationSku,
};

const SKU: TranslationSku<'static> = TranslationSku {
    application_id: "app-a",
    sku_id: "sku-a",
};
const GUILD: &str = "guild-a";

fn at(second: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(second)
}

fn active(id: &'static str, start: u64, end: u64) -> GuildReceipt<'static> {
    GuildReceipt {
        id,
        guild_id: Some(GUILD),
        application_id: SKU.application_id,
        sku_id: SKU.sku_id,
        state: ReceiptState::Active,
        starts_at: at(start),
        ends_at: at(end),
    }
}

fn expiry(rows: &[GuildReceipt<'_>], now: SystemTime) -> Option<SystemTime> {
    normalize_translations(SKU, GUILD, rows, now).map(|grant| {
        assert_eq!(grant.guild_id(), GUILD);
        assert_eq!(grant.module_id(), "translations-and-language-mesh");
        grant.valid_until()
    })
}

#[test]
fn validity_includes_the_start_and_excludes_the_end_on_every_replay() {
    let row = active("one", 10, 20);
    let tick = Duration::from_millis(1);
    assert!(expiry(&[], at(15)).is_none());
    for _ in 0..2 {
        for now in [row.starts_at - tick, row.ends_at, row.ends_at + tick] {
            assert!(expiry(&[row], now).is_none());
        }
        for now in [row.starts_at, row.ends_at - tick] {
            assert_eq!(expiry(&[row], now), Some(row.ends_at));
        }
    }
}

#[test]
fn only_current_overlaps_extend_the_single_grant_in_either_order() {
    let short = active("short", 10, 20);
    let long = active("long", 15, 30);
    let future = active("later", 40, 50);
    for rows in [[short, long, future], [future, long, short]] {
        assert_eq!(expiry(&rows, at(14)), Some(at(20)));
        assert_eq!(expiry(&rows, at(15)), Some(at(30)));
        assert_eq!(expiry(&rows, at(20)), Some(at(30)));
        assert!(expiry(&rows, at(30)).is_none());
        assert_eq!(expiry(&rows, at(40)), Some(at(50)));
        assert!(expiry(&rows, at(50)).is_none());
    }
}

#[test]
fn inactive_states_cannot_supply_or_extend_a_grant_even_inside_their_windows() {
    use ReceiptState::{Deleted, Expired, Pending};
    let current = active("one", 10, 20);
    for state in [Deleted, Expired, Pending] {
        let inactive = GuildReceipt {
            state,
            ..active("two", 10, 60)
        };
        assert!(expiry(&[inactive], at(15)).is_none());
        assert_eq!(expiry(&[inactive, current], at(15)), Some(at(20)));
        assert!(expiry(&[current, inactive], at(20)).is_none());
    }
}

#[test]
fn duplicate_ids_invalidate_the_snapshot_before_lifecycle_filtering() {
    let one = active("one", 10, 20);
    let deleted = GuildReceipt {
        state: ReceiptState::Deleted,
        ..one
    };
    let independent = active("two", 5, 30);
    for pair in [
        [one, one],
        [one, active("one", 10, 25)],
        [one, deleted],
        [deleted, one],
        [deleted, deleted],
    ] {
        assert!(expiry(&pair, at(15)).is_none());
        assert!(expiry(&[pair[0], independent, pair[1]], at(15)).is_none());
    }
}

#[track_caller]
fn rejects_whole_snapshot(untrusted: GuildReceipt<'_>) {
    let valid = active("valid", 10, 20);
    assert!(expiry(&[untrusted], at(15)).is_none());
    assert!(expiry(&[untrusted, valid], at(15)).is_none());
    assert!(expiry(&[valid, untrusted], at(15)).is_none());
}

#[test]
fn a_foreign_or_unverifiable_row_cannot_be_skipped_to_recover_access() {
    let current = active("other", 10, 30);
    let pending = GuildReceipt {
        state: ReceiptState::Pending,
        ..current
    };
    for row in [current, pending, active("future", 40, 50)] {
        rejects_whole_snapshot(GuildReceipt { id: "", ..row });
        rejects_whole_snapshot(GuildReceipt {
            guild_id: None,
            ..row
        });
        rejects_whole_snapshot(GuildReceipt {
            guild_id: Some("guild-A"),
            ..row
        });
        rejects_whole_snapshot(GuildReceipt {
            application_id: "app-A",
            ..row
        });
        rejects_whole_snapshot(GuildReceipt {
            sku_id: "sku-A",
            ..row
        });
    }
    for row in [current, active("past", 1, 10)] {
        rejects_whole_snapshot(GuildReceipt {
            state: ReceiptState::Unknown,
            ..row
        });
    }
    for state in [ReceiptState::Active, ReceiptState::Deleted] {
        rejects_whole_snapshot(GuildReceipt {
            state,
            ..active("empty-window", 15, 15)
        });
        rejects_whole_snapshot(GuildReceipt {
            state,
            ..active("reversed", 25, 5)
        });
    }
}

#[test]
fn matching_malformed_identifiers_are_never_trusted() {
    let current = active("other", 10, 30);
    for bad in ["", "*", " left", "right ", "a b", "a\u{a0}b", "a\0b", "a:b"] {
        rejects_whole_snapshot(GuildReceipt { id: bad, ..current });
        let guild = GuildReceipt {
            guild_id: Some(bad),
            ..current
        };
        assert!(normalize_translations(SKU, bad, &[guild], at(15)).is_none());
        let app = TranslationSku {
            application_id: bad,
            ..SKU
        };
        let row = GuildReceipt {
            application_id: bad,
            ..current
        };
        assert!(normalize_translations(app, GUILD, &[row], at(15)).is_none());
        let sku = TranslationSku { sku_id: bad, ..SKU };
        let row = GuildReceipt {
            sku_id: bad,
            ..current
        };
        assert!(normalize_translations(sku, GUILD, &[row], at(15)).is_none());
    }
}
