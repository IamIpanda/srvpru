use crate::plugin::portal::ConfigField;
use crate::plugin::portal::ConfigFieldKind;
use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: srvpro::plugin::side_timeout::NAME,
    title: "换备超时",
    order: 41,
    toggle: true,
    content: ConfigTabContent::Fields(&[
        ConfigField { key: "side_timeout_side_timeout", label: "超时（分钟）", kind: ConfigFieldKind::Text, default: "3", options: &[] },
    ]),
};
