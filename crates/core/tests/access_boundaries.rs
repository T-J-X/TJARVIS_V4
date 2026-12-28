use tjarvis_core::{
    CompiledRuntimeConfig, EntitlementInput, FounderAccessLevel, GuildFounderAccess,
    GuildModuleInput, ModuleDeploymentState, ModuleSettingInput, RawCompilerInput,
    RuntimeConfigCompiler,
};

fn input(id: &str, rows: &[(&str, &str)]) -> RawCompilerInput {
    RawCompilerInput {
        guild_id: "fixture-guild".into(),
        version: 1,
        guild_modules: vec![GuildModuleInput {
            guild_id: "fixture-guild".into(),
            module_id: id.into(),
            state: ModuleDeploymentState::Live,
        }],
        module_settings: ["route:FIXTURE", "feature"]
            .map(|key| ModuleSettingInput {
                module_id: id.into(),
                feature_key: key.into(),
                feature_value: "true".into(),
            })
            .into(),
        entitlements: rows
            .iter()
            .map(|&(kind, state)| EntitlementInput {
                module_id: id.into(),
                entitlement_type: kind.into(),
                state: state.into(),
            })
            .collect(),
    }
}

fn assert_inactive(output: &CompiledRuntimeConfig, id: &str, locked: bool) {
    assert!(output.enabled_modules.is_empty(), "{id}");
    assert!(output.feature_flags.is_empty(), "{id}");
    assert!(output.event_routes.is_empty(), "{id}");
    assert_eq!(output.compiled_modules.len(), 1);
    let entry = &output.compiled_modules[0];
    assert_eq!(entry.module_id, id);
    assert!(!entry.enabled);
    assert_eq!(entry.locked_by_entitlement, locked);
    assert!(entry.feature_flags.is_empty());
    assert!(entry.event_routes.is_empty());
    if locked {
        assert_eq!(output.entitlement_locked_modules, [id]);
    } else {
        assert!(output.entitlement_locked_modules.is_empty());
    }
}

#[test]
fn missing_entitlements_cannot_be_inferred_from_registry_pricing() {
    for id in ["utilities", "events", "trust-and-watchlist-system"] {
        let output = RuntimeConfigCompiler.compile(input(id, &[])).unwrap();
        assert_inactive(&output, id, true);
        assert!(output.disabled_modules.is_empty());
    }
}

#[test]
fn one_well_formed_explicit_row_is_required() {
    for malformed in [
        "",
        " ",
        "\t",
        " premium",
        "premium\u{a0}",
        "pre\nmium",
        "pre\0mium",
    ] {
        let output = RuntimeConfigCompiler
            .compile(input("events", &[(malformed, "active")]))
            .unwrap();
        assert_inactive(&output, "events", true);
    }
    for state in ["AcTiVe", "TRIAL"] {
        let output = RuntimeConfigCompiler
            .compile(input("events", &[("fixture.scope", state)]))
            .unwrap();
        assert_eq!(output.enabled_modules, ["events"]);
        assert_eq!(output.event_routes["FIXTURE"], ["events"]);
        assert!(output.feature_flags["events.feature"]);
    }
}

#[test]
fn repeated_entitlements_cannot_overwrite_an_earlier_denial() {
    for other in [
        ("fixture", "active"),
        ("fixture", "revoked"),
        ("extra", "trial"),
        ("extra", "expired"),
        ("", "active"),
        ("fixture", "unrecognized"),
    ] {
        let grant = ("fixture", "active");
        for rows in [
            vec![grant, other],
            vec![other, grant],
            vec![other, grant, grant],
            vec![grant, other, grant],
            vec![grant, grant, other],
        ] {
            let output = RuntimeConfigCompiler
                .compile(input("events", &rows))
                .unwrap();
            assert_inactive(&output, "events", true);
        }
    }
}

#[test]
fn a_grant_cannot_activate_a_roadmap_or_unregistered_module() {
    for id in [
        "music",
        "missing-module",
        "Events",
        " events",
        "",
        "events.extra",
    ] {
        let output = RuntimeConfigCompiler
            .compile(input(id, &[("fixture", "active")]))
            .unwrap();
        assert_inactive(&output, id, false);
        assert_eq!(output.disabled_modules, [id]);
    }
}

#[test]
fn only_known_founder_states_are_active_and_only_lifetime_has_a_label() {
    use FounderAccessLevel::{Lifetime, None as NoAccess, Trial, Unknown};
    for (level, active, lifetime) in [
        (Lifetime, true, true),
        (Trial, true, false),
        (NoAccess, false, false),
        (Unknown("Lifetime".into()), false, false),
        (Unknown(String::new()), false, false),
    ] {
        assert_eq!(level.is_active(), active);
        let access = GuildFounderAccess {
            guild_id: "fixture-guild".into(),
            level,
        };
        assert_eq!(access.is_lifetime_founder(), lifetime);
        assert_eq!(
            access.display_label(),
            lifetime.then_some("◆ Founder · Lifetime")
        );
    }
}

