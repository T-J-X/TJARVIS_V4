use axum::{extract::State, Json};

use crate::{
    app::AppState,
    contracts::{ApiResult, MeGuildsResponse, MeResponse, PLACEHOLDER_REASON},
};

pub async fn get_me(State(_state): State<AppState>) -> ApiResult<MeResponse> {
    Ok(Json(MeResponse {
        placeholder: true,
        placeholder_reason: PLACEHOLDER_REASON.to_string(),
        user_id: None,
        username: None,
        guild_count: 0,
    }))
}

pub async fn get_me_guilds(State(_state): State<AppState>) -> ApiResult<MeGuildsResponse> {
    Ok(Json(MeGuildsResponse {
        placeholder: true,
        placeholder_reason: PLACEHOLDER_REASON.to_string(),
        guilds: vec![],
    }))
}
