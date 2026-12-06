use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::Serialize;

use crate::plugin::portal::Icon;
use crate::plugin::portal::Page;

#[distributed_slice(crate::plugin::portal::PORTAL_PAGES)]
static PAGE: Page = Page { plugin: "srvpro_api::plugin::roomlist", route: "", export: "Room", topbar: false };

#[distributed_slice(crate::plugin::portal::PORTAL_ICONS)]
static ICON: Icon = Icon { plugin: "srvpro_api::plugin::roomlist", order: 0, export: "Refresh" };

#[distributed_slice(srvpro_api::SRVPRO_API_ROUTERS)]
static ROUTER: (&'static str, fn() -> Router) = ("srvpro_api::plugin::roomlist", build_room_actions_router);

#[derive(Serialize)]
pub struct RoomAction {
    pub plugin: &'static str,
    pub order: i32,
    pub export: &'static str,
}

#[distributed_slice]
pub static ROOM_ACTIONS: [RoomAction];

fn build_room_actions_router() -> Router {
    Router::new().route("/api/rooms/actions", get(room_actions))
}

async fn room_actions() -> Json<Vec<&'static RoomAction>> {
    let enabled = &srvpro::configuration::get().enable_plugins;
    let mut actions = ROOM_ACTIONS.iter().filter(|action| enabled.contains(action.plugin)).collect::<Vec<_>>();
    actions.sort_by_key(|action| action.order);
    Json(actions)
}
