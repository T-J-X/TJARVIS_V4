use tjarvis_core::{
    CompiledRuntimeConfig, EntitlementInput, GuildModuleInput, ModuleDeploymentState,
    ModuleSettingInput, RawCompilerInput, RuntimeConfigCompiler, RuntimeConfigError,
};

fn active(module_id: &str) -> EntitlementInput {
    EntitlementInput {
        module_id: module_id.into(),
        entitlement_type: "fixture".into(),
        state: "active".into(),
    }
}

#[test]
fn compile_orders_modules_deterministically() {
    let compiler = RuntimeConfigCompiler;
    let input = RawCompilerInput {
        guild_id: "guild-1".to_string(),
        version: 5,
        guild_modules: vec![
            GuildModuleInput {
                guild_id: "guild-1".to_string(),
                module_id: "tickets-and-transcripts".to_string(),
                state: ModuleDeploymentState::Live,
            },
            GuildModuleInput {
                guild_id: "guild-1".to_string(),
                module_id: "events".to_string(),
                state: ModuleDeploymentState::Draft,
            },
            GuildModuleInput {
                guild_id: "guild-1".to_string(),
                module_id: "thread-management".to_string(),
                state: ModuleDeploymentState::Live,
            },
        ],
        module_settings: vec![
            ModuleSettingInput {
                module_id: "tickets-and-transcripts".to_string(),
                feature_key: "route:INTERACTION_CREATE".to_string(),
                feature_value: "true".to_string(),
            },
            ModuleSettingInput {
                module_id: "thread-management".to_string(),
                feature_key: "route:MESSAGE_CREATE".to_string(),
                feature_value: "true".to_string(),
            },
        ],
        entitlements: vec![
            active("thread-management"),
            active("events"),
            active("tickets-and-transcripts"),
        ],
    };

    let compiled = compiler.compile(input).expect("compile to succeed");
    assert_eq!(
        compiled.enabled_modules,
        vec![
            "thread-management".to_string(),
            "tickets-and-transcripts".to_string()
        ]
    );
    assert_eq!(compiled.disabled_modules, vec!["events".to_string()]);
}

#[test]
fn compile_marks_entitlement_locked_modules() {
    let compiler = RuntimeConfigCompiler;
    let input = RawCompilerInput {
        guild_id: "guild-1".to_string(),
        version: 6,
        guild_modules: vec![GuildModuleInput {
            guild_id: "guild-1".to_string(),
            module_id: "events".to_string(),
            state: ModuleDeploymentState::Live,
        }],
        module_settings: vec![],
        entitlements: vec![tjarvis_core::EntitlementInput {
            module_id: "events".to_string(),
            entitlement_type: "premium".to_string(),
            state: "expired".to_string(),
        }],
    };

    let compiled = compiler.compile(input).expect("compile to succeed");
    assert_eq!(compiled.enabled_modules, Vec::<String>::new());
    assert_eq!(
        compiled.entitlement_locked_modules,
        vec!["events".to_string()]
    );
    assert!(!compiled.compiled_modules[0].enabled);
    assert!(compiled.compiled_modules[0].locked_by_entitlement);
}

#[test]
fn compile_rejects_missing_guild() {
    let compiler = RuntimeConfigCompiler;
    let input = RawCompilerInput {
        guild_id: "".to_string(),
        version: 1,
        guild_modules: vec![],
        module_settings: vec![],
        entitlements: vec![],
    };

    assert_eq!(
        compiler.compile(input),
        Err(RuntimeConfigError::MissingGuildId)
    );
}

