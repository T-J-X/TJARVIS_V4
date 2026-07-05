#[path = "../src/app.rs"]
mod app;
#[path = "../src/contracts.rs"]
mod contracts;
#[path = "../src/routes/v1/guilds.rs"]
mod guilds;
#[path = "../src/routes/v1/me.rs"]
mod me;
#[path = "../src/telemetry_context.rs"]
mod telemetry_context;

use std::collections::HashSet;
use std::path::PathBuf;

use axum::body::{to_bytes, Body};
use axum::extract::{FromRef, State};
use axum::http::{Method, Request, StatusCode};
use axum::routing::{delete, get, patch, post, put, Router};
use axum::Json;
use serde_json::{json, Value};
use tower::ServiceExt;

impl FromRef<()> for app::AppState {
    fn from_ref(_state: &()) -> Self {
        app::AppState::default()
    }
}

struct TestRouteSpec {
    method: Method,
    path_template: &'static str,
    status: StatusCode,
}

#[derive(Clone)]
struct TestActionRoute {
    method: Method,
    path_template: &'static str,
    payload: Option<Value>,
    spec_marker: &'static str,
}

const OPENAPI_ROUTE_MATRIX: &[TestRouteSpec] = &[
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/me",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/me/guilds",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/sync-state",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/access-summary",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/modules",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/modules/catalog",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/access-rules",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/audit-logs",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::GET,
        path_template: "/v1/guilds/{guild_id}/health",
        status: StatusCode::OK,
    },
    TestRouteSpec {
        method: Method::POST,
        path_template: "/v1/guilds/{guild_id}/sync",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::PUT,
        path_template: "/v1/guilds/{guild_id}/modules/{module_id}",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::POST,
        path_template: "/v1/guilds/{guild_id}/modules/{module_id}/publish",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::POST,
        path_template: "/v1/guilds/{guild_id}/modules/{module_id}/test",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::POST,
        path_template: "/v1/guilds/{guild_id}/access-rules",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::PATCH,
        path_template: "/v1/guilds/{guild_id}/access-rules/{rule_id}",
        status: StatusCode::NOT_IMPLEMENTED,
    },
    TestRouteSpec {
        method: Method::DELETE,
        path_template: "/v1/guilds/{guild_id}/access-rules/{rule_id}",
        status: StatusCode::NOT_IMPLEMENTED,
    },
];

fn render_path(path_template: &str) -> String {
    path_template
        .replace("{guild_id}", "guild-123")
        .replace("{module_id}", "events")
        .replace("{rule_id}", "rule-001")
}

fn action_routes() -> Vec<TestActionRoute> {
    vec![
        TestActionRoute {
            method: Method::POST,
            path_template: "/v1/guilds/{guild_id}/sync",
            payload: None,
            spec_marker: "POST /v1/guilds/{guild_id}/sync",
        },
        TestActionRoute {
            method: Method::PUT,
            path_template: "/v1/guilds/{guild_id}/modules/{module_id}",
            payload: Some(json!({
                "state": "enabled",
                "settings": { "dummy": true }
            })),
            spec_marker: "PUT /v1/guilds/{guild_id}/modules/{module_id}",
        },
        TestActionRoute {
            method: Method::POST,
            path_template: "/v1/guilds/{guild_id}/modules/{module_id}/publish",
            payload: None,
            spec_marker: "POST /v1/guilds/{guild_id}/modules/{module_id}/publish",
        },
        TestActionRoute {
            method: Method::POST,
            path_template: "/v1/guilds/{guild_id}/modules/{module_id}/test",
            payload: None,
            spec_marker: "POST /v1/guilds/{guild_id}/modules/{module_id}/test",
        },
        TestActionRoute {
            method: Method::POST,
            path_template: "/v1/guilds/{guild_id}/access-rules",
            payload: Some(json!({
                "module_id": "events",
                "scope": "module:events",
                "permission_level": "Edit",
                "granted_to": "manual-interface:user-example",
            })),
            spec_marker: "POST /v1/guilds/{guild_id}/access-rules",
        },
        TestActionRoute {
            method: Method::PATCH,
            path_template: "/v1/guilds/{guild_id}/access-rules/{rule_id}",
            payload: Some(json!({
                "permission_level": "View"
            })),
            spec_marker: "PATCH /v1/guilds/{guild_id}/access-rules/{rule_id}",
        },
        TestActionRoute {
            method: Method::DELETE,
            path_template: "/v1/guilds/{guild_id}/access-rules/{rule_id}",
            payload: None,
            spec_marker: "DELETE /v1/guilds/{guild_id}/access-rules/{rule_id}",
        },
    ]
}

