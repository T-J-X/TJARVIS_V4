//! Synthetic routes. The module stays disabled. Exercise the local planners
//! with hypothetical input, never a provider, webhook or message payload.
use serde_json::{json, Value};

use tjarvis_modules::translations::{
    language_check::{
        DirectionStatus::{Listed, NotListed},
        LanguageCheck, TestObservation, TestState,
    },
    single_route::{preview_single_routes, DisplayMode, RouteSnapshot, SingleRoute},
    MessageCreate,
};

#[path = "fixtures/translation_examples.rs"]
mod examples;
use examples::{languages, scope, CONTEXT, MODULE};
const CHANNELS: [(&str, &str); 3] = [("c-1", "en"), ("c-2", "fr"), ("c-3", "de")];

fn select(from: usize, to: usize, display: DisplayMode<'static>) -> Option<LanguageCheck<'static>> {
    let current = RouteSnapshot::new(CONTEXT.guild_id, &[]).unwrap();
    let route = SingleRoute {
        guild_id: CONTEXT.guild_id,
        route_id: "example",
        source_channel_id: CHANNELS[from].0,
        target_channel_id: CHANNELS[to].0,
        source_language: Some(CHANNELS[from].1),
        target_language: CHANNELS[to].1,
        enabled: true,
        display,
    };
    let source = MessageCreate {
        guild_id: CONTEXT.guild_id,
        channel_id: route.source_channel_id,
        message_id: "sample",
    };
    let selected = preview_single_routes(
        CONTEXT.guild_id,
        true,
        source,
        &[route],
        Some(&current),
        scope,
    )
    .ok()?;
    assert_eq!(selected.len(), 1);
    LanguageCheck::for_route(CONTEXT, selected[0])
}

#[test]
fn every_example_matches_directional_discovery_and_only_the_original_test_is_current() {
    let mesh: Value = serde_json::from_str(include_str!(
        "../../dashboard/app/lib/translation-mesh.sample.json"
    ))
    .unwrap();
    for (i, (channel, language)) in CHANNELS.iter().enumerate() {
        assert_eq!(
            mesh["nodes"][i],
            json!({"channel_id": channel, "language": language})
        );
    }
    let supplied: Value = serde_json::from_str(include_str!(
        "../../dashboard/app/lib/translation-route.sample.json"
    ))
    .unwrap();
    let inventory = languages();
    let recorded = [TestObservation {
        check: select(0, 2, DisplayMode::Embedded).unwrap(),
        passed: true,
    }];
    let mut directions = vec![];
    for (from, to) in [(0, 2), (0, 1), (1, 0), (1, 2), (2, 0), (2, 1)] {
        let embedded = select(from, to, DisplayMode::Embedded).unwrap();
        let same = (from, to) == (0, 2);
        let evidence: &[_] = if same { &recorded } else { &[] };
        let status = match embedded.diagnose(CONTEXT, Some(&inventory), Some(evidence)) {
            Listed(TestState::Passed) if same => "recorded",
            Listed(TestState::NotTested) if !same => "listed",
            NotListed if (from, to) == (2, 0) => "unlisted",
            _ => panic!("unexpected check"),
        };
        directions
            .push(json!({"source":CHANNELS[from].1, "target":CHANNELS[to].1, "status":status}));
        for alias_id in ["wa-1", "wa-2", "wa-3"] {
            let native = select(from, to, DisplayMode::WebhookNative { alias_id });
            assert_eq!(
                native.is_some(),
                matches!((to, alias_id), (0, "wa-3") | (2, "wa-2"))
            );
            if let Some(check) = native {
                assert_eq!(
                    check.diagnose(CONTEXT, Some(&inventory), Some(&recorded)),
                    if status == "unlisted" {
                        NotListed
                    } else {
                        Listed(TestState::Refresh)
                    }
                );
                assert_eq!(
                    check.diagnose(CONTEXT, Some(&inventory), Some(&[])),
                    if status == "unlisted" {
                        NotListed
                    } else {
                        Listed(TestState::NotTested)
                    }
                );
            }
        }
    }
    assert_eq!(
        supplied,
        json!({"guild_id":CONTEXT.guild_id, "module_id":MODULE, "directions":directions})
    );
}

// Two independent one-way examples share the same inventory and mappings.
// Reversing a channel never copies the destination's alias or test evidence.
#[test]
fn compare_return_checks_the_alias_manager_for_each_selected_destination() {
    use DisplayMode::{Embedded, WebhookNative};
    let index = RouteSnapshot::new(CONTEXT.guild_id, &[]).unwrap();
    let inventory = languages();
    let route = |from: usize, to: usize, route_id, display| SingleRoute {
        guild_id: CONTEXT.guild_id,
        route_id,
        source_channel_id: CHANNELS[from].0,
        target_channel_id: CHANNELS[to].0,
        source_language: Some(CHANNELS[from].1),
        target_language: CHANNELS[to].1,
        display,
        enabled: true,
    };
    let compare = |from: usize, to: usize, a, b| {
        let routes = [route(from, to, "there", a), route(to, from, "back", b)];
        let choose = |channel_id, message_id| {
            let original = MessageCreate {
                guild_id: CONTEXT.guild_id,
                channel_id,
                message_id,
            };
            let choices = preview_single_routes(
                CONTEXT.guild_id,
                true,
                original,
                &routes,
                Some(&index),
                scope,
            )
            .ok()?;
            let [actual] = choices.as_slice() else {
                return None;
            };
            LanguageCheck::for_route(CONTEXT, *actual)
        };
        let there = choose(CHANNELS[from].0, "original-a")?;
        let back = choose(CHANNELS[to].0, "original-b")?;
        there.compare_return(back, CONTEXT, Some(&inventory), Some(&[]), Some(&[]))
    };
    let en = WebhookNative { alias_id: "wa-3" };
    let de = WebhookNative { alias_id: "wa-2" };
    let other_module = WebhookNative { alias_id: "wa-1" };
    let listed = Listed(TestState::NotTested);
    assert_eq!(compare(0, 1, Embedded, en), Some([listed, listed]));
    assert_eq!(compare(0, 2, de, en), Some([listed, NotListed]));
    assert_eq!(compare(2, 0, en, de), Some([NotListed, listed]));
    for (from, to, a, b) in [
        (0, 2, en, de),
        (0, 2, de, de),
        (2, 0, en, en),
        (0, 1, other_module, en),
        (1, 0, en, other_module),
    ] {
        assert!(compare(from, to, a, b).is_none());
    }
}