#[test]
fn compile_produces_sorted_event_routes() {
    let compiler = RuntimeConfigCompiler;
    let input = RawCompilerInput {
        guild_id: "guild-1".to_string(),
        version: 2,
        guild_modules: vec![
            GuildModuleInput {
                guild_id: "guild-1".to_string(),
                module_id: "server-management-and-automation".to_string(),
                state: ModuleDeploymentState::Live,
            },
            GuildModuleInput {
                guild_id: "guild-1".to_string(),
                module_id: "counting-trivia-and-mini-games".to_string(),
                state: ModuleDeploymentState::Live,
            },
        ],
        module_settings: vec![
            ModuleSettingInput {
                module_id: "server-management-and-automation".to_string(),
                feature_key: "route:Z_EVENT".to_string(),
                feature_value: "true".to_string(),
            },
            ModuleSettingInput {
                module_id: "server-management-and-automation".to_string(),
                feature_key: "route:A_EVENT".to_string(),
                feature_value: "true".to_string(),
            },
            ModuleSettingInput {
                module_id: "counting-trivia-and-mini-games".to_string(),
                feature_key: "route:B_EVENT".to_string(),
                feature_value: "true".to_string(),
            },
        ],
        entitlements: vec![
            active("counting-trivia-and-mini-games"),
            active("server-management-and-automation"),
        ],
    };

    let compiled = compiler.compile(input).expect("compile to succeed");
    let event_routes: CompiledRuntimeConfig = compiled;
    assert_eq!(
        event_routes
            .event_routes
            .get("A_EVENT")
            .cloned()
            .unwrap_or_default(),
        vec!["server-management-and-automation"]
    );
    assert_eq!(
        event_routes
            .event_routes
            .get("B_EVENT")
            .cloned()
            .unwrap_or_default(),
        vec!["counting-trivia-and-mini-games"]
    );
    assert_eq!(
        event_routes
            .event_routes
            .get("Z_EVENT")
            .cloned()
            .unwrap_or_default(),
        vec!["server-management-and-automation"]
    );
}

#[test]
fn database_states_are_ascii_case_insensitive_and_unknown_values_stay_inactive() {
    use tjarvis_core::EntitlementState;

    for (value, expected) in [
        ("AcTiVe", EntitlementState::Active),
        ("TRIAL", EntitlementState::Trial),
        ("expired", EntitlementState::Expired),
        ("revoked", EntitlementState::Revoked),
        (" TRIAL", EntitlementState::Unknown(" trial".into())),
        ("", EntitlementState::Unknown(String::new())),
    ] {
        let state = EntitlementState::from(value);
        assert_eq!(state, expected);
        assert_eq!(
            state.allows_module_access(),
            matches!(value, "AcTiVe" | "TRIAL")
        );
    }

    for (value, expected) in [
        ("LiVe", ModuleDeploymentState::Live),
        ("DRAFT", ModuleDeploymentState::Draft),
        ("disabled", ModuleDeploymentState::Disabled),
        ("Live ", ModuleDeploymentState::Unknown("live ".into())),
        ("", ModuleDeploymentState::Unknown(String::new())),
    ] {
        let state = ModuleDeploymentState::from(value);
        assert_eq!(state, expected);
        assert_eq!(state.is_active_for_dispatch(), value == "LiVe");
    }
}

#[test]
fn direct_compilation_cannot_mix_guilds_even_for_inactive_modules() {
    for state in [
        ModuleDeploymentState::Live,
        ModuleDeploymentState::Draft,
        ModuleDeploymentState::Disabled,
    ] {
        let input = RawCompilerInput {
            guild_id: "fixture-a".into(),
            version: 1,
            guild_modules: vec![
                GuildModuleInput {
                    guild_id: "fixture-a".into(),
                    module_id: "events".into(),
                    state: ModuleDeploymentState::Live,
                },
                GuildModuleInput {
                    guild_id: "fixture-b".into(),
                    module_id: "tickets-and-transcripts".into(),
                    state,
                },
            ],
            module_settings: vec![],
            entitlements: vec![],
        };
        assert_eq!(
            RuntimeConfigCompiler.compile(input),
            Err(RuntimeConfigError::GuildMismatch)
        );
    }
}