fn parse_openapi_routes() -> HashSet<String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let openapi_path = manifest_dir.join("openapi/openapi.yaml");
    let content = std::fs::read_to_string(openapi_path)
        .expect("apps/api/openapi/openapi.yaml should be readable");

    let mut routes = HashSet::new();
    let mut in_paths = false;
    let mut current_path = None;

    for line in content.lines() {
        let trimmed = line.trim();
        let indent = line.len().saturating_sub(trimmed.len());

        if trimmed == "paths:" {
            in_paths = true;
            continue;
        }

        if !in_paths {
            continue;
        }

        if indent == 0 {
            break;
        }

        if indent == 2 && trimmed.starts_with('/') && trimmed.ends_with(':') {
            current_path = Some(trimmed.trim_end_matches(':').to_string());
            continue;
        }

        if indent == 4 && trimmed.ends_with(':') {
            if let Some(path) = current_path.as_ref() {
                let method = trimmed.trim_end_matches(':');
                if matches!(
                    method,
                    "get" | "post" | "put" | "patch" | "delete" | "head" | "options" | "trace"
                ) {
                    routes.insert(format!("{} {}", method.to_ascii_uppercase(), path));
                }
            }
        }
    }

    routes
}

fn route_spec_set() -> HashSet<String> {
    OPENAPI_ROUTE_MATRIX
        .iter()
        .map(|route| format!("{} {}", route.method, route.path_template))
        .collect()
}

async fn send_request(
    app: &Router<()>,
    method: Method,
    path: &str,
    payload: Option<&Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(path);

    let request = if let Some(payload) = payload {
        request = request.header("content-type", "application/json");
        request
            .body(Body::from(payload.to_string()))
            .expect("request body conversion must succeed")
    } else {
        request
            .body(Body::empty())
            .expect("request body conversion must succeed")
    };

    let response = app
        .clone()
        .into_service()
        .oneshot(request)
        .await
        .expect("app service must return a response");

    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body must be readable");
    let json = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));

    (status, json)
}

#[tokio::test]
async fn smoke_openapi_routes_are_listed_and_covered() {
    let openapi_routes = parse_openapi_routes();
    let expected = route_spec_set();

    let expected_v1 = expected
        .iter()
        .filter(|route| route.contains(" /v1/"))
        .collect::<HashSet<_>>();
    let actual_v1 = openapi_routes
        .iter()
        .filter(|route| route.contains(" /v1/"))
        .collect::<HashSet<_>>();

    for route in &expected {
        assert!(
            openapi_routes.contains(route),
            "expected OpenAPI route missing: {route}"
        );
    }

    for route in &expected_v1 {
        assert!(
            actual_v1.contains(route),
            "OpenAPI route not covered by route smoke matrix: {route}"
        );
    }

    for route in &actual_v1 {
        assert!(
            expected_v1.contains(route),
            "smoke test matrix does not cover OpenAPI route: {route}"
        );
    }

    let app = api_router();
    let action_route_payloads = action_routes();
    for route in OPENAPI_ROUTE_MATRIX {
        let path = render_path(route.path_template);
        let payload = action_route_payloads
            .iter()
            .find(|candidate| {
                candidate.method == route.method && candidate.path_template == route.path_template
            })
            .and_then(|candidate| candidate.payload.as_ref());

        let (status, _) = send_request(&app, route.method.clone(), &path, payload).await;
        assert_eq!(
            status, route.status,
            "router status mismatch for {}",
            route.path_template
        );
    }
}

#[tokio::test]
async fn smoke_read_routes_return_placeholder_payload() {
    let app = api_router();

    let read_routes: Vec<_> = OPENAPI_ROUTE_MATRIX
        .iter()
        .filter(|route| route.status == StatusCode::OK)
        .collect();

    for route in read_routes {
        let path = render_path(route.path_template);
        let (status, body) = send_request(&app, route.method.clone(), &path, None).await;

        assert_eq!(
            status,
            StatusCode::OK,
            "{} should return placeholder 200",
            route.path_template
        );
        assert_eq!(
            body["placeholder"].as_bool(),
            Some(true),
            "{} placeholder flag must be true",
            route.path_template
        );
        assert_eq!(
            body["placeholder_reason"].as_str(),
            Some(contracts::PLACEHOLDER_REASON),
            "{} placeholder reason must match constant",
            route.path_template
        );
        if route.path_template == "/v1/modules/catalog" {
            let modules = body["modules"]
                .as_array()
                .expect("modules field should be an array");
            assert!(
                !modules.is_empty(),
                "catalog should include placeholder module items"
            );
        }
    }
}

