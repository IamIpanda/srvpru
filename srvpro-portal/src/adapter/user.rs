use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: "srvpro_api::plugin::user",
    title: "用户",
    order: 10,
    toggle: false,
    content: ConfigTabContent::Component { export: "Users" },
};
