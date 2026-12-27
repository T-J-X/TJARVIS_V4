use std::collections::BTreeSet;

use tjarvis_modules::{all_modules, module_definition, LaunchStatus, ModuleCategory, PricingClass};

#[path = "../../../tests/fixtures/catalogue.rs"]
mod catalogue;

#[test]
fn registry_matches_the_documented_launch_roster_and_roadmap() {
    let expected: BTreeSet<_> = catalogue::LAUNCH.into_iter().chain(["music"]).collect();
    let actual: BTreeSet<_> = all_modules().iter().map(|m| m.module_id).collect();
    assert_eq!(expected.len(), 35);
    assert_eq!(all_modules().len(), expected.len());
    assert_eq!(actual, expected);

    for module in all_modules() {
        let id = module.module_id;
        assert_eq!(module_definition(id), Some(module), "{id}");
        assert_eq!(module.docs_slug, id);
        if id == "music" {
            assert_eq!(module.launch_status, LaunchStatus::Roadmap);
            assert_eq!(module.category, ModuleCategory::Roadmap);
            assert_eq!(module.pricing_class, PricingClass::RoadmapOnly);
        } else {
            assert_eq!(module.launch_status, LaunchStatus::Launch, "{id}");
            assert_ne!(module.category, ModuleCategory::Roadmap, "{id}");
            assert_ne!(module.pricing_class, PricingClass::RoadmapOnly, "{id}");
        }
    }
}

#[test]
fn launch_manifests_have_unambiguous_routing_metadata() {
    for id in catalogue::LAUNCH {
        let module = module_definition(id).unwrap();
        assert!(module.settings_schema_version > 0, "{id}");
        assert!(!module.retention_policy.trim().is_empty(), "{id}");
        assert!(!module.health_checks.is_empty(), "{id}");
        assert!(
            !module.events_consumed.is_empty() || !module.commands_registered.is_empty(),
            "{id} lost all event and command routes"
        );
        assert!(
            module
                .required_intents
                .iter()
                .all(|intent| !module.optional_intents.contains(intent)),
            "{id} lists the same intent as required and optional"
        );
        for (name, entries) in [
            ("permissions", module.required_permissions),
            ("required intents", module.required_intents),
            ("optional intents", module.optional_intents),
            ("events", module.events_consumed),
            ("commands", module.commands_registered),
        ] {
            let mut unique = BTreeSet::new();
            for entry in entries {
                assert!(
                    !entry.trim().is_empty() && unique.insert(entry),
                    "{id} {name}: {entry:?}"
                );
            }
        }
    }
}
