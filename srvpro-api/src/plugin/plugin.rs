//! Plugin enablement and configuration refresh over HTTP.

use axum::Json;
use axum::Router;
use axum::routing::get;
use axum::routing::post;
use serde::Deserialize;
use serde::Serialize;

use crate::auth;
use srvpro::configuration;
use srvpro::room::CORE_NAME;

/// Name for activitating this module in the plugin system.
#[distributed_slice(srvpro::plugin::SRVPRO_DEFAULT_ENABLED_PLUGINS)]
pub static NAME: &'static str = module_path!();

const PERMISSION: &str = "change_settings";

#[derive(Deserialize)]
struct PluginsRequest {
    plugins: Vec<String>,
}

#[derive(Serialize)]
struct PluginsResult {
    plugins: Vec<String>,
}

#[derive(Serialize)]
struct PluginResult {
    message: String,
    plugins: Vec<String>,
}

#[api]
fn build_plugin_router() -> Router {
    auth::required(PERMISSION, Router::new()
        .route("/api/plugins", get(get_plugins))
        .route("/api/plugins/reload", post(reload_plugins))
        .route("/api/plugins/enable", post(enable_plugin))
        .route("/api/plugins/disable", post(disable_plugin)))
}

async fn get_plugins() -> Json<PluginsResult> {
    Json(PluginsResult { plugins: configuration::get().enable_plugins.iter().cloned().collect() })
}

async fn reload_plugins() -> Json<PluginResult> {
    srvpro::process(srvpro::message::LoadSettings.into()).await;
    let enable_plugins = configuration::get().enable_plugins.clone();
    srvpro::process(srvpro::message::AssembleConfiguration { plugin_names: enable_plugins.clone() }.into()).await;
    Json(PluginResult { message: "reload ok".to_string(), plugins: enable_plugins.into_iter().collect() })
}

async fn enable_plugin(Json(request): Json<PluginsRequest>) -> Json<PluginResult> {
    for plugin in &request.plugins {
        configuration::enable(plugin).await;
        crate::config::save_plugin_enabled(plugin, true);
    }
    srvpro::process(srvpro::message::AssembleConfiguration { plugin_names: [crate::NAME.to_string(), CORE_NAME.to_string()].into_iter().collect() }.into()).await;
    Json(PluginResult { message: "enable ok".to_string(), plugins: request.plugins })
}

async fn disable_plugin(Json(request): Json<PluginsRequest>) -> Json<PluginResult> {
    for plugin in &request.plugins {
        configuration::disable(plugin).await;
        crate::config::save_plugin_enabled(plugin, false);
    }
    srvpro::process(srvpro::message::AssembleConfiguration { plugin_names: [crate::NAME.to_string(), CORE_NAME.to_string()].into_iter().collect() }.into()).await;
    Json(PluginResult { message: "disable ok".to_string(), plugins: request.plugins })
}
