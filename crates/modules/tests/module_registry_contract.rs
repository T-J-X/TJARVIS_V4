use std::collections::HashSet;

#[test]
fn module_catalog_has_expected_shape() {
    let modules = tjarvis_modules::all_modules();
    assert_eq!(modules.len(), 35, "expected exactly 35 modules in registry");

    let mut module_ids = HashSet::new();
    for module in modules {
        assert!(
            module_ids.insert(module.module_id),
            "duplicate module_id: {}",
            module.module_id
        );
    }

    let music =
        tjarvis_modules::module_definition("music").expect("music should be present in registry");
    assert_eq!(music.launch_status, tjarvis_modules::LaunchStatus::Roadmap);

    let launch_active_count = modules
        .iter()
        .filter(|module| module.launch_status == tjarvis_modules::LaunchStatus::Launch)
        .count();

    let expected_launch_active_count = modules
        .iter()
        .filter(|module| module.module_id != "music")
        .filter(|module| module.launch_status == tjarvis_modules::LaunchStatus::Launch)
        .count();

    assert_eq!(
        launch_active_count, expected_launch_active_count,
        "launch-active count must exclude roadmap-only modules; expected music only on roadmap"
    );

    let economy = tjarvis_modules::module_definition("advanced-economy-and-mini-games")
        .expect("advanced economy module should be present");
    let banned_terms = [
        "casino",
        "gambling",
        "wager",
        "jackpot",
        "cash",
        "real money",
        "bet",
        "stake",
    ];
    let economy_bundle = format!(
        "{} {}",
        economy.name.to_lowercase(),
        economy.summary.to_lowercase()
    );
    for term in banned_terms {
        assert!(
            !economy_bundle.contains(term),
            "economy module summary/name must avoid gambling framing: found term '{term}'"
        );
    }

    let lookup =
        tjarvis_modules::module_definition("events").expect("events module should be present");
    assert_eq!(lookup.module_id, "events");
}
