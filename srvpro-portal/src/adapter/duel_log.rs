use crate::plugin::portal::Page;

#[distributed_slice(crate::plugin::portal::PORTAL_PAGES)]
static PAGE: Page = Page { plugin: "srvpro_api::plugin::duel_log", route: "", export: "DuelLog", topbar: false };
