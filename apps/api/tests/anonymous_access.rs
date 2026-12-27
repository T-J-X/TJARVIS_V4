//! The unauthenticated API scaffold can describe permissions without granting them.
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::Value;
use tjarvis_api::{api_router, contracts::PLACEHOLDER_REASON};
use tower::ServiceExt;

const GUILDS: [&str; 2] = ["fixture-east", "fixture-west"];

async fn placeholder(app: &Router, guild: &str, resource: &str) -> Value {
    let path = format!("/v1/guilds/{guild}/{resource}");
    let anonymous = Request::get(path.as_str());
    let claimed = Request::get(format!(
        "{path}?user_id=fixture-actor&customer_id=fixture-buyer&owner=true&entitlement=active"
    ))
    .header("x-user-id", "fixture-actor")
    .header("x-customer-id", "fixture-buyer")
    .header("x-guild-id", "fixture-foreign")
    .header("x-permission-level", "Admin")
    .header("x-founder", "true");

    let read = |request: axum::http::request::Builder| async move {
        let request = request.body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()
    };
    let body = read(anonymous).await;
    assert_eq!(read(claimed).await, body, "{path}");
    assert_eq!(body["placeholder"], true);
    assert_eq!(body["placeholder_reason"], PLACEHOLDER_REASON);
    assert_eq!(body["guild_id"], guild);
    body
}

#[tokio::test]
async fn anonymous_setup_stops_at_the_authority_gate() {
    let app = api_router();
    for guild in GUILDS {
        let body = placeholder(&app, guild, "setup").await;
        let gate = &body["authority_gate"];
        assert_eq!(gate["state"], "blocked");
        for flag in [
            "owner",
            "administrator",
            "manage_guild_only",
            "can_continue",
        ] {
            assert_eq!(gate[flag], false, "{guild} {flag}");
        }
        assert!(gate["blocking_reason"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty()));
        let step = body["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|step| step["id"] == "authority_gate")
            .unwrap();
        assert_eq!(step["state"], gate["state"]);
        assert_eq!(step["blocking"], true);
        let readiness = &body["publish_readiness"];
        assert_eq!(readiness["state"], "blocked");
        assert_eq!(readiness["can_publish"], false);
        assert_eq!(readiness["can_test"], false);
        assert!(readiness["blockers"]
            .as_array()
            .unwrap()
            .contains(&step["id"]));
        assert_eq!(body["completion"]["next_step_id"], step["id"]);
        assert_eq!(body["completion"]["completed"], false);
    }
}

#[tokio::test]
async fn anonymous_summaries_never_report_effective_permissions() {
    let app = api_router();
    for guild in GUILDS {
        let body = placeholder(&app, guild, "access-summary").await;
        assert_eq!(body["active"], false);
        assert_eq!(body["access_tier"], "placeholder");
        let modules = body["module_permission_checks"].as_array().unwrap();
        assert!(!modules.is_empty(), "expected sample module decisions");
        for decision in std::iter::once(&body["dashboard_access"]).chain(modules) {
            assert_eq!(decision["granted"], false, "{guild} {}", decision["scope"]);
            assert_eq!(decision.get("effective_level"), Some(&Value::Null));
        }
    }
}

// Repository availability is independent of request authentication.
struct UnusedRepositories;

impl tjarvis_api::ApiRepositoryProvider for UnusedRepositories {
    fn guild_repo(&self) -> &(dyn tjarvis_db::GuildRepository + Send + Sync) {
        panic!("no authenticated guild")
    }

    fn module_repo(&self) -> &(dyn tjarvis_db::ModuleRepository + Send + Sync) {
        panic!("no authenticated guild")
    }

    fn runtime_config_repo(&self) -> &(dyn tjarvis_db::RuntimeConfigRepository + Send + Sync) {
        panic!("no authenticated guild")
    }

    fn entitlement_repo(&self) -> &(dyn tjarvis_db::EntitlementRepository + Send + Sync) {
        panic!("no authenticated guild")
    }

    fn audit_log_repo(&self) -> &(dyn tjarvis_db::AuditLogRepository + Send + Sync) {
        panic!("no authenticated guild")
    }

    fn setup_repo(&self) -> &(dyn tjarvis_db::SetupRepository + Send + Sync) {
        panic!("no authenticated guild")
    }
}

#[tokio::test]
async fn repository_presence_grants_no_authority_or_reads() {
    let state = tjarvis_api::AppState::with_repositories(std::sync::Arc::new(UnusedRepositories));
    let configured = tjarvis_api::api_router_with_state(state);
    let default = api_router();
    for guild in GUILDS {
        for resource in ["setup", "access-summary"] {
            assert_eq!(
                placeholder(&configured, guild, resource).await,
                placeholder(&default, guild, resource).await
            );
        }
    }
}

#[tokio::test]
async fn static_catalogue_never_reads_guild_repositories() {
    let state = tjarvis_api::AppState::with_repositories(std::sync::Arc::new(UnusedRepositories));
    let response = tjarvis_api::api_router_with_state(state)
        .oneshot(
            Request::get("/v1/modules/catalog")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        body["modules"].as_array().unwrap().len(),
        tjarvis_modules::all_modules().len()
    );
}

#[tokio::test]
async fn anonymous_audit_history_stays_empty_with_or_without_repositories() {
    use tjarvis_api::{api_router_with_state, AppState};

    let mut state = AppState::with_repositories(std::sync::Arc::new(UnusedRepositories));
    let configured = api_router_with_state(state.clone());
    state.placeholder_mode = false;
    let routers = [
        ("default", api_router()),
        ("configured", configured),
        ("placeholder mode off", api_router_with_state(state)),
    ];

    for guild in GUILDS {
        let expected = serde_json::json!({
            "placeholder": true,
            "placeholder_reason": PLACEHOLDER_REASON,
            "guild_id": guild,
            "records": [],
        });
        for (provider, app) in &routers {
            assert_eq!(
                placeholder(app, guild, "audit-logs").await,
                expected,
                "{provider} {guild}"
            );
        }
    }
}
