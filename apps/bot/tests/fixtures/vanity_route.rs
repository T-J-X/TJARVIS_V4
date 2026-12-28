//! Synthetic public binding metadata only. No rankings, profile reads or output.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::personalizer::{VanityBinding, VanityMatches, VanityRoute};

const MODULE: &str = "bot-personalizer-and-leaderboard";
const SLUG: &str = "fixture-board";
const ORIGINAL: VanityBinding<'static> = VanityBinding {
    guild_id: "guild-a",
    slug: SLUG,
    enabled: true,
};
const REASSIGNED: VanityBinding<'static> = VanityBinding {
    guild_id: "guild-b",
    ..ORIGINAL
};
const RENAMED: VanityBinding<'static> = VanityBinding {
    slug: "other-board",
    ..ORIGINAL
};
const DISABLED: VanityBinding<'static> = VanityBinding {
    enabled: false,
    ..ORIGINAL
};

struct Probe<'a> {
    route: VanityRoute<'a>,
    queried_guild_id: &'a str,
    queried_slug: &'a str,
    now: SystemTime,
    observed_at: SystemTime,
    rows: &'static [VanityBinding<'static>],
    checked: Cell<Option<bool>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord operation.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(matches!(
            event.event_type.as_str(),
            "MESSAGE_CREATE" | "GUILD_MEMBER_UPDATE"
        ));
        let matches = VanityMatches {
            queried_guild_id: self.queried_guild_id,
            queried_slug: self.queried_slug,
            rows: self.rows,
            as_of: self.observed_at,
            complete: true,
        };
        let current = self.route.matches_current(
            context.guild_id.as_deref().unwrap(),
            self.now,
            Some(matches),
        );
        assert!(self.checked.replace(Some(current)).is_none());
        // The outward result reveals only that the callback ran.
        DispatchResult::Dispatched
    }
}

impl<'a> Probe<'a> {
    fn pin(config: &'a CompiledRuntimeConfig, now: SystemTime) -> Self {
        let guild = config.guild_id.as_str();
        Self {
            route: VanityRoute::pin(guild, SLUG).unwrap(),
            queried_guild_id: guild,
            queried_slug: SLUG,
            now,
            observed_at: now,
            rows: &[],
            checked: Cell::new(None),
        }
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Option<bool>) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        assert!(self.checked.take() == expected);
        if event.guild_id != context.guild_id {
            assert!(matches!(result, DispatchResult::Error(_)));
        } else if expected.is_some() {
            assert!(matches!(result, DispatchResult::Dispatched));
        } else {
            assert!(matches!(result, DispatchResult::Ignored));
        }
    }
}

fn events(guild: &str) -> [Event; 2] {
    [
        frame(
            "MESSAGE_CREATE",
            json!({"guild_id":guild,"id":"message","channel_id":"channel"}),
        ),
        frame(
            "GUILD_MEMBER_UPDATE",
            json!({"guild_id":guild,"user":{"id":"fixture"},"roles":[]}),
        ),
    ]
}

#[test]
fn retry_keeps_the_original_guild_and_slug_even_after_reassignment() {
    const CHANGED: &[&[VanityBinding<'static>]] = &[
        &[DISABLED],
        &[RENAMED],
        &[ORIGINAL, REASSIGNED],
        &[RENAMED, REASSIGNED],
        &[REASSIGNED],
    ];
    let mut input = rows("guild-a", 1, "live", &["active"]);
    let a = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("guild-a", 1, "disabled", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let retry = UNIX_EPOCH + Duration::from_secs(1);
    for (first, other) in events("guild-a").iter().zip(events("guild-b")) {
        let mut original = Probe::pin(&a, UNIX_EPOCH);
        original.rows = &[ORIGINAL];
        original.check(&a, first, Some(true));
        original.check(&locked, first, None);
        original.check(&disabled, first, None);
        original.check(&b, first, None);
        original.check(&b, &other, Some(false));

        original.now = retry;
        original.check(&a, first, Some(false));
        original.observed_at = retry;
        original.check(&a, first, Some(true));
        // Supply all matches by guild OR slug, including the conflicting pair.
        for &matches in CHANGED {
            original.rows = matches;
            original.check(&a, first, Some(false));
        }
        let mut fresh = Probe::pin(&b, retry);
        fresh.rows = &[REASSIGNED];
        fresh.check(&b, &other, Some(true));
    }
}

#[test]
fn listed_commands_do_not_register_an_interaction_callback() {
    let config = plan(rows("guild-a", 1, "live", &["active"]));
    let mut probe = Probe::pin(&config, UNIX_EPOCH);
    probe.rows = &[ORIGINAL];
    let manifest = tjarvis_modules::module_definition(MODULE).unwrap();
    for command in ["/leaderboard", "/profile"] {
        assert!(manifest.commands_registered.contains(&command));
        let event = frame(
            "INTERACTION_CREATE",
            json!({
                "guild_id":"guild-a", "id":"interaction", "type":2,
                "data":{"name":command.trim_start_matches('/')}
            }),
        );
        probe.check(&config, &event, None);
    }
}

#[test]
fn routed_retries_require_both_exact_lookup_keys_even_when_the_row_is_unchanged() {
    let active = plan(rows(ORIGINAL.guild_id, 1, "live", &["active"]));
    let mut probe = Probe::pin(&active, UNIX_EPOCH);
    probe.rows = &[ORIGINAL];
    for event in events(ORIGINAL.guild_id) {
        probe.check(&active, &event, Some(true));
        // Either key alone can return this row. Keep the pin, frame and row fixed.
        for (guild, slug) in [
            (REASSIGNED.guild_id, SLUG),
            (ORIGINAL.guild_id, RENAMED.slug),
            ("Guild-a", SLUG),
            (ORIGINAL.guild_id, "Fixture-board"),
        ] {
            probe.queried_guild_id = guild;
            probe.queried_slug = slug;
            probe.check(&active, &event, Some(false));
            probe.queried_guild_id = ORIGINAL.guild_id;
            probe.queried_slug = SLUG;
            probe.check(&active, &event, Some(true));
        }
    }
}
