//! srvpro's `/api/getrooms` and `/api/message` compatibility endpoints for existing dashboards.

use axum::Router;
use axum::extract::Extension;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::http::header::UPGRADE;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;
use serde::Deserialize;
use serde_json::Value;
use serde_json::json;
use tower::ServiceExt;

use crate::auth;
use crate::auth::Identity;
use crate::plugin::death;
use crate::plugin::roomlist;
use crate::plugin::shout;
use crate::plugin::stop;
use crate::plugin::terminate;
use crate::plugin::welcome;
use srvpro::room::ROOMS;

/// Name for activitating this module in the plugin system.
#[distributed_slice(srvpro::plugin::SRVPRO_DEFAULT_ENABLED_PLUGINS)]
pub static NAME: &'static str = module_path!();

#[derive(Deserialize)]
struct CompatQuery {
    #[serde(default)]
    callback: String,
    shout: Option<String>,
    stop: Option<String>,
    welcome: Option<String>,
    getwelcome: Option<String>,
    kick: Option<String>,
    death: Option<String>,
    deathcancel: Option<String>,
}

#[api]
fn build_compat_router() -> Router {
    auth::optional(roomlist::PERMISSION, Router::new().route("/api/getrooms", get(get_rooms)))
        .route("/", get(root))
        .route("/api/message", get(message))
}

async fn get_rooms(Query(query): Query<CompatQuery>, identity: Option<Extension<Identity>>) -> Response {
    match roomlist::get_rooms(identity).await {
        Ok(rooms) => reply(&query.callback, serde_json::to_value(rooms.0).unwrap_or(Value::Null)),
        Err(status) => status.into_response(),
    }
}

async fn root(headers: HeaderMap, request: Request) -> Response {
    let websocket = headers.get(UPGRADE).and_then(|value| value.to_str().ok()).is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
    forward(request, if websocket { "/api/rooms/subscribe" } else { "/index.html" }).await
}

async fn message(request: Request) -> Response {
    let Ok(query) = serde_urlencoded::from_str::<CompatQuery>(request.uri().query().unwrap_or_default()) else {
        return StatusCode::BAD_REQUEST.into_response()
    };
    let callback = query.callback.as_str();
    if let Some(value) = filled(query.shout) {
        if !auth::authorized(&request, "shout") { return reply(callback, json!(["密码错误", 0])) }
        shout::broadcast(&value);
        return reply(callback, json!(["shout ok", value]))
    }
    if let Some(value) = filled(query.stop) {
        if !auth::authorized(&request, "stop") { return reply(callback, json!(["密码错误", 0])) }
        stop::set(&value).await;
        let payload = if value == "false" { Value::Bool(false) } else { Value::String(value) };
        return reply(callback, json!(["stop ok", payload]))
    }
    if let Some(value) = filled(query.welcome) {
        if !auth::authorized(&request, "change_settings") { return reply(callback, json!(["密码错误", 0])) }
        return match welcome::change(&value).await {
            Ok(()) => reply(callback, json!(["welcome ok", value])),
            Err(error) => {
                log::warn!("cannot change welcome: {error}");
                reply(callback, json!(["welcome fail", value]))
            },
        }
    }
    if filled(query.getwelcome).is_some() {
        if !auth::authorized(&request, "change_settings") { return reply(callback, json!(["密码错误", 0])) }
        return reply(callback, json!(["get ok", welcome::current()]))
    }
    if let Some(value) = filled(query.kick) {
        if !auth::authorized(&request, "kick_user") { return reply(callback, json!(["密码错误", 0])) }
        if value == "all" {
            let rooms = ROOMS.read().keys().cloned().collect::<Vec<String>>();
            if rooms.is_empty() { return reply(callback, json!(["room not found", value])) }
            for room in rooms { terminate::terminate(Path(room)).await.ok(); }
            return reply(callback, json!(["kick ok", value]))
        }
        if terminate::terminate(Path(value.clone())).await.is_err() { return reply(callback, json!(["room not found", value])) }
        return reply(callback, json!(["kick ok", value]))
    }
    if let Some(value) = filled(query.death) {
        if !auth::authorized(&request, "start_death") { return reply(callback, json!(["密码错误", 0])) }
        if death::send_command(&value, "start_death") { return reply(callback, json!(["death ok", value])) }
        return reply(callback, json!(["room not found", value]))
    }
    if let Some(value) = filled(query.deathcancel) {
        if !auth::authorized(&request, "start_death") { return reply(callback, json!(["密码错误", 0])) }
        if death::send_command(&value, "cancel_death") { return reply(callback, json!(["death cancel ok", value])) }
        return reply(callback, json!(["room not found", value]))
    }
    StatusCode::BAD_REQUEST.into_response()
}

fn filled(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.is_empty())
}

fn reply(callback: &str, body: Value) -> Response {
    let body = body.to_string();
    if callback.is_empty() {
        ([(CONTENT_TYPE, "application/json")], body).into_response()
    } else {
        ([(CONTENT_TYPE, "text/javascript")], format!("{callback}( {body} );")).into_response()
    }
}

async fn forward(request: Request, path: &str) -> Response {
    let (mut parts, body) = request.into_parts();
    parts.uri = format!("{path}?{}", parts.uri.query().unwrap_or_default()).parse().expect("compat uri is valid");
    Router::clone(&crate::ROUTER.load_full()).oneshot(Request::from_parts(parts, body)).await.expect("router service is infallible")
}
