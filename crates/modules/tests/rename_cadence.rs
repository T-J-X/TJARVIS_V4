//! Synthetic caller of the public cadence and selection APIs.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::dynamic_channels::{
    rename_cadence, select_rename, ChannelTemplate, RenderedName, SyncedChannel, UpdateWindow,
};

#[test]
fn a_new_success_and_changed_clearance_supersede_an_open_preview() {
    let mut template = ChannelTemplate {
        guild_id: "guild",
        channel_id: "display",
        template_hash: "revision",
        enabled: true,
        is_current: true,
        min_refresh_seconds: 600,
        last_rendered_name: None,
        last_updated_at: None,
    };
    let target = Some(SyncedChannel {
        guild_id: template.guild_id,
        channel_id: template.channel_id,
        current_name: "visible",
        is_current: true,
        can_manage: true,
    });
    let mut window = UpdateWindow {
        guild_id: template.guild_id,
        channel_id: template.channel_id,
        template_hash: template.template_hash,
        now: UNIX_EPOCH + Duration::from_secs(1_200),
        bucket_time: "bucket",
        rate_limits_clear: true,
    };
    let mut render = RenderedName {
        guild_id: template.guild_id,
        channel_id: template.channel_id,
        template_hash: template.template_hash,
        bucket_time: window.bucket_time,
        name: "pending",
    };
    let evaluate = |snapshot, render, window| {
        (
            rename_cadence("guild", snapshot, target, render, window),
            select_rename("guild", snapshot, target, render, window).is_some(),
        )
    };
    let (initial, selected) = evaluate(template, render, window);
    assert!(initial.unwrap().remaining.is_zero() && selected);

    // Another update succeeded a quarter second after the first preview.
    let fraction = Duration::from_millis(250);
    template.last_updated_at = Some(window.now + fraction);
    template.last_rendered_name = Some("earlier");
    window.now += Duration::from_secs(600);
    window.bucket_time = "next";
    assert_eq!(evaluate(template, render, window), (None, false));
    render.bucket_time = window.bucket_time;
    let (waiting, selected) = evaluate(template, render, window);
    assert_eq!(waiting.unwrap().remaining, fraction);
    assert!(!selected);

    window.now += fraction;
    window.rate_limits_clear = false;
    let (blocked, selected) = evaluate(template, render, window);
    let blocked = blocked.unwrap();
    assert!(blocked.remaining.is_zero() && blocked.name_changed);
    assert!(!blocked.rate_limits_clear && !selected);
    window.rate_limits_clear = true;
    assert!(evaluate(template, render, window).1);

    // A timestamp paired with a malformed name is still unusable history.
    template.last_rendered_name = Some("prior\nname");
    assert_eq!(evaluate(template, render, window), (None, false));
}
