#[test]
fn migration_manifest_has_expected_files() {
    let migrations = tjarvis_db::migration_file_names();
    assert_eq!(migrations.len(), 9);
    assert_eq!(
        migrations,
        &[
            "0001_core_identity.sql",
            "0002_guild_sync_and_modules.sql",
            "0003_runtime_config.sql",
            "0004_entitlements.sql",
            "0005_webhooks_and_audit.sql",
            "0006_jobs_and_outbox.sql",
            "0007_delivery_and_interactions.sql",
            "0008_indexes_and_triggers.sql",
            "0009_setup_state.sql",
        ]
    );
}
