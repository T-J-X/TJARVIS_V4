//! Offline eligibility for one already rendered dynamic channel name.

use std::fmt;
use std::time::{Duration, SystemTime};

/// The caller resolves the unique live template for this guild and channel.
/// Supply the last successful name and timestamp together, including across
/// template edits. Two absent values assert there has never been a success.
#[derive(Clone, Copy)]
pub struct ChannelTemplate<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub template_hash: &'a str,
    pub enabled: bool,
    pub is_current: bool,
    pub min_refresh_seconds: i32,
    pub last_rendered_name: Option<&'a str>,
    pub last_updated_at: Option<SystemTime>,
}

/// A synced target. Only positive, current platform confirmation of
/// `discord.channels.manage` on this exact channel sets `can_manage`.
#[derive(Clone, Copy)]
pub struct SyncedChannel<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub current_name: &'a str,
    pub is_current: bool,
    pub can_manage: bool,
}

/// Final name and the scope, template hash and window pinned at render time.
#[derive(Clone, Copy)]
pub struct RenderedName<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub template_hash: &'a str,
    pub bucket_time: &'a str,
    pub name: &'a str,
}

/// The platform resolves the current window independently of the render.
/// Bind the decision to the exact rename even when bucket labels coincide.
/// Only set `rate_limits_clear` if route and global limits permit it at `now`.
#[derive(Clone, Copy)]
pub struct UpdateWindow<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub template_hash: &'a str,
    pub now: SystemTime,
    pub bucket_time: &'a str,
    pub rate_limits_clear: bool,
}

#[derive(PartialEq, Eq)]
pub struct RenameCandidate {
    key: String,
}

impl RenameCandidate {
    /// Contract 04 key for the central delivery queue. Keep it out of logs.
    pub fn idempotency_key(&self) -> &str {
        &self.key
    }
}

impl fmt::Debug for RenameCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RenameCandidate([redacted])")
    }
}

fn usable_name(name: &str) -> bool {
    !name.trim().is_empty() && !name.chars().any(char::is_control)
}

/// Timing and comparison only. A zero wait does not authorize delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenameCadence {
    pub minimum_interval: Duration,
    /// Time left on the configured interval, independent of Discord resets.
    pub remaining: Duration,
    /// True only when the render differs from both known names.
    pub name_changed: bool,
    /// Current platform confirmation for this target. No reset time is inferred.
    pub rate_limits_clear: bool,
}

/// Inspect one current, authorized destination. The caller checks viewer
/// access and supplies the same validated inputs as for [`select_rename`].
/// Missing or inconsistent evidence yields no diagnostic. The result contains
/// no names, identifiers or queue key and cannot be used to select a rename.
pub fn rename_cadence(
    trusted_guild_id: &str,
    template: ChannelTemplate<'_>,
    target: Option<SyncedChannel<'_>>,
    render: RenderedName<'_>,
    window: UpdateWindow<'_>,
) -> Option<RenameCadence> {
    let target = target?;
    if !template.enabled
        || !template.is_current
        || !target.is_current
        || !target.can_manage
        || template.min_refresh_seconds < 600
    {
        return None;
    }

    let segments = [
        trusted_guild_id,
        template.channel_id,
        template.template_hash,
        window.bucket_time,
    ];
    if !segments
        .into_iter()
        .all(|part| part != "*" && crate::valid_key_segment(part))
        || template.guild_id != trusted_guild_id
        || target.guild_id != trusted_guild_id
        || render.guild_id != trusted_guild_id
        || window.guild_id != trusted_guild_id
        || target.channel_id != template.channel_id
        || render.channel_id != template.channel_id
        || window.channel_id != template.channel_id
        || render.template_hash != template.template_hash
        || window.template_hash != template.template_hash
        || render.bucket_time != window.bucket_time
    {
        return None;
    }

    if !usable_name(target.current_name) || !usable_name(render.name) {
        return None;
    }
    let minimum_interval = Duration::from_secs(template.min_refresh_seconds as u64);
    let remaining = match (template.last_rendered_name, template.last_updated_at) {
        (None, None) => Duration::ZERO,
        (Some(previous), Some(updated_at)) if usable_name(previous) => {
            let elapsed = window.now.duration_since(updated_at).ok()?;
            minimum_interval.saturating_sub(elapsed)
        }
        _ => return None,
    };
    Some(RenameCadence {
        minimum_interval,
        remaining,
        name_changed: render.name != target.current_name
            && template.last_rendered_name != Some(render.name),
        rate_limits_clear: window.rate_limits_clear,
    })
}

