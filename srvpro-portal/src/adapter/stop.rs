use crate::plugin::portal::Icon;

#[distributed_slice(crate::plugin::portal::PORTAL_GLOBAL_ICONS)]
static ICON: Icon = Icon { plugin: srvpro::plugin::stop::NAME, order: 3, export: "Stop" };
