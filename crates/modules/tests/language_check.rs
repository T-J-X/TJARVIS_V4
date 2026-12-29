//! Synthetic language discovery and observations through the actual route planners.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    language_check::{
        CheckContext, DirectionStatus::*, LanguageCheck, LanguageInventory, ReportedDirection,
        TestObservation, TestState,
    },
    single_route::{preview_single_routes, DisplayMode, RouteSnapshot, SingleRoute},
    MessageCreate,
};

const CURRENT: CheckContext<'static> = CheckContext {
    guild_id: "guild-a",
    provider_ref: "provider-a",
    draft_ref: "draft-1",
    as_of: UNIX_EPOCH,
};
const EN_FR: ReportedDirection<'static> = ReportedDirection {
    context: CURRENT,
    source: "en",
    target: "fr",
};
const MESSAGE: MessageCreate<'static> = MessageCreate {
    guild_id: CURRENT.guild_id,
    channel_id: "one",
    message_id: "original",
};
const ROUTE: SingleRoute<'static> = SingleRoute {
    guild_id: CURRENT.guild_id,
    route_id: "route",
    source_channel_id: "one",
    target_channel_id: "two",
    source_language: Some("en"),
    target_language: "fr",
    display: DisplayMode::Embedded,
    enabled: true,
};

fn single(
    context: CheckContext<'static>,
    route: SingleRoute<'static>,
    message: MessageCreate<'static>,
) -> Option<LanguageCheck<'static>> {
    let index = RouteSnapshot::new(message.guild_id, &[]).unwrap();
    let routes = [route];
    let chosen = preview_single_routes(
        message.guild_id,
        true,
        message,
        &routes,
        Some(&index),
        |guild, alias, module, channel| {
            guild == message.guild_id
                && module == "translations-and-language-mesh"
                && channel == "two"
                && matches!(alias, "example" | "second-example")
        },
    )
    .ok()?;
    LanguageCheck::for_route(context, *chosen.first()?)
}

fn selected() -> LanguageCheck<'static> {
    single(CURRENT, ROUTE, MESSAGE).unwrap()
}