/// Compare final names exactly. The caller validates Discord name rules,
/// supplies trusted live access and complete history, and resolves any 429
/// reset through the platform. Missing or stale targets cannot qualify.
///
/// Selection does not reserve a rename. The delivery layer must recheck
/// current state and elapsed time per channel and atomically claim the key.
/// Different windows can still be less than 600 seconds apart.
pub fn select_rename(
    trusted_guild_id: &str,
    template: ChannelTemplate<'_>,
    target: Option<SyncedChannel<'_>>,
    render: RenderedName<'_>,
    window: UpdateWindow<'_>,
) -> Option<RenameCandidate> {
    let cadence = rename_cadence(trusted_guild_id, template, target, render, window)?;
    if !cadence.rate_limits_clear || !cadence.name_changed || !cadence.remaining.is_zero() {
        return None;
    }

    Some(RenameCandidate {
        key: format!(
            "dynamic_channel:update:{trusted_guild_id}:{}:{}:{}",
            template.channel_id, template.template_hash, window.bucket_time
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    const TEMPLATE: ChannelTemplate<'static> = ChannelTemplate {
        guild_id: "guild-a",
        channel_id: "channel-b",
        template_hash: "hash-c",
        enabled: true,
        is_current: true,
        min_refresh_seconds: 600,
        last_rendered_name: None,
        last_updated_at: None,
    };
    const TARGET: SyncedChannel<'static> = SyncedChannel {
        guild_id: TEMPLATE.guild_id,
        channel_id: TEMPLATE.channel_id,
        current_name: "Local time 10:20",
        is_current: true,
        can_manage: true,
    };
    const WINDOW: UpdateWindow<'static> = UpdateWindow {
        guild_id: TEMPLATE.guild_id,
        channel_id: TEMPLATE.channel_id,
        template_hash: TEMPLATE.template_hash,
        now: UNIX_EPOCH,
        bucket_time: "1200",
        rate_limits_clear: true,
    };
    const RENDER: RenderedName<'static> = RenderedName {
        guild_id: TEMPLATE.guild_id,
        channel_id: TEMPLATE.channel_id,
        template_hash: TEMPLATE.template_hash,
        bucket_time: WINDOW.bucket_time,
        name: "Local time 10:30",
    };

    #[test]
    fn cadence_preserves_the_exact_remaining_interval() {
        let template = ChannelTemplate {
            min_refresh_seconds: 900,
            last_rendered_name: Some("earlier"),
            last_updated_at: Some(UNIX_EPOCH),
            ..TEMPLATE
        };
        let interval = Duration::from_secs(900);
        let tick = Duration::from_micros(1);
        for (elapsed, expected) in [
            (Duration::from_secs(600), Duration::from_secs(300)),
            (interval - tick, tick),
            (interval, Duration::ZERO),
            (interval + tick, Duration::ZERO),
        ] {
            let window = UpdateWindow {
                now: UNIX_EPOCH + elapsed,
                ..WINDOW
            };
            let view =
                rename_cadence(TEMPLATE.guild_id, template, Some(TARGET), RENDER, window).unwrap();
            assert_eq!(view.minimum_interval, interval);
            assert_eq!(view.remaining, expected);
            let candidate =
                select_rename(TEMPLATE.guild_id, template, Some(TARGET), RENDER, window);
            assert_eq!(candidate.is_some(), expected.is_zero());
        }
    }

    #[test]
    fn a_zero_wait_is_independent_of_name_changes_and_platform_limits() {
        for (name, clear, changed) in [
            (TARGET.current_name, true, false),
            (RENDER.name, false, true),
            (RENDER.name, true, true),
        ] {
            let render = RenderedName { name, ..RENDER };
            let window = UpdateWindow {
                rate_limits_clear: clear,
                ..WINDOW
            };
            let view =
                rename_cadence(TEMPLATE.guild_id, TEMPLATE, Some(TARGET), render, window).unwrap();
            assert_eq!(view.minimum_interval, Duration::from_secs(600));
            assert!(view.remaining.is_zero());
            assert_eq!(view.name_changed, changed);
            assert_eq!(view.rate_limits_clear, clear);
            let candidate =
                select_rename(TEMPLATE.guild_id, TEMPLATE, Some(TARGET), render, window);
            assert_eq!(candidate.is_some(), clear && changed);
        }
    }

    #[test]
    fn cadence_requires_current_authority_and_complete_history() {
        let inspect =
            |template, target| rename_cadence(TEMPLATE.guild_id, template, target, RENDER, WINDOW);
        assert!(inspect(TEMPLATE, None).is_none());
        let mut denied = TARGET;
        denied.can_manage = false;
        assert!(inspect(TEMPLATE, Some(denied)).is_none());
        let mut template = TEMPLATE;
        template.last_rendered_name = Some(RENDER.name);
        assert!(inspect(template, Some(TARGET)).is_none());
        template.last_updated_at = Some(WINDOW.now + Duration::from_secs(1));
        assert!(inspect(template, Some(TARGET)).is_none());
        template.last_updated_at = Some(WINDOW.now);
        let view = inspect(template, Some(TARGET)).unwrap();
        assert!(!view.name_changed);
        assert_eq!(view.remaining, view.minimum_interval);
    }

    #[test]
    fn changing_values_in_one_window_share_a_private_delivery_key() {
        let candidate = |name| {
            select_rename(
                TEMPLATE.guild_id,
                TEMPLATE,
                Some(TARGET),
                RenderedName { name, ..RENDER },
                WINDOW,
            )
            .unwrap()
        };
        let initial = candidate(RENDER.name);
        assert_eq!(
            initial.idempotency_key(),
            "dynamic_channel:update:guild-a:channel-b:hash-c:1200"
        );
        assert_eq!(candidate("Local time 10:31"), initial);
        assert_eq!(format!("{initial:?}"), "RenameCandidate([redacted])");
    }

    #[test]
    fn a_clear_window_cannot_be_reused_for_another_rename() {
        // All other inputs agree and share the same opaque bucket label.
        for (guild_id, channel_id, template_hash) in [
            ("guild-x", TARGET.channel_id, TEMPLATE.template_hash),
            (TARGET.guild_id, "channel-x", TEMPLATE.template_hash),
            (TARGET.guild_id, TARGET.channel_id, "hash-x"),
        ] {
            let template = ChannelTemplate {
                guild_id,
                channel_id,
                template_hash,
                ..TEMPLATE
            };
            let target = SyncedChannel {
                guild_id,
                channel_id,
                ..TARGET
            };
            let render = RenderedName {
                guild_id,
                channel_id,
                template_hash,
                ..RENDER
            };
            assert!(rename_cadence(guild_id, template, Some(target), render, WINDOW).is_none());
            assert!(select_rename(guild_id, template, Some(target), render, WINDOW).is_none());
        }
    }

    #[test]
    fn a_new_bucket_does_not_reset_the_actual_refresh_interval() {
        let last = UNIX_EPOCH + Duration::from_secs(1199);
        let eligible = |min_refresh_seconds, now| {
            let template = ChannelTemplate {
                min_refresh_seconds,
                last_updated_at: Some(last),
                last_rendered_name: Some("Local time 10:10"),
                ..TEMPLATE
            };
            select_rename(
                TEMPLATE.guild_id,
                template,
                Some(TARGET),
                RENDER,
                UpdateWindow { now, ..WINDOW },
            )
            .is_some()
        };
        let due = last + Duration::from_secs(600);
        assert!(!eligible(600, UNIX_EPOCH));
        assert!(!eligible(600, last + Duration::from_secs(1)));
        assert!(!eligible(600, due - Duration::from_micros(1)));
        assert!(eligible(600, due));
        assert!(!eligible(599, due));
        assert!(!eligible(900, due));
        assert!(eligible(900, last + Duration::from_secs(900)));
    }

    #[test]
    fn neither_synchronized_nor_previously_rendered_names_trigger_a_loop() {
        let window = UpdateWindow {
            now: UNIX_EPOCH + Duration::from_secs(600),
            ..WINDOW
        };
        for (previous, updated_at, name) in [
            (None, None, TARGET.current_name),
            (Some(RENDER.name), Some(UNIX_EPOCH), RENDER.name),
            (Some("old"), None, RENDER.name),
            (None, Some(UNIX_EPOCH), RENDER.name),
            (None, None, " "),
        ] {
            let template = ChannelTemplate {
                last_rendered_name: previous,
                last_updated_at: updated_at,
                ..TEMPLATE
            };
            let render = RenderedName { name, ..RENDER };
            assert!(
                select_rename(TEMPLATE.guild_id, template, Some(TARGET), render, window).is_none()
            );
        }
    }

    #[test]
    fn the_target_and_render_must_still_match_the_current_template() {
        for template in [
            ChannelTemplate {
                enabled: false,
                ..TEMPLATE
            },
            ChannelTemplate {
                is_current: false,
                ..TEMPLATE
            },
        ] {
            assert!(
                select_rename(TEMPLATE.guild_id, template, Some(TARGET), RENDER, WINDOW).is_none()
            );
        }
        assert!(select_rename("guild-x", TEMPLATE, Some(TARGET), RENDER, WINDOW).is_none());
        let select =
            |target, render| select_rename(TEMPLATE.guild_id, TEMPLATE, target, render, WINDOW);
        assert!(select(None, RENDER).is_none());
        for target in [
            SyncedChannel {
                guild_id: "guild-x",
                ..TARGET
            },
            SyncedChannel {
                channel_id: "channel-x",
                ..TARGET
            },
            SyncedChannel {
                is_current: false,
                ..TARGET
            },
            SyncedChannel {
                can_manage: false,
                ..TARGET
            },
        ] {
            assert!(select(Some(target), RENDER).is_none());
        }
        for render in [
            RenderedName {
                guild_id: "guild-x",
                ..RENDER
            },
            RenderedName {
                channel_id: "channel-x",
                ..RENDER
            },
            RenderedName {
                template_hash: "old",
                ..RENDER
            },
            RenderedName {
                bucket_time: "old",
                ..RENDER
            },
        ] {
            assert!(select(Some(TARGET), render).is_none());
        }
        let blocked = UpdateWindow {
            rate_limits_clear: false,
            ..WINDOW
        };
        assert!(
            select_rename(TEMPLATE.guild_id, TEMPLATE, Some(TARGET), RENDER, blocked).is_none()
        );
    }

    #[test]
    fn a_consistent_but_ambiguous_key_cannot_identify_a_rename() {
        for bad in ["", "*", "p:q", "p q", "p\nq", "p\0q"] {
            for (guild_id, channel_id, template_hash, bucket_time) in [
                (bad, "channel", "digest", "100"),
                ("guild", bad, "digest", "100"),
                ("guild", "channel", bad, "100"),
                ("guild", "channel", "digest", bad),
            ] {
                let template = ChannelTemplate {
                    guild_id,
                    channel_id,
                    template_hash,
                    ..TEMPLATE
                };
                let target = SyncedChannel {
                    guild_id,
                    channel_id,
                    ..TARGET
                };
                let render = RenderedName {
                    guild_id,
                    channel_id,
                    template_hash,
                    bucket_time,
                    ..RENDER
                };
                let window = UpdateWindow {
                    guild_id,
                    channel_id,
                    template_hash,
                    bucket_time,
                    ..WINDOW
                };
                assert!(select_rename(guild_id, template, Some(target), render, window).is_none());
            }
        }
    }
}
