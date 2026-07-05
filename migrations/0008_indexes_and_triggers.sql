CREATE INDEX ix_guild_modules_module_id ON guild_modules (module_id);
CREATE INDEX ix_module_settings_guild_updated ON module_settings (guild_id, updated_at);
CREATE INDEX ix_entitlement_assignments_guild_id ON entitlement_assignments (guild_id, entitlement_id);
CREATE INDEX ix_entitlement_assignments_guild_subject ON entitlement_assignments (guild_id, subject_id);
CREATE INDEX ix_webhook_aliases_guild ON webhook_aliases (guild_id, enabled);
CREATE INDEX ix_jobs_guild_status ON jobs (guild_id, status);
CREATE INDEX ix_jobs_execute_after ON jobs (execute_after);
CREATE INDEX ix_job_runs_job_id ON job_runs (job_id, status);
CREATE INDEX ix_outbox_events_guild_created ON outbox_events (guild_id, created_at);
CREATE INDEX ix_outbox_events_guild_processed ON outbox_events (guild_id, processed, created_at);
CREATE INDEX ix_discord_delivery_attempts_guild_status ON discord_delivery_attempts (guild_id, delivery_status);
CREATE INDEX ix_discord_delivery_attempts_outbox ON discord_delivery_attempts (outbox_event_id);
CREATE INDEX ix_interaction_dedupes_guild_expires ON interaction_dedupes (guild_id, expires_at);
CREATE INDEX ix_interaction_dedupes_updated_at ON interaction_dedupes (updated_at);

CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
  NEW.updated_at = now();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_users_updated_at
BEFORE UPDATE ON users
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_guilds_updated_at
BEFORE UPDATE ON guilds
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_discord_accounts_updated_at
BEFORE UPDATE ON discord_accounts
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_guild_sync_state_updated_at
BEFORE UPDATE ON guild_sync_state
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_module_settings_updated_at
BEFORE UPDATE ON module_settings
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_runtime_config_versions_updated_at
BEFORE UPDATE ON runtime_config_versions
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_entitlements_updated_at
BEFORE UPDATE ON entitlements
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_entitlement_assignments_updated_at
BEFORE UPDATE ON entitlement_assignments
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_webhook_aliases_updated_at
BEFORE UPDATE ON webhook_aliases
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_jobs_updated_at
BEFORE UPDATE ON jobs
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_job_runs_updated_at
BEFORE UPDATE ON job_runs
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_outbox_events_updated_at
BEFORE UPDATE ON outbox_events
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_discord_delivery_attempts_updated_at
BEFORE UPDATE ON discord_delivery_attempts
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_interaction_dedupes_updated_at
BEFORE UPDATE ON interaction_dedupes
FOR EACH ROW EXECUTE FUNCTION set_updated_at();
