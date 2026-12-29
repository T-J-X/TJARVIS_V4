//! Synthetic language discovery and observations through the actual route planners.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    language_check::{
        CheckContext, DirectionStatus::*, LanguageCheck, LanguageInventory, ReportedDirection,
        SourceObservation, TestObservation, TestState,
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

const BACK: SingleRoute<'static> = SingleRoute {
    route_id: "back",
    source_channel_id: "two",
    target_channel_id: "one",
    source_language: Some("fr"),
    target_language: "en",
    ..ROUTE
};
const RETURN_MESSAGE: MessageCreate<'static> = MessageCreate {
    channel_id: "two",
    message_id: "other-original",
    ..MESSAGE
};

const AUTOMATIC: SingleRoute<'static> = SingleRoute {
    source_language: None,
    ..ROUTE
};

fn detected(check: LanguageCheck<'static>, source: &'static str) -> LanguageCheck<'static> {
    let report = SourceObservation { check, source };
    check
        .with_detected_source(CURRENT, Some(&[report]))
        .unwrap()
}

#[test]
fn a_test_is_specific_to_the_detected_source_and_the_unmodified_original() {
    let inventory = LanguageInventory::from_complete(
        CURRENT,
        &[
            EN_FR,
            ReportedDirection {
                source: "de",
                ..EN_FR
            },
        ],
    )
    .unwrap();
    let check = single(CURRENT, AUTOMATIC, MESSAGE).unwrap();
    let english = detected(check, "en");
    let german = detected(check, "de");
    let auto = single(
        CURRENT,
        SingleRoute {
            source_language: Some("Auto"),
            ..ROUTE
        },
        MESSAGE,
    )
    .unwrap();
    let other = detected(auto, "en");
    let results = [passed(english)];
    let observe =
        |item: LanguageCheck<'_>| item.diagnose(CURRENT, Some(&inventory), Some(&results));
    assert_eq!(observe(english), Listed(TestState::Passed));
    assert_eq!(observe(check), SourceUnconfirmed);
    assert_eq!(observe(detected(check, "EN")), NotListed);
    for different in [selected(), german, other] {
        assert_eq!(observe(different), Listed(TestState::Refresh));
        assert_eq!(
            english.diagnose(CURRENT, Some(&inventory), Some(&[passed(different)])),
            Listed(TestState::Refresh)
        );
    }
    assert_eq!(
        english.diagnose(CURRENT, Some(&inventory), Some(&[])),
        Listed(TestState::NotTested)
    );
    assert_eq!(
        english.diagnose(
            CURRENT,
            Some(&inventory),
            Some(&[TestObservation {
                check: english,
                passed: false
            }])
        ),
        Listed(TestState::Failed)
    );
    assert_eq!(english.diagnose(CURRENT, None, Some(&results)), Refresh);
    let reverse = LanguageInventory::from_complete(
        CURRENT,
        &[ReportedDirection {
            source: "fr",
            target: "en",
            ..EN_FR
        }],
    );
    assert_eq!(
        english.diagnose(CURRENT, reverse.as_ref(), Some(&results)),
        NotListed
    );
    let edited = CheckContext {
        draft_ref: "revision",
        ..CURRENT
    };
    let after_edit = LanguageInventory::from_complete(
        edited,
        &[ReportedDirection {
            context: edited,
            ..EN_FR
        }],
    );
    assert_eq!(
        english.diagnose(CURRENT, after_edit.as_ref(), Some(&results)),
        Refresh
    );
    assert_eq!(
        english.diagnose(edited, Some(&inventory), Some(&results)),
        Refresh
    );
    assert_eq!(format!("{english:?}"), "LanguageCheck([redacted])");
    let back = single(CURRENT, BACK, RETURN_MESSAGE).unwrap();
    assert!(english
        .compare_return(back, CURRENT, Some(&inventory), None, None)
        .is_none());
    assert!(back
        .compare_return(english, CURRENT, Some(&inventory), None, None)
        .is_none());
}

