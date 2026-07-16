use super::error::ApiError;
use super::types::{GetQuery, PostBody, ReactionsResponse, ToggleResponse};
use crate::config::settings::Settings;
use crate::limit::rate_limiter::RateLimiter;
use crate::store::db::Db;
use crate::store::reactions;
use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, header};
use axum::routing::get;
use axum::{Json, Router};
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub db: Arc<Db>,
    pub limiter: Arc<RateLimiter>,
}

pub fn router(state: AppState) -> Router {
    let cors = cors_layer(&state.settings.cors.allowed_origins);
    Router::new()
        .route("/healthz", get(healthz))
        .route("/reactions/{slug}", get(get_reactions).post(post_reaction))
        .layer(cors)
        .with_state(state)
}

fn cors_layer(origins: &[String]) -> CorsLayer {
    let list: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|origin| origin.parse().ok())
        .collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(list))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
}

async fn healthz() -> &'static str {
    "ok"
}

async fn get_reactions(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<GetQuery>,
) -> Result<Json<ReactionsResponse>, ApiError> {
    let settings = &state.settings;
    if !valid_slug(&slug, settings.reactions.max_slug_len) {
        return Err(ApiError::BadRequest("invalid slug".to_string()));
    }
    let stored = reactions::counts(&state.db, &slug)?;
    let reacted = match query.visitor.as_deref().filter(|v| valid_visitor(v)) {
        Some(visitor) => reactions::reacted(&state.db, &slug, visitor)?,
        None => Vec::new(),
    };
    Ok(Json(ReactionsResponse {
        counts: build_counts(&settings.reactions.allowed_emoji, stored),
        slug,
        reacted,
    }))
}

async fn post_reaction(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<PostBody>,
) -> Result<Json<ToggleResponse>, ApiError> {
    let settings = &state.settings;
    if !valid_slug(&slug, settings.reactions.max_slug_len) {
        return Err(ApiError::BadRequest("invalid slug".to_string()));
    }
    if !settings.reactions.allowed_emoji.contains(&body.emoji) {
        return Err(ApiError::BadRequest("emoji not allowed".to_string()));
    }
    if !valid_visitor(&body.visitor) {
        return Err(ApiError::BadRequest("invalid visitor id".to_string()));
    }
    let ip = client_ip(&headers, addr.ip(), &settings.server.client_ip_header);
    if !state.limiter.check(ip) {
        return Err(ApiError::RateLimited);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let (reacted, count) = reactions::toggle(&state.db, &slug, &body.emoji, &body.visitor, now)?;
    Ok(Json(ToggleResponse {
        slug,
        emoji: body.emoji,
        count,
        reacted,
    }))
}

fn build_counts(
    allowed: &[String],
    stored: Vec<(String, i64)>,
) -> serde_json::Map<String, serde_json::Value> {
    let mut map = serde_json::Map::new();
    for emoji in allowed {
        map.insert(emoji.clone(), 0.into());
    }
    for (emoji, count) in stored {
        map.insert(emoji, count.into());
    }
    map
}

fn valid_slug(slug: &str, max_len: usize) -> bool {
    !slug.is_empty()
        && slug.len() <= max_len
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
}

fn valid_visitor(visitor: &str) -> bool {
    (8..=64).contains(&visitor.len())
        && visitor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn client_ip(headers: &HeaderMap, fallback: IpAddr, header_name: &str) -> IpAddr {
    if header_name.is_empty() {
        return fallback;
    }
    headers
        .get(header_name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(fallback)
}
