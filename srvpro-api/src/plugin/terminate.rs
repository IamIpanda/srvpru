//! Terminate one room. 

use axum::Json;
use axum::Router;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::delete;
use serde::Serialize;

use crate::auth;
use srvpro::mode::Provider;
use srvpro::room::Request;
use srvpro::room::ROOMS;

/// Name for activitating this module in the plugin system.
#[distributed_slice(srvpro::plugin::SRVPRO_DEFAULT_ENABLED_PLUGINS)]
pub static NAME: &'static str = module_path!();

const PERMISSION: &str = "terminate_room";

#[derive(Serialize)]
pub(crate) struct TerminateResult {
    message: String,
    payload: String,
}

#[api]
fn build_terminate_router() -> Router {
    auth::required(PERMISSION, Router::new().route("/api/rooms/{room}", delete(terminate)))
}

pub(crate) async fn terminate(Path(room): Path<String>) -> Result<Json<TerminateResult>, StatusCode> {
    let (sender, watcher) = {
        let rooms = ROOMS.read();
        let Some(host) = rooms.get(&room) else { return Err(StatusCode::NOT_FOUND) };
        let watcher = host.query(|room, _| match &room.provider {
            Some(Provider::Embedded(host)) => Some(host.finished_sender.subscribe()),
            _ => None,
        });
        (host.sender.clone(), watcher)
    };
    let mut watcher = watcher.await.ok().flatten().ok_or(StatusCode::CONFLICT)?;
    sender.unbounded_send(Request::Command("terminate", Box::new(()))).ok();
    watcher.wait_for(|finished| *finished).await.ok();
    Ok(Json(TerminateResult { message: "terminate ok".to_string(), payload: room }))
}