#[test]
fn source_reports_must_be_unique_and_cannot_override_a_confirmed_language() {
    let check = single(CURRENT, AUTOMATIC, MESSAGE).unwrap();
    let report = SourceObservation {
        check,
        source: "en",
    };
    assert!(check.with_detected_source(CURRENT, None).is_none());
    assert!(check.with_detected_source(CURRENT, Some(&[])).is_none());
    for source in ["", "*", "auto", "AuTo", " en", "en ", "en\n", "en\0"] {
        assert!(check
            .with_detected_source(CURRENT, Some(&[SourceObservation { check, source }]))
            .is_none());
    }
    for source in ["en", "de"] {
        assert!(check
            .with_detected_source(
                CURRENT,
                Some(&[report, SourceObservation { check, source }])
            )
            .is_none());
    }
    let invalid_target = single(
        CURRENT,
        SingleRoute {
            target_language: "auto",
            ..AUTOMATIC
        },
        MESSAGE,
    )
    .unwrap();
    let detected = check
        .with_detected_source(CURRENT, Some(&[report]))
        .unwrap();
    for fixed in [selected(), detected, invalid_target] {
        let same = SourceObservation {
            check: fixed,
            source: "de",
        };
        assert!(fixed.with_detected_source(CURRENT, Some(&[same])).is_none());
    }
}

#[test]
fn changed_original_endpoint_alias_or_observation_context_invalidates_detection() {
    let native = |alias_id| SingleRoute {
        display: DisplayMode::WebhookNative { alias_id },
        ..AUTOMATIC
    };
    let original = native("example");
    let check = single(CURRENT, original, MESSAGE).unwrap();
    let report = SourceObservation {
        check,
        source: "en",
    };
    assert!(check
        .with_detected_source(CURRENT, Some(&[report]))
        .is_some());
    for (route, message) in [
        (native("second-example"), MESSAGE),
        (
            SingleRoute {
                route_id: "other",
                ..original
            },
            MESSAGE,
        ),
        (
            SingleRoute {
                source_language: Some("auto"),
                ..original
            },
            MESSAGE,
        ),
        (
            SingleRoute {
                target_language: "de",
                ..original
            },
            MESSAGE,
        ),
        (
            SingleRoute {
                source_channel_id: "three",
                ..original
            },
            MessageCreate {
                channel_id: "three",
                ..MESSAGE
            },
        ),
        (
            original,
            MessageCreate {
                message_id: "different",
                ..MESSAGE
            },
        ),
        (AUTOMATIC, MESSAGE),
    ] {
        let refreshed = single(CURRENT, route, message).unwrap();
        assert!(refreshed
            .with_detected_source(CURRENT, Some(&[report]))
            .is_none());
    }
    let other = single(
        CURRENT,
        SingleRoute {
            target_channel_id: "third",
            ..AUTOMATIC
        },
        MESSAGE,
    )
    .unwrap();
    let embedded = single(CURRENT, AUTOMATIC, MESSAGE).unwrap();
    assert!(other
        .with_detected_source(
            CURRENT,
            Some(&[SourceObservation {
                check: embedded,
                source: "en"
            }])
        )
        .is_none());
    for current in [
        CheckContext {
            guild_id: "guild-b",
            ..CURRENT
        },
        CheckContext {
            provider_ref: "other",
            ..CURRENT
        },
        CheckContext {
            draft_ref: "edit",
            ..CURRENT
        },
        CheckContext {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..CURRENT
        },
    ] {
        assert!(check
            .with_detected_source(current, Some(&[report]))
            .is_none());
        let guild_id = current.guild_id;
        let changed = single(
            current,
            SingleRoute {
                guild_id,
                ..original
            },
            MessageCreate {
                guild_id,
                ..MESSAGE
            },
        )
        .unwrap();
        assert!(changed
            .with_detected_source(current, Some(&[report]))
            .is_none());
    }
}

