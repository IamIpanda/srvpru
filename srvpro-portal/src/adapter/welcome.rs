use crate::plugin::portal::ConfigField;
use crate::plugin::portal::ConfigFieldKind;
use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static CONFIG: ConfigTab = ConfigTab {
    plugin: srvpro::plugin::welcome::NAME,
    title: "欢迎语",
    order: 20,
    toggle: true,
    content: ConfigTabContent::Fields(&[
        ConfigField { key: "welcome_message", label: "内容", kind: ConfigFieldKind::Multiline, default: "欢迎来到srvpru服务器。\n如遇Bug请联系作者，感谢。", options: &[] },
    ]),
};
