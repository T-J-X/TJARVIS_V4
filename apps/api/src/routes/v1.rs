use axum::routing::{delete, get, patch, post, put};
use axum::Router;

use crate::app::AppState;

mod guilds;
mod me;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(me::get_me))
        .route("/me/guilds", get(me::get_me_guilds))
        .route("/guilds/:guild_id", get(guilds::get_guild))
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
}
