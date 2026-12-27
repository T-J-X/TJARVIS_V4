use std::collections::HashSet;
use std::path::PathBuf;

use axum::body::{to_bytes, Body};
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tjarvis_api::{api_router as api_router_from_lib, contracts, AppState};
use tower::ServiceExt;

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
        path_template: "/v1/guilds/{guild_id}/setup",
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
    let print_fixtures = std::env::var("TJARVIS_PRINT_CLIENT_FIXTURES").as_deref() == Ok("1");
    if print_fixtures {
        // Separate the first fixture from the test harness prefix under --nocapture.
        println!();
    }
    for route in OPENAPI_ROUTE_MATRIX {
        let path = render_path(route.path_template);
        let payload = action_route_payloads
            .iter()
            .find(|candidate| {
                candidate.method == route.method && candidate.path_template == route.path_template
            })
            .and_then(|candidate| candidate.payload.as_ref());

        let (status, response) = send_request(&app, route.method.clone(), &path, payload).await;
        assert_eq!(
            status, route.status,
            "router status mismatch for {}",
            route.path_template
        );
        if print_fixtures {
            let fixture = json!({
                "method": route.method.as_str(),
                "path": path,
                "body": payload,
                "status": status.as_u16(),
                "response": response,
            });
            println!("AXUM_CLIENT_FIXTURE={fixture}");
        }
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
        if route.path_template == "/v1/guilds/{guild_id}/setup" {
            let steps = body["steps"]
                .as_array()
                .expect("setup steps should be an array");
            let mut step_ids = HashSet::new();

            for step in steps {
                let step_id = step["id"]
                    .as_str()
                    .expect("setup step should include id string");
                step_ids.insert(step_id.to_string());
            }

            let required_steps = [
                "first_run",
                "authority_gate",
                "bot_install",
                "discord_sync",
                "permission_health",
                "starter_modules",
                "publish_readiness",
                "completion",
            ];
            for &required_step in &required_steps {
                assert!(
                    step_ids.contains(required_step),
                    "{}/setup steps must include {required_step}",
                    route.path_template
                );
            }

            let bot_install = body["bot_install"]
                .as_object()
                .expect("setup should include bot_install object");
            assert!(
                bot_install["state"].as_str().is_some(),
                "setup bot_install.state must be present"
            );
            assert!(
                bot_install["installed"].is_boolean(),
                "setup bot_install.installed must be boolean"
            );
            assert!(
                bot_install["invite_link_available"].is_boolean(),
                "setup bot_install.invite_link_available must be boolean"
            );
            assert!(
                bot_install["message"].as_str().is_some(),
                "setup bot_install.message must be a string"
            );

            let scopes = bot_install["scopes"]
                .as_object()
                .expect("setup bot_install should include scopes object");
            let required_scopes = scopes["required_scopes"]
                .as_array()
                .expect("bot_install.scopes.required_scopes should be an array");
            assert!(
                required_scopes.iter().any(|scope| scope == "bot"),
                "setup bot_install.required_scopes should include bot"
            );
            assert!(
                required_scopes
                    .iter()
                    .any(|scope| scope == "applications.commands"),
                "setup bot_install.required_scopes should include applications.commands"
            );

            let permission_contracts = bot_install["permission_contracts"]
                .as_array()
                .expect("bot_install.permission_contracts should be an array");
            assert!(
                !permission_contracts.is_empty(),
                "setup bot_install.permission_contracts should be non-empty"
            );

            let invite_placeholder = bot_install["invite_placeholder"]
                .as_object()
                .expect("bot_install should include invite_placeholder object");
            assert_eq!(
                invite_placeholder["placeholder"].as_bool(),
                Some(true),
                "setup bot_install.invite_placeholder.placeholder should be true"
            );
            let invite_url = invite_placeholder["url"]
                .as_str()
                .expect("setup bot_install.invite_placeholder.url should be string");
            assert!(
                invite_url.contains("placeholder"),
                "setup bot_install.invite_placeholder.url should be clearly placeholder-only"
            );

            let invite_url_lc = invite_url.to_ascii_lowercase();
            assert!(
                !invite_url_lc.contains("client_secret")
                    && !invite_url_lc.contains("access_token")
                    && !invite_url_lc.contains("refresh_token"),
                "setup bot_install.invite_placeholder.url should not contain obvious secrets"
            );

            let discord_sync = body["discord_sync"]
                .as_object()
                .expect("setup should include discord_sync object");
            let readiness = discord_sync["readiness"]
                .as_object()
                .expect("discord_sync should include readiness object");
            let required_targets = readiness["required_targets"]
                .as_array()
                .expect("discord_sync.readiness.required_targets should be an array");
            assert!(
                !required_targets.is_empty(),
                "setup discord_sync.readiness.required_targets should be non-empty"
            );
            assert!(
                readiness["ready_for_publish"].as_bool().is_some(),
                "setup discord_sync.readiness.ready_for_publish should be boolean"
            );

            let payload = body.to_string().to_ascii_lowercase();
            assert!(
                !payload.contains("client_secret")
                    && !payload.contains("access_token")
                    && !payload.contains("refresh_token")
                    && !payload.contains("bot_token"),
                "setup payload should not contain obvious token/client-secret values"
            );
        }
        if route.path_template == "/v1/guilds/{guild_id}/health" {
            let checks = body["checks"]
                .as_array()
                .expect("health checks should be an array");
            let module_health = body["module_health"]
                .as_array()
                .expect("module_health should be an array");
            let checked_at = body["checked_at"].as_str();
            let first = module_health
                .first()
                .expect("module_health should include scaffold placeholder entry");
            let first_checks = first["checks"]
                .as_array()
                .expect("module health checks should be an array");
            let first_has_scope = first_checks
                .first()
                .and_then(|check| check["scope"].as_str())
                .is_some();

            assert!(
                !checks.is_empty(),
                "/v1/guilds/{{guild_id}}/health should include fallback checks"
            );
            assert!(
                !module_health.is_empty(),
                "/v1/guilds/{{guild_id}}/health should include placeholder module entries"
            );
            assert!(
                checked_at == Some("2026-07-05T00:00:00Z"),
                "/v1/guilds/{{guild_id}}/health checked_at should be scaffold-safe timestamp"
            );
            assert!(
                first_has_scope,
                "placeholder module health should include check scope field"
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
    api_router_from_lib()
}

#[tokio::test]
async fn smoke_app_state_defaults_to_unconfigured_repositories() {
    let state = AppState::default();
    assert!(
        state.repositories.is_none(),
        "placeholder state should not have repositories configured"
    );
}

#[tokio::test]
async fn explicit_default_state_matches_the_public_router_for_every_route() {
    let default = api_router();
    let explicit = tjarvis_api::api_router_with_state(AppState::default());
    let actions = action_routes();
    for route in OPENAPI_ROUTE_MATRIX {
        let path = render_path(route.path_template);
        let payload = actions
            .iter()
            .find(|action| {
                action.method == route.method && action.path_template == route.path_template
            })
            .and_then(|action| action.payload.as_ref());
        let expected = send_request(&default, route.method.clone(), &path, payload).await;
        let actual = send_request(&explicit, route.method.clone(), &path, payload).await;
        assert_eq!(actual, expected, "{} {path}", route.method);
    }
}
