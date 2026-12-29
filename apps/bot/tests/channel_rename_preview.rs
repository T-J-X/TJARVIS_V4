//! Independent synthetic examples for the read-only Dynamic Channel Names inspector.
//! Only the server-side fixture needs the guild, module and channel identities.
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{json, Value};
use tjarvis_modules::dynamic_channels::{
    rename_cadence, select_rename, ChannelTemplate, RenderedName, SyncedChannel, UpdateWindow,
};

const GUILD: &str = "guild-1111";
const MODULE: &str = "dynamic-channel-names";
const CHANNEL: SyncedChannel<'static> = SyncedChannel {
    guild_id: GUILD,
    channel_id: "c-1",
    current_name: "general",
    is_current: true,
    can_manage: true,
};

fn example(
    proposed: &str,
    minimum: i32,
    elapsed: u64,
    limits_clear: bool,
    expect_candidate: bool,
) -> Option<Value> {
    let template = ChannelTemplate {
        guild_id: GUILD,
        channel_id: CHANNEL.channel_id,
        template_hash: "sample-revision",
        enabled: true,
        is_current: true,
        min_refresh_seconds: minimum,
        last_rendered_name: Some(CHANNEL.current_name),
        last_updated_at: Some(UNIX_EPOCH),
    };
    let window = UpdateWindow {
        guild_id: GUILD,
        channel_id: CHANNEL.channel_id,
        template_hash: template.template_hash,
        now: UNIX_EPOCH + Duration::from_secs(elapsed),
        bucket_time: "sample-window",
        rate_limits_clear: limits_clear,
    };
    let render = RenderedName {
        guild_id: GUILD,
        channel_id: CHANNEL.channel_id,
        template_hash: template.template_hash,
        bucket_time: window.bucket_time,
        name: proposed,
    };

    // The hash sign is display decoration only. All engine inputs are bare names.
    assert!(!CHANNEL.current_name.contains('#') && !render.name.contains('#'));
    assert_eq!(
        select_rename(GUILD, template, Some(CHANNEL), render, window).is_some(),
        expect_candidate
    );
    let view = rename_cadence(GUILD, template, Some(CHANNEL), render, window)?;
    assert_eq!(view.minimum_interval.subsec_nanos(), 0);
    assert_eq!(view.remaining.subsec_nanos(), 0);
    Some(json!({
        "minimum_seconds": view.minimum_interval.as_secs(),
        "name_changed": view.name_changed,
        "proposed_name": format!("#{}", render.name),
        "rate_limits_clear": view.rate_limits_clear,
        "remaining_seconds": view.remaining.as_secs(),
    }))
}

#[test]
fn invalid_intervals_cannot_supply_a_preview_even_after_a_long_wait() {
    for minimum in [i32::MIN, -1, 0, 599] {
        assert!(example("general-18-30", minimum, 3_600, true, false).is_none());
    }
}

#[test]
fn dashboard_sample_matches_the_scoped_rename_checks() {
    assert!(tjarvis_modules::is_launch_module(MODULE));
    let changed = "general-18-30";
    let projected = json!({
        "channel_id": CHANNEL.channel_id,
        "current_name": format!("#{}", CHANNEL.current_name),
        "examples": [
            example(changed, 900, 600, true, false).unwrap(),
            example(CHANNEL.current_name, 600, 600, true, false).unwrap(),
            example(changed, 600, 600, false, false).unwrap(),
            example(changed, 900, 900, true, true).unwrap(),
        ],
        "guild_id": GUILD,
        "module_id": MODULE,
    });
    // Exact pretty JSON also rejects duplicate or extra fields in the shared sample.
    let fixture = include_str!("../../dashboard/app/lib/channel-rename.sample.json");
    assert_eq!(fixture, format!("{projected:#}\n"));
}
