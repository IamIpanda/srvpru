use crate::plugin::portal::ConfigField;
use crate::plugin::portal::ConfigFieldKind;
use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: srvpro::plugin::dialogues::NAME,
    title: "登场台词",
    order: 22,
    toggle: true,
    content: ConfigTabContent::Fields(&[
        ConfigField { key: "dialogues_dialogues", label: "台词", kind: ConfigFieldKind::Json, default: "{}", options: &[] },
    ]),
};
