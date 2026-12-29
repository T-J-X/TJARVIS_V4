//! Synthetic routes. The module stays disabled. Exercise the local planners
//! with hypothetical input, never a provider, webhook or message payload.
use serde_json::{json, Value};
use std::time::UNIX_EPOCH;
use tjarvis_modules::translations::{
    language_check::{
        CheckContext,
        DirectionStatus::{Listed, NotListed},
        LanguageCheck, LanguageInventory, ReportedDirection, TestObservation, TestState,
    },
    single_route::{preview_single_routes, DisplayMode, RouteSnapshot, SingleRoute},
    MessageCreate,
};

const CONTEXT: CheckContext<'static> = CheckContext {
    guild_id: "guild-1111",
    provider_ref: "sample-list",
    draft_ref: "original",
    as_of: UNIX_EPOCH,
};
const MODULE: &str = "translations-and-language-mesh";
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
        |guild, alias, module, channel| {
            guild == CONTEXT.guild_id
                && module == MODULE
                && matches!((channel, alias), ("c-1", "wa-3") | ("c-3", "wa-2"))
        },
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
    let pairs = [
        ("en", "fr"),
        ("en", "de"),
        ("fr", "en"),
        ("fr", "de"),
        ("de", "fr"),
    ]
    .map(|(source, target)| ReportedDirection {
        context: CONTEXT,
        source,
        target,
    });
    let inventory = LanguageInventory::from_complete(CONTEXT, &pairs).unwrap();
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
