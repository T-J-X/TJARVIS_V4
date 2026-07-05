use axum::extract::State;
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};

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

pub async fn get_modules_catalog(
    State(_state): State<AppState>,
) -> ApiResult<ModuleCatalogResponse> {
    Ok(Json(ModuleCatalogResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        modules: vec![
            ModuleCatalogItem {
                module_id: "events".to_string(),
                name: "Events".to_string(),
                summary: "Placeholder events module catalogue entry.".to_string(),
                category: "core".to_string(),
                launch_status: "scaffold".to_string(),
                pricing_class: "free".to_string(),
                required_permissions: vec!["module:events".to_string()],
                required_intents: vec!["GUILD_MESSAGES".to_string()],
                optional_intents: vec![],
                webhooks_requested: false,
                aliases_supported: false,
                docs_slug: "events".to_string(),
                events_consumed: vec!["message_create".to_string()],
                commands_registered: vec!["/events status".to_string()],
                settings_schema_version: 1,
                retention_policy: "stateless".to_string(),
            },
            ModuleCatalogItem {
                module_id: "translations-and-language-mesh".to_string(),
                name: "Translations".to_string(),
                summary: "Placeholder translation catalogue entry.".to_string(),
                category: "utility".to_string(),
                launch_status: "scaffold".to_string(),
                pricing_class: "free".to_string(),
                required_permissions: vec!["module:translations-and-language-mesh".to_string()],
                required_intents: vec!["MESSAGE_CONTENT".to_string()],
                optional_intents: vec!["GUILD_MEMBERS".to_string()],
                webhooks_requested: false,
                aliases_supported: true,
                docs_slug: "translations".to_string(),
                events_consumed: vec!["guild_update".to_string()],
                commands_registered: vec!["/translate".to_string()],
                settings_schema_version: 1,
                retention_policy: "config-only".to_string(),
            },
        ],
    }))
}
