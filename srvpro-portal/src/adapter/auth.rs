use crate::plugin::portal::Bootstrap;
use crate::plugin::portal::Page;

#[distributed_slice(crate::plugin::portal::PORTAL_PAGES)]
static PAGE: Page = Page { plugin: "srvpro_api::auth", route: "/login", export: "Login", topbar: false };

#[distributed_slice(crate::plugin::portal::PORTAL_BOOTSTRAPS)]
static BOOTSTRAP: Bootstrap = Bootstrap { plugin: "srvpro_api::auth" };