#[tokio::test]
async fn smoke_action_routes_return_not_implemented() {
    let app = api_router();

    for route in action_routes() {
        let path = render_path(route.path_template);
        let (status, body) =
            send_request(&app, route.method.clone(), &path, route.payload.as_ref()).await;

        assert_eq!(
            status,
            StatusCode::NOT_IMPLEMENTED,
            "{} should return 501",
            route.path_template
        );
        assert_ne!(status, StatusCode::OK);
        assert_ne!(status, StatusCode::CREATED);
        assert_ne!(status, StatusCode::ACCEPTED);
        assert_ne!(status, StatusCode::NO_CONTENT);
        assert!(
            body.get("status").is_none(),
            "{} must not serialize top-level status",
            route.path_template
        );

        assert!(
            body["error"].get("error").is_none(),
            "{} must not wrap error again",
            route.path_template
        );

        let error = body.get("error").expect("expected top-level error object");
        let code = error
            .get("code")
            .and_then(Value::as_str)
            .expect("expected error.code");
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .expect("expected error.message");
        let details = error.get("details").and_then(Value::as_str).unwrap_or("");

        assert_eq!(
            code, "NOT_IMPLEMENTED",
            "{} must return structured NOT_IMPLEMENTED code",
            route.path_template
        );
        assert_eq!(
            message, "Route is scaffold-only in this API foundation slice",
            "{} must return placeholder message",
            route.path_template
        );
        assert!(
            details.contains(route.spec_marker),
            "{} details must identify route: {details}",
            route.path_template
        );
    }
}

#[tokio::test]
async fn smoke_unknown_route_returns_404() {
    let app = api_router();
    let (status, _) = send_request(&app, Method::GET, "/v1/does-not-exist", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn api_router() -> Router<()> {
    Router::new()
        .route("/v1/me", get(me::get_me))
        .route("/v1/me/guilds", get(me::get_me_guilds))
        .route("/v1/guilds/:guild_id", get(guilds::get_guild))
        .route("/v1/guilds/:guild_id/sync", post(guilds::sync_guild))
        .route(
            "/v1/guilds/:guild_id/sync-state",
            get(guilds::get_sync_state),
        )
        .route(
            "/v1/guilds/:guild_id/access-summary",
            get(guilds::get_access_summary),
        )
        .route("/v1/guilds/:guild_id/modules", get(guilds::list_modules))
        .route(
            "/v1/guilds/:guild_id/modules/:module_id",
            put(guilds::upsert_module),
        )
        .route(
            "/v1/guilds/:guild_id/modules/:module_id/publish",
            post(guilds::publish_module),
        )
        .route(
            "/v1/guilds/:guild_id/modules/:module_id/test",
            post(guilds::test_module),
        )
        .route(
            "/v1/guilds/:guild_id/access-rules",
            get(guilds::list_access_rules),
        )
        .route(
            "/v1/guilds/:guild_id/access-rules",
            post(guilds::create_access_rule),
        )
        .route(
            "/v1/guilds/:guild_id/access-rules/:rule_id",
            patch(guilds::update_access_rule),
        )
        .route(
            "/v1/guilds/:guild_id/access-rules/:rule_id",
            delete(guilds::delete_access_rule),
        )
        .route("/v1/guilds/:guild_id/audit-logs", get(guilds::audit_logs))
        .route("/v1/guilds/:guild_id/health", get(guilds::health))
        .route("/v1/modules/catalog", get(get_modules_catalog))
        .with_state(app::AppState::default())
        .with_state(())
}

async fn get_modules_catalog(
    State(_state): State<app::AppState>,
) -> contracts::ApiResult<contracts::ModuleCatalogResponse> {
    Ok(Json(contracts::ModuleCatalogResponse {
        placeholder: true,
        placeholder_reason: contracts::PLACEHOLDER_REASON.to_string(),
        modules: vec![contracts::ModuleCatalogItem {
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
        }],
    }))
}