#[test]
fn conflicting_settings_cannot_be_resolved_by_order_or_assumed_polarity() {
    for key in ["route:FIXTURE", "feature", "delivery.kill_switch"] {
        for blocked in ["false", "invalid"] {
            let mut sample = input("events", &[("fixture", "active")]);
            for value in ["true", blocked, "true"] {
                sample.module_settings.push(ModuleSettingInput {
                    module_id: "events".into(),
                    feature_key: key.into(),
                    feature_value: value.into(),
                });
            }
            for _ in 0..2 {
                let output = RuntimeConfigCompiler.compile(sample.clone()).unwrap();
                assert_inactive(&output, "events", false);
                assert_eq!(output.disabled_modules, ["events"]);
                sample.module_settings.reverse();
            }
        }
    }
}

#[test]
fn an_unscoped_lifetime_record_cannot_display_founder_status() {
    for id in ["", " ", "*", " guild", "guild\n", "guil\0d"] {
        let record = GuildFounderAccess {
            guild_id: id.into(),
            level: FounderAccessLevel::Lifetime,
        };
        assert!(!record.is_lifetime_founder());
        assert_eq!(record.display_label(), None);
    }
}

#[test]
fn malformed_route_keys_cannot_hide_among_valid_subscriptions() {
    let mut sample = input("events", &[("fixture", "active")]);
    for key in [
        "route:",
        "route: ",
        "route: TEST",
        "route:TEST ",
        "route:T\0EST",
        "route:TE\nST",
        "route:\u{a0}TEST",
    ] {
        sample.module_settings.push(ModuleSettingInput {
            module_id: "events".into(),
            feature_key: key.into(),
            feature_value: "true".into(),
        });
    }
    let config = RuntimeConfigCompiler.compile(sample).unwrap();
    assert_eq!(config.enabled_modules, ["events"]);
    assert_eq!(config.event_routes.len(), 1);
    assert_eq!(config.event_routes["FIXTURE"], ["events"]);
    let module = &config.compiled_modules[0];
    assert_eq!(module.event_routes, ["FIXTURE"]);
    assert_eq!(module.feature_flags, config.feature_flags);
    assert_eq!(config.feature_flags.len(), 2);
    assert!(config.feature_flags["events.route:FIXTURE"]);
    assert!(config.feature_flags["events.feature"]);
}

#[test]
fn matching_but_malformed_guild_keys_do_not_establish_scope() {
    for guild in ["*", " guild", "guild ", "fixture\0guild", "guild\n"] {
        let mut sample = input("events", &[("fixture", "active")]);
        sample.guild_id = guild.into();
        sample.guild_modules[0].guild_id = guild.into();
        assert_eq!(
            RuntimeConfigCompiler.compile(sample),
            Err(tjarvis_core::RuntimeConfigError::MissingGuildId)
        );
    }
}

#[test]
fn wildcard_guild_validation_preserves_opaque_ids_and_literal_flag_keys() {
    let guild = "tenant*west";
    assert!(!tjarvis_core::is_valid_runtime_guild_id("*"));
    assert!(tjarvis_core::is_valid_runtime_guild_id(guild));
    let mut sample = input("events", &[("fixture", "active")]);
    sample.guild_id = guild.into();
    sample.guild_modules[0].guild_id = guild.into();
    sample.module_settings.push(ModuleSettingInput {
        module_id: "events".into(),
        feature_key: "*".into(),
        feature_value: "true".into(),
    });
    let config = RuntimeConfigCompiler.compile(sample).unwrap();
    assert_eq!(config.guild_id, guild);
    assert!(config.feature_flags["events.*"]);
    assert_eq!(config.event_routes["FIXTURE"], ["events"]);
}

#[test]
fn invalid_flag_values_never_default_a_safety_switch_to_false() {
    for key in ["delivery.kill_switch", "opaque.flag"] {
        for raw in ["", "invalid", "0", "true ", "TRUE"] {
            let mut sample = input("events", &[("fixture", "active")]);
            for _ in 0..2 {
                sample.module_settings.push(ModuleSettingInput {
                    module_id: "events".into(),
                    feature_key: key.into(),
                    feature_value: raw.into(),
                });
                let config = RuntimeConfigCompiler.compile(sample.clone()).unwrap();
                assert_inactive(&config, "events", false);
                assert_eq!(config.disabled_modules, ["events"]);
            }
        }
    }
}

#[test]
fn malformed_flag_keys_cannot_be_silently_ignored() {
    for key in ["", " ", " route:TEST", "bad\0flag", "delivery.kill_switch "] {
        let mut sample = input("events", &[("fixture", "active")]);
        sample.module_settings.push(ModuleSettingInput {
            module_id: "events".into(),
            feature_key: key.into(),
            feature_value: "true".into(),
        });
        let config = RuntimeConfigCompiler.compile(sample).unwrap();
        assert_inactive(&config, "events", false);
        assert_eq!(config.disabled_modules, ["events"]);
    }
}