#[test]
fn return_language_and_test_results_are_independent() {
    let there = selected();
    let back = single(CURRENT, BACK, RETURN_MESSAGE).unwrap();
    let partial = LanguageInventory::from_complete(CURRENT, &[EN_FR]).unwrap();
    let both = LanguageInventory::from_complete(
        CURRENT,
        &[
            EN_FR,
            ReportedDirection {
                context: CURRENT,
                source: "fr",
                target: "en",
            },
        ],
    )
    .unwrap();
    let success = [passed(there)];
    let failure = [TestObservation {
        check: back,
        passed: false,
    }];
    assert_eq!(
        there.compare_return(
            back,
            CURRENT,
            Some(&partial),
            Some(&success),
            Some(&success)
        ),
        Some([Listed(TestState::Passed), NotListed])
    );
    assert_eq!(
        there.compare_return(back, CURRENT, Some(&both), Some(&success), Some(&failure)),
        Some([Listed(TestState::Passed), Listed(TestState::Failed)])
    );
    assert_eq!(
        back.compare_return(there, CURRENT, Some(&both), Some(&success), Some(&[])),
        Some([Listed(TestState::Refresh), Listed(TestState::NotTested)])
    );
    assert_eq!(
        there.compare_return(back, CURRENT, None, Some(&success), Some(&failure)),
        Some([Refresh, Refresh])
    );
}

#[test]
fn only_independent_originals_with_exact_inverse_endpoints_can_be_compared() {
    let there = selected();
    let back = single(CURRENT, BACK, RETURN_MESSAGE).unwrap();
    let pair = |other| there.compare_return(other, CURRENT, None, None, None);
    assert!(pair(back).is_some());
    for route in [
        SingleRoute {
            source_channel_id: "third",
            ..BACK
        },
        SingleRoute {
            target_channel_id: "third",
            ..BACK
        },
        SingleRoute {
            target_language: "EN",
            ..BACK
        },
        SingleRoute {
            source_language: Some("de"),
            ..BACK
        },
        SingleRoute {
            source_language: None,
            ..BACK
        },
        SingleRoute {
            route_id: ROUTE.route_id,
            ..BACK
        },
    ] {
        let from = MessageCreate {
            channel_id: route.source_channel_id,
            ..RETURN_MESSAGE
        };
        assert!(pair(single(CURRENT, route, from).unwrap()).is_none());
    }
    assert!(pair(
        single(
            CURRENT,
            BACK,
            MessageCreate {
                message_id: MESSAGE.message_id,
                ..RETURN_MESSAGE
            }
        )
        .unwrap()
    )
    .is_none());
    for context in [
        CheckContext {
            draft_ref: "another",
            ..CURRENT
        },
        CheckContext {
            provider_ref: "another",
            ..CURRENT
        },
        CheckContext {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..CURRENT
        },
        CheckContext {
            guild_id: "guild-b",
            ..CURRENT
        },
    ] {
        let foreign = single(
            context,
            SingleRoute {
                guild_id: context.guild_id,
                ..BACK
            },
            MessageCreate {
                guild_id: context.guild_id,
                ..RETURN_MESSAGE
            },
        )
        .unwrap();
        assert!(pair(foreign).is_none());
        assert!(there
            .compare_return(foreign, context, None, None, None)
            .is_none());
    }
    let auto = single(
        CURRENT,
        SingleRoute {
            source_language: Some("auto"),
            ..ROUTE
        },
        MESSAGE,
    )
    .unwrap();
    let inverse = single(
        CURRENT,
        SingleRoute {
            target_language: "auto",
            ..BACK
        },
        RETURN_MESSAGE,
    )
    .unwrap();
    assert!(auto
        .compare_return(inverse, CURRENT, None, None, None)
        .is_none());
}
