use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: srvpro::plugin::bad_words::NAME,
    title: "屏蔽词",
    order: 23,
    toggle: true,
    content: ConfigTabContent::Component { export: "BadWords" },
};
