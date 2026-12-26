//! The default in-process scaffold must never trust client-supplied identity,
//! grants or commercial status. No external session or provider is involved.

use std::collections::BTreeSet;

use axum::body::{to_bytes, Body};
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tjarvis_api::api_router;
use tower::ServiceExt;

#[path = "../../../tests/fixtures/catalogue.rs"]
mod catalogue;

const USER: &str = "fixture-claimant";
const CUSTOMER: &str = "fixture-buyer";

fn check_public_label(text: &str) {
    let normalized = text.to_ascii_lowercase().replace(['_', '-', ' '], "");
    for private in ["payer", "customer", "paidby", "purchasedby"] {
        assert!(
            !normalized.contains(private),
            "billing identity label in scaffold response"
        );
    }
}

fn check_public_json(value: &Value) {
    match value {
        Value::String(text) => check_public_label(text),
        Value::Array(items) => items.iter().for_each(check_public_json),
        Value::Object(fields) => {
            for (key, item) in fields {
                check_public_label(key);
                check_public_json(item);
            }
        }
        _ => {}
    }
}

async fn request(
    app: &Router,
    method: Method,
    path: &str,
    payload: Option<Value>,
    claims: bool,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method);
    req = if claims {
        req.uri(format!(
            "{path}?user_id={USER}&customer_id={CUSTOMER}&entitlement=active"
        ))
        .header("x-user-id", USER)
        .header("x-customer-id", CUSTOMER)
        .header("x-guild-id", "guild-b")
        .header("x-permission-level", "Admin")
        .header("x-founder", "true")
    } else {
        req.uri(path)
    };
    let body = match payload {
        Some(data) => {
            req = req.header("content-type", "application/json");
            Body::from(data.to_string())
        }
        None => Body::empty(),
    };
    let response = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, 64 * 1024).await.unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    let text = json.to_string().to_ascii_lowercase();
    for marker in [USER, CUSTOMER, "guild-b"] {
        assert!(!text.contains(marker), "client marker echoed on {path}");
        for header in parts.headers.values() {
            assert!(
                !String::from_utf8_lossy(header.as_bytes())
                    .to_ascii_lowercase()
                    .contains(marker),
                "client marker in response header on {path}"
            );
        }
    }
    check_public_json(&json);
    (status, json)
}

#[tokio::test]
async fn identity_and_access_placeholders_ignore_self_asserted_grants() {
    let app = api_router();
    for path in [
        "/v1/me",
        "/v1/me/guilds",
        "/v1/modules/catalog",
        "/v1/guilds/guild-a/access-summary",
        "/v1/guilds/guild-a/modules",
        "/v1/guilds/guild-a/access-rules",
    ] {
        let baseline = request(&app, Method::GET, path, None, false).await;
        let claimed = request(&app, Method::GET, path, None, true).await;
        assert_eq!(claimed, baseline, "{path}");
        let (status, body) = claimed;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(body["placeholder"], true, "{path}");
        if path.starts_with("/v1/guilds/") {
            assert_eq!(body["guild_id"], "guild-a", "{path}");
        }
        match path {
            "/v1/me" => {
                assert_eq!(body.get("user_id"), Some(&Value::Null));
                assert_eq!(body.get("username"), Some(&Value::Null));
                assert_eq!(body["guild_count"], 0);
            }
            "/v1/me/guilds" => assert_eq!(body["guilds"], json!([])),
            "/v1/modules/catalog" => {
                let mut seen = BTreeSet::new();
                for item in body["modules"].as_array().unwrap() {
                    let id = item["module_id"].as_str().unwrap();
                    assert!(seen.insert(id), "duplicate catalogue entry {id}");
                    if id == "music" {
                        assert_eq!(item["launch_status"], "roadmap");
                    } else {
                        assert!(
                            catalogue::LAUNCH.contains(&id),
                            "unknown catalogue entry {id}"
                        );
                    }
                }
                assert!(!seen.is_empty());
            }
            "/v1/guilds/guild-a/access-summary" => {
                assert_eq!(body["access_tier"], "placeholder");
                assert_eq!(body["active"], false);
                assert_eq!(body["dashboard_access"]["granted"], false);
            }
            "/v1/guilds/guild-a/modules" => assert_eq!(body["modules"], json!([])),
            _ => {}
        }
    }
}

#[tokio::test]
async fn no_catalogue_item_accepts_a_client_grant_or_module_action() {
    let app = api_router();
    for id in catalogue::LAUNCH.into_iter().chain(["music"]) {
        let module = format!("/v1/guilds/guild-a/modules/{id}");
        let claims = json!({
            "module_id": id, "scope": format!("module:{id}"),
            "permission_level": "Admin", "granted_to": USER,
            "user_id": USER, "customer_id": CUSTOMER, "entitlement": "active", "state": "live"
        });
        for (method, path) in [
            (Method::POST, "/v1/guilds/guild-a/access-rules".into()),
            (Method::PUT, module.clone()),
            (Method::POST, format!("{module}/publish")),
            (Method::POST, format!("{module}/test")),
        ] {
            let (status, body) = request(&app, method, &path, Some(claims.clone()), true).await;
            assert_eq!(status, StatusCode::NOT_IMPLEMENTED, "{path} {id}");
            assert_eq!(body["error"]["code"], "NOT_IMPLEMENTED", "{path} {id}");
        }
    }
}

#[tokio::test]
async fn self_asserted_admin_cannot_change_an_existing_access_rule() {
    let app = api_router();
    let rules = "/v1/guilds/guild-a/access-rules";
    let (status, data) = request(&app, Method::GET, rules, None, false).await;
    assert_eq!(status, StatusCode::OK);
    let id = data["rules"][0]["rule_id"].as_str().unwrap();
    let path = format!("{rules}/{id}");
    for (method, payload) in [
        (
            Method::PATCH,
            Some(json!({"permission_level": "Admin", "granted_to": USER})),
        ),
        (Method::DELETE, None),
    ] {
        let (status, body) = request(&app, method, &path, payload, true).await;
        assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
        assert_eq!(body["error"]["code"], "NOT_IMPLEMENTED");
    }
}
