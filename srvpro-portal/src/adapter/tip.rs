use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: srvpro::plugin::tip::NAME,
    title: "小贴士",
    order: 21,
    toggle: true,
    content: ConfigTabContent::Component { export: "Tip" },
};
