use crate::plugin::portal::Icon;

#[distributed_slice(crate::plugin::portal::PORTAL_ICONS)]
static ICON: Icon = Icon { plugin: "srvpro_api::plugin::shout", order: 1, export: "Shout" };
