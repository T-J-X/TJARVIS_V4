use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use tjarvis_modules::{all_modules, LaunchStatus, ModuleCategory, ModuleDefinition, PricingClass};

use crate::app::AppState;
use crate::contracts::{ApiResult, ModuleCatalogItem, ModuleCatalogResponse};

mod guilds;
mod me;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(me::get_me))
        .route("/me/guilds", get(me::get_me_guilds))
        .route("/guilds/:guild_id", get(guilds::get_guild))
        .route("/guilds/:guild_id/setup", get(guilds::get_setup))
        .route("/guilds/:guild_id/sync", post(guilds::sync_guild))
        .route("/guilds/:guild_id/sync-state", get(guilds::get_sync_state))
        .route(
            "/guilds/:guild_id/access-summary",
            get(guilds::get_access_summary),
        )
        .route("/guilds/:guild_id/modules", get(guilds::list_modules))
        .route(
            "/guilds/:guild_id/modules/:module_id",
            put(guilds::upsert_module),
        )
        .route(
            "/guilds/:guild_id/modules/:module_id/publish",
            post(guilds::publish_module),
        )
        .route(
            "/guilds/:guild_id/modules/:module_id/test",
            post(guilds::test_module),
        )
        .route(
            "/guilds/:guild_id/access-rules",
            get(guilds::list_access_rules),
        )
        .route(
            "/guilds/:guild_id/access-rules",
            post(guilds::create_access_rule),
        )
        .route(
            "/guilds/:guild_id/access-rules/:rule_id",
            patch(guilds::update_access_rule),
        )
        .route(
            "/guilds/:guild_id/access-rules/:rule_id",
            delete(guilds::delete_access_rule),
        )
        .route("/guilds/:guild_id/audit-logs", get(guilds::audit_logs))
        .route("/guilds/:guild_id/health", get(guilds::health))
        .route("/modules/catalog", get(get_modules_catalog))
}

// This is a static manifest projection. It must not resolve guild state or grants.
pub async fn get_modules_catalog() -> ApiResult<ModuleCatalogResponse> {
    Ok(Json(ModuleCatalogResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_owned(),
        modules: all_modules().iter().map(catalog_item).collect(),
    }))
}

fn catalog_item(module: &ModuleDefinition) -> ModuleCatalogItem {
    fn labels(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    let category = match module.category {
        ModuleCategory::Core => "core",
        ModuleCategory::Moderation => "moderation",
        ModuleCategory::Community => "community",
        ModuleCategory::Automation => "automation",
        ModuleCategory::Events => "events",
        ModuleCategory::Voice => "voice",
        ModuleCategory::Analytics => "analytics",
        ModuleCategory::Economy => "economy",
        ModuleCategory::Engagement => "engagement",
        ModuleCategory::Social => "social",
        ModuleCategory::Roadmap => "roadmap",
    };
    let launch_status = match module.launch_status {
        LaunchStatus::Launch => "launch",
        LaunchStatus::Roadmap => "roadmap",
    };
    let pricing_class = match module.pricing_class {
        PricingClass::Free => "free",
        PricingClass::Pro => "pro",
        PricingClass::Mixed => "mixed",
        PricingClass::Founder => "founder",
        PricingClass::RoadmapOnly => "roadmap_only",
    };

    ModuleCatalogItem {
        module_id: module.module_id.to_owned(),
        name: module.name.to_owned(),
        summary: module.summary.to_owned(),
        category: category.to_owned(),
        launch_status: launch_status.to_owned(),
        pricing_class: pricing_class.to_owned(),
        required_permissions: labels(module.required_permissions),
        required_intents: labels(module.required_intents),
        optional_intents: labels(module.optional_intents),
        webhooks_requested: module.webhooks_requested,
        aliases_supported: module.aliases_supported,
        docs_slug: module.docs_slug.to_owned(),
        events_consumed: labels(module.events_consumed),
        commands_registered: labels(module.commands_registered),
        settings_schema_version: module.settings_schema_version,
        retention_policy: module.retention_policy.to_owned(),
    }
}