fn passed(check: LanguageCheck<'_>) -> TestObservation<'_> {
    TestObservation {
        check,
        passed: true,
    }
}

#[test]
fn listed_is_directional_exact_and_not_evidence_that_a_test_ran() {
    let inventory = LanguageInventory::from_complete(
        CURRENT,
        &[
            EN_FR,
            ReportedDirection {
                source: "fr",
                target: "de",
                ..EN_FR
            },
            ReportedDirection {
                source: "de",
                target: "en",
                ..EN_FR
            },
        ],
    )
    .unwrap();
    for (source_language, target_language, expected) in [
        (Some("en"), "fr", Listed(TestState::NotTested)),
        (Some("fr"), "en", NotListed),
        (Some("en"), "de", NotListed),
        (Some("en"), "fr-CA", NotListed),
        (Some("EN"), "fr", NotListed),
        (None, "fr", SourceUnconfirmed),
        (Some("auto"), "fr", SourceUnconfirmed),
        (Some("en"), "AUTO", Refresh),
    ] {
        let route = SingleRoute {
            source_language,
            target_language,
            ..ROUTE
        };
        let check = single(CURRENT, route, MESSAGE).unwrap();
        assert_eq!(
            check.diagnose(CURRENT, Some(&inventory), Some(&[])),
            expected
        );
    }
}

#[test]
fn incomplete_duplicate_or_mixed_discovery_never_becomes_a_fallback_list() {
    let check = selected();
    let success = [passed(check)];
    assert_eq!(check.diagnose(CURRENT, None, Some(&success)), Refresh);
    assert!(LanguageInventory::from_complete(CURRENT, &[]).is_none());
    for row in [
        EN_FR,
        ReportedDirection {
            source: " en",
            ..EN_FR
        },
        ReportedDirection {
            target: "",
            ..EN_FR
        },
        ReportedDirection {
            target: "\n",
            ..EN_FR
        },
        ReportedDirection {
            source: "Auto",
            ..EN_FR
        },
        ReportedDirection {
            target: "*",
            ..EN_FR
        },
        ReportedDirection {
            context: CheckContext {
                guild_id: "guild-b",
                ..CURRENT
            },
            target: "de",
            ..EN_FR
        },
        ReportedDirection {
            context: CheckContext {
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..CURRENT
            },
            target: "de",
            ..EN_FR
        },
    ] {
        assert!(LanguageInventory::from_complete(CURRENT, &[EN_FR, row]).is_none());
    }
    let unsupported = LanguageInventory::from_complete(
        CURRENT,
        &[ReportedDirection {
            source: "de",
            ..EN_FR
        }],
    );
    assert_eq!(
        check.diagnose(CURRENT, unsupported.as_ref(), Some(&success)),
        NotListed
    );
}

#[test]
fn changed_provider_attempt_guild_or_clock_invalidates_previous_results() {
    let check = selected();
    let inventory = LanguageInventory::from_complete(CURRENT, &[EN_FR]);
    let success = [passed(check)];
    for other in [
        CheckContext {
            guild_id: "guild-b",
            ..CURRENT
        },
        CheckContext {
            draft_ref: "draft-after-undo",
            ..CURRENT
        },
        CheckContext {
            provider_ref: "provider-b",
            ..CURRENT
        },
        CheckContext {
            as_of: UNIX_EPOCH - Duration::from_secs(1),
            ..CURRENT
        },
        CheckContext {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..CURRENT
        },
    ] {
        let next = single(
            other,
            SingleRoute {
                guild_id: other.guild_id,
                ..ROUTE
            },
            MessageCreate {
                guild_id: other.guild_id,
                ..MESSAGE
            },
        )
        .unwrap();
        let updated = LanguageInventory::from_complete(
            other,
            &[ReportedDirection {
                context: other,
                ..EN_FR
            }],
        );
        assert_eq!(
            check.diagnose(other, updated.as_ref(), Some(&success)),
            Refresh
        );
        assert_eq!(
            next.diagnose(other, inventory.as_ref(), Some(&success)),
            Refresh
        );
        assert_eq!(
            next.diagnose(other, updated.as_ref(), Some(&success)),
            Listed(TestState::Refresh)
        );
        assert_eq!(
            next.diagnose(other, updated.as_ref(), Some(&[passed(next)])),
            Listed(TestState::Passed)
        );
    }
    assert!(single(
        CheckContext {
            guild_id: "guild-b",
            ..CURRENT
        },
        ROUTE,
        MESSAGE
    )
    .is_none());
    for invalid in [
        CheckContext {
            draft_ref: "",
            ..CURRENT
        },
        CheckContext {
            provider_ref: "*",
            ..CURRENT
        },
        CheckContext {
            provider_ref: "provider:key",
            ..CURRENT
        },
    ] {
        assert!(single(invalid, ROUTE, MESSAGE).is_none());
        assert!(LanguageInventory::from_complete(
            invalid,
            &[ReportedDirection {
                context: invalid,
                ..EN_FR
            }]
        )
        .is_none());
    }
}

#[test]
fn exact_route_display_message_languages_and_one_result_are_required() {
    let check = selected();
    let inventory = LanguageInventory::from_complete(CURRENT, &[EN_FR]);
    let report =
        |rows: &[TestObservation<'_>]| check.diagnose(CURRENT, inventory.as_ref(), Some(rows));
    let pass = passed(check);
    let fail = TestObservation {
        check,
        passed: false,
    };
    assert_eq!(report(&[pass]), Listed(TestState::Passed));
    assert_eq!(report(&[fail]), Listed(TestState::Failed));
    assert_eq!(report(&[pass, fail]), Listed(TestState::Refresh));
    assert_eq!(report(&[pass, pass]), Listed(TestState::Refresh));
    assert_eq!(
        check.diagnose(CURRENT, inventory.as_ref(), None),
        Listed(TestState::Refresh)
    );
    for route in [
        SingleRoute {
            route_id: "other",
            ..ROUTE
        },
        SingleRoute {
            target_channel_id: "other",
            ..ROUTE
        },
        SingleRoute {
            source_language: Some("fr"),
            target_language: "en",
            ..ROUTE
        },
        SingleRoute {
            target_language: "fr-CA",
            ..ROUTE
        },
        SingleRoute {
            display: DisplayMode::WebhookNative {
                alias_id: "example",
            },
            ..ROUTE
        },
    ] {
        assert_eq!(
            report(&[passed(single(CURRENT, route, MESSAGE).unwrap())]),
            Listed(TestState::Refresh)
        );
    }
    let changed = single(
        CURRENT,
        ROUTE,
        MessageCreate {
            message_id: "another",
            ..MESSAGE
        },
    )
    .unwrap();
    assert_eq!(report(&[passed(changed)]), Listed(TestState::Refresh));
    let wrong_alias = SingleRoute {
        display: DisplayMode::WebhookNative { alias_id: "wrong" },
        ..ROUTE
    };
    assert!(single(CURRENT, wrong_alias, MESSAGE).is_none());
    assert!(single(
        CURRENT,
        SingleRoute {
            enabled: false,
            ..ROUTE
        },
        MESSAGE
    )
    .is_none());
    assert_eq!(format!("{check:?}"), "LanguageCheck([redacted])");
}

#[test]
fn swapping_two_authorized_aliases_cannot_carry_over_a_success() {
    let select = |alias_id| {
        single(
            CURRENT,
            SingleRoute {
                display: DisplayMode::WebhookNative { alias_id },
                ..ROUTE
            },
            MESSAGE,
        )
        .unwrap()
    };
    let previous = select("example");
    let current = select("second-example");
    let inventory = LanguageInventory::from_complete(CURRENT, &[EN_FR]);
    assert_eq!(
        current.diagnose(CURRENT, inventory.as_ref(), Some(&[passed(previous)])),
        Listed(TestState::Refresh)
    );
    assert_eq!(
        current.diagnose(CURRENT, inventory.as_ref(), Some(&[passed(current)])),
        Listed(TestState::Passed)
    );
}
