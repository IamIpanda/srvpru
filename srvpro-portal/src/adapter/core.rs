use crate::adapter::roomlist::RoomAction;
use crate::plugin::portal::ConfigField;
use crate::plugin::portal::ConfigFieldKind;
use crate::plugin::portal::ConfigTab;
use crate::plugin::portal::ConfigTabContent;
use crate::plugin::portal::Icon;
use crate::plugin::portal::Page;

#[distributed_slice(crate::plugin::portal::PORTAL_CONFIG_TABS)]
static GENERAL_TAB: ConfigTab = ConfigTab {
    plugin: "srvpro::core",
    title: "通用",
    order: 0,
    toggle: false,
    content: ConfigTabContent::Fields(&[
        ConfigField { key: "api_name", label: "服务器名称", kind: ConfigFieldKind::Text, default: "Srvpru Server", options: &[] },
        ConfigField { key: "auth_token_ttl_days", label: "登录有效期（天）", kind: ConfigFieldKind::Text, default: "180", options: &[] },
        ConfigField { key: "api_port", label: "HTTP 端口", kind: ConfigFieldKind::Text, default: "7922", options: &[] },
        ConfigField { key: "server_port", label: "ygopro 端口", kind: ConfigFieldKind::Text, default: "7911", options: &[] },
    ]),
};

#[distributed_slice(crate::plugin::portal::PORTAL_PAGES)]
static PAGE: Page = Page { plugin: "srvpro::core", route: "/", export: "Playground", topbar: true };

#[distributed_slice(crate::plugin::portal::PORTAL_ICONS)]
static RELOAD: Icon = Icon { plugin: "srvpro::core", order: 100, export: "Reload" };

#[distributed_slice(crate::adapter::roomlist::ROOM_ACTIONS)]
static TERMINATE: RoomAction = RoomAction { plugin: "srvpro::core", order: 20, export: "Terminate" };
