//! The portal bundle and the plugin that serves it.

use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::Serialize;
use tower_http::services::ServeDir;

use ygopro_derive::Configuration;

#[derive(Clone, Configuration)]
#[config(sync, register_to = "srvpro::plugin::CONFIGURATIONS")]
pub struct Configuration {
    /// Directory holding the built portal; empty disables static file serving.
    #[config(default = "\"portal\".to_string()")]
    pub static_dir: String,
}

/// Name for activitating this module in the plugin system.
#[distributed_slice(srvpro::plugin::SRVPRO_DEFAULT_ENABLED_PLUGINS)]
pub static NAME: &'static str = module_path!();

#[distributed_slice(srvpro_api::SRVPRO_API_ROUTERS)]
static ROUTER: (&'static str, fn() -> Router) = (module_path!(), build_portal_router);

/// Serves the portal bundle, its manifest and answers unknown paths with its `index.html`, so the client side router owns them.
pub fn build_portal_router() -> Router {
    let router = Router::new().route("/api/manifest", get(manifest));
    let static_dir = srvpro::configuration::get_configuration::<Configuration>().map(|configuration| configuration.static_dir).unwrap_or_default();
    if static_dir.is_empty() { return router.fallback_service(get(fallback)) }
    router.fallback_service(ServeDir::new(&static_dir).fallback(get(fallback)))
}

#[cfg(not(feature = "embedded-http"))]
async fn fallback() -> axum::response::Response {
    use axum::http::StatusCode;
    use axum::http::header;
    use axum::response::IntoResponse;

    let static_dir = srvpro::configuration::get_configuration::<Configuration>().map(|configuration| configuration.static_dir).unwrap_or_default();
    if let Ok(index) = tokio::fs::read(format!("{static_dir}/index.html")).await { return ([(header::CONTENT_TYPE, "text/html")], index).into_response() }
    StatusCode::NOT_FOUND.into_response()
}

/// A page '/xxx' on portal.
#[derive(Serialize)]
pub struct Page {
    /// Plugin name. The frontend will load the page component from this name.
    /// 
    /// If name is not in enabled plugins, the page will not be loaded.
    pub plugin: &'static str,
    /// The path of the page, e.g. '/example'.
    pub route: &'static str,
    /// The export name of the page component, e.g. 'ExamplePage'.
    pub export: &'static str,
    /// If the topbar is rendered on this page.
    pub topbar: bool,
}

/// A plugin script loaded before the shell renders.
#[derive(Serialize)]
pub struct Bootstrap {
    pub plugin: &'static str,
}

/// An icon shown on the portal topbar.
#[derive(Serialize)]
pub struct Icon {
    /// Plugin name. The frontend will load the icon component from this name.
    /// 
    /// If name is not in enabled plugins, the icon will not be loaded.
    pub plugin: &'static str,
    /// The order of the icon, lower order is shown first.
    pub order: i32,
    /// The export name of the icon component, e.g. 'ExampleIcon'.
    pub export: &'static str,
}

/// A configuration tab on the portal settings page.
/// 
/// The tab will not be switched by the plugin manifest.
#[derive(Serialize)]
pub struct ConfigTab {
    /// Plugin name. The frontend will load the tab component from this name.
    pub plugin: &'static str,
    /// The tab title.
    pub title: &'static str,
    /// The order of the tab, lower order is shown first.
    pub order: i32,
    /// Show 'enable' switch on the top of the tab.
    pub toggle: bool,
    /// How the tab renders its content.
    pub content: ConfigTabContent,
}

/// How a configuration tab renders its content.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigTabContent {
    /// A list of configuration fields.
    Fields(&'static [ConfigField]),
    /// A react component in the plugin, e.g. 'ExampleTab'.
    Component { export: &'static str },
}

/// A single configuration input in a tab.
#[derive(Serialize)]
pub struct ConfigField {
    /// The key of the configuration field, e.g. 'example_field'.
    pub key: &'static str,
    /// The label of the configuration field, e.g. 'Example Field'.
    pub label: &'static str,
    /// Configuration field type.
    pub kind: ConfigFieldKind,
    /// The default value of the configuration field.
    pub default: &'static str,
    /// Options. Only for select and tags field types. Each option is a tuple of (value, label).
    pub options: &'static [(&'static str, &'static str)],
}

/// The input widget used by a configuration field.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldKind {
    /// A `<Input />`. See [antd Input](https://ant.design/components/input).
    Text,
    /// A `<Input.TextArea />`. See [antd Input](https://gitlab.ea.com/eci/test-infra-tool/cost-insight).
    Multiline,
    /// A `<Switch />`. See [antd Switch](https://ant.design/components/switch).
    Boolean,
    /// A `<Select />`. See [antd Select](https://ant.design/components/select).
    Select,
    /// A `<Select mode="tags" />`. See [antd Select](https://ant.design/components/select#select-demo-tags).
    Tags,
    /// A `<Input.TextArea />`. See [antd Input](https://gitlab.ea.com/eci/test-infra-tool/cost-insight).
    Json,
}

#[derive(Serialize)]
struct Manifest {
    bootstraps: Vec<&'static Bootstrap>,
    pages: Vec<&'static Page>,
    icons: Vec<&'static Icon>,
    tabs: Vec<&'static ConfigTab>,
}

/// Configuration tabs contributed by plugins.
#[distributed_slice]
pub static PORTAL_CONFIG_TABS: [ConfigTab];
/// Pages contributed by plugins and shown when the plugin is enabled.
#[distributed_slice]
pub static PORTAL_PAGES: [Page];
/// Topbar icons contributed by plugins.
#[distributed_slice]
pub static PORTAL_ICONS: [Icon];
/// Plugin scripts loaded before the shell renders.
#[distributed_slice]
pub static PORTAL_BOOTSTRAPS: [Bootstrap];
/// Pages always shown, regardless of which plugins are enabled.
#[distributed_slice]
pub static PORTAL_GLOBAL_PAGES: [Page];
/// Topbar icons always shown, regardless of which plugins are enabled.
#[distributed_slice]
pub static PORTAL_GLOBAL_ICONS: [Icon];

async fn manifest() -> Json<Manifest> {
    let configuration = srvpro::configuration::get();
    let enabled = &configuration.enable_plugins;
    let bootstraps = PORTAL_BOOTSTRAPS.iter().filter(|bootstrap| enabled.contains(bootstrap.plugin)).collect();
    let pages = PORTAL_GLOBAL_PAGES.iter().chain(PORTAL_PAGES.iter().filter(|page| enabled.contains(page.plugin))).collect();
    let mut icons = PORTAL_GLOBAL_ICONS.iter().chain(PORTAL_ICONS.iter().filter(|icon| enabled.contains(icon.plugin))).collect::<Vec<_>>();
    icons.sort_by_key(|icon| icon.order);
    let mut tabs = PORTAL_CONFIG_TABS.iter().collect::<Vec<_>>();
    tabs.sort_by_key(|tab| tab.order);
    Json(Manifest { bootstraps, pages, icons, tabs })
}

#[cfg(feature = "embedded-http")]
mod embedded {
    use std::sync::LazyLock;

    use axum::body::Body;
    use axum::http::HeaderMap;
    use axum::http::Method;
    use axum::http::StatusCode;
    use axum::http::Uri;
    use axum::http::header;
    use axum::response::IntoResponse;
    use axum::response::Response;
    use http_body_util::BodyExt;
    use web_static_pack::common::pack::PackArchived;
    use web_static_pack::loader::load;
    use web_static_pack::responder::Responder;

    use super::Configuration;

    #[cfg(feature = "embedded-portal")]
    #[distributed_slice(PORTAL_PACKS)]
    static PACK: EmbeddedPack = EmbeddedPack {
        name: module_path!(),
        order: 0,
        bytes: include_bytes_aligned::include_bytes_aligned!(16, concat!(env!("CARGO_MANIFEST_DIR"), "/srvpro-portal.pack"))
    };


    static RESPONDERS: LazyLock<Vec<Responder<'static, PackArchived>>> = LazyLock::new(|| {
        let mut packs = PORTAL_PACKS.iter().collect::<Vec<_>>();
        packs.sort_by_key(|pack| pack.order);
        packs.into_iter().map(|pack| Responder::new(unsafe { load(pack.bytes) }.expect("portal pack is malformed"))).collect()
    });

    pub async fn fallback(method: Method, uri: Uri, headers: HeaderMap) -> Response {
        if let Some(response) = serve(&method, uri.path(), &headers).await { return response }
        if let Some(response) = static_index().await { return response }
        serve(&Method::GET, "/index.html", &headers).await.unwrap_or_else(|| StatusCode::NOT_FOUND.into_response())
    }

    async fn static_index() -> Option<Response> {
        let static_dir = srvpro::configuration::get_configuration::<Configuration>().map(|configuration| configuration.static_dir)?;
        if static_dir.is_empty() { return None }
        let index = tokio::fs::read(format!("{static_dir}/index.html")).await.ok()?;
        Some(([(header::CONTENT_TYPE, "text/html")], index).into_response())
    }

    async fn serve(method: &Method, path: &str, headers: &HeaderMap) -> Option<Response> {
        for responder in RESPONDERS.iter() {
            let response = responder.respond_flatten(method, path, headers);
            if response.status() == StatusCode::NOT_FOUND { continue }
            let (parts, body) = response.into_parts();
            return Some(Response::from_parts(parts, Body::from(body.collect().await.ok()?.to_bytes())))
        }
        None
    }

    /// A pack file embedded in the binary, holding frontend assets.
    pub struct EmbeddedPack {
        /// Name of the pack.
        pub name: &'static str,
        /// Order of the pack, lower order is served first.
        pub order: i32,
        /// The bytes of the pack file.
        pub bytes: &'static [u8],
    }

    /// Packs served in order, lowest first.
    #[distributed_slice]
    pub static PORTAL_PACKS: [EmbeddedPack];
}

#[cfg(feature = "embedded-http")]
pub use embedded::*;
