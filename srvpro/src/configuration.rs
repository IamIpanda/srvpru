//! Process-wide plugin configuration.
//!
//! The configuration is built from [`crate::message::Init`] at startup and replaced whenever
//! a plugin is enabled or disabled at runtime.

use std::sync::Arc;
use std::sync::LazyLock;

use arc_swap::ArcSwap;

use crate::message as srvpro;

/// Configuration key listing the plugins extra enabled at startup.
pub const ENABLE_PLUGINS_KEY: &str = "enable_plugins";
/// Configuration key listing the plugins kept disabled at startup.
pub const DISABLE_PLUGINS_KEY: &str = "disable_plugins";

/// The enabled plugins and the configuration values they own.
#[derive(Clone)]
pub struct Configuration {
    pub enable_plugins: hashbrown::HashSet<String>,
    pub configurations: anymap3::Map<dyn anymap3::CloneAny + Send + Sync>,
}

impl Configuration {
    /// An empty configuration with no plugin enabled.
    pub fn empty() -> Self {
        Self {
            enable_plugins: Default::default(),
            configurations: Default::default(),
        }
    }

    fn setup_plugin_configuration(&mut self, plugin_name: &str) {
        for (name, init_configuration) in crate::plugin::SRVPRO_CONFIGURATIONS {
            if plugin_name == *name { init_configuration(&mut self.configurations).ok(); }
        }
    }

    /// Enable a plugin and every plugin it depends on.
    pub fn enable_plugin(&mut self, plugin_name: &str) {
        log::debug!("Enable plugin {}", plugin_name);
        self.setup_plugin_configuration(plugin_name);
        if self.enable_plugins.insert(plugin_name.to_string()) {
            self.enable_plugin_dependencies(plugin_name);
        }
    }

    /// Enable a plugin with an explicit configuration value.
    pub fn enable_plugin_with_configuration<PluginConfiguration>(&mut self, plugin_name: &str, configuration: PluginConfiguration) where PluginConfiguration: Clone + Send + Sync + 'static {
        log::debug!("Enable plugin {}", plugin_name);
        self.configurations.insert(configuration);
        if self.enable_plugins.insert(plugin_name.to_string()) {
            self.enable_plugin_dependencies(plugin_name);
        }
    }

    fn enable_plugin_dependencies(&mut self, plugin_name: &str) {
        for (name, dependencies) in crate::plugin::SRVPRO_PLUGIN_DEPENDENCY {
            if plugin_name == *name {
                for dependency in *dependencies {
                    if self.enable_plugins.contains(*dependency) { continue }
                    self.enable_plugin(dependency);
                }
            }
        }
    }

    /// Disable a plugin without touching the plugins that depend on it.
    pub fn disable_plugin<PluginConfiguration: Clone + Send + Sync + 'static>(&mut self, plugin_name: &str) -> Option<PluginConfiguration> {
        self.enable_plugins.remove(plugin_name);
        self.configurations.remove::<PluginConfiguration>()
    }
}

/// Merge comma-separated plugin lists into a plugin name set.
pub fn calculate_plugin_lists(plugin_names: &mut hashbrown::HashSet<String>, enable_plugins: Option<&str>, disable_plugins: Option<&str>) {
    if let Some(list) = enable_plugins {
        plugin_names.extend(list.split(',').map(str::trim).filter(|plugin_name| !plugin_name.is_empty()).map(ToString::to_string));
    }
    if let Some(list) = disable_plugins {
        for plugin_name in list.split(',').map(str::trim).filter(|plugin_name| !plugin_name.is_empty()) {
            plugin_names.remove(plugin_name);
        }
    }
}

static CONFIGURATION: LazyLock<ArcSwap<Configuration>> = LazyLock::new(|| ArcSwap::from_pointee(Configuration::empty()));

/// The current configuration.
pub fn get() -> Arc<Configuration> {
    CONFIGURATION.load_full()
}

/// A clone of the configuration value owned by plugin `T`.
pub fn get_configuration<T: Clone + Send + Sync + 'static>() -> Option<T> {
    CONFIGURATION.load_full().configurations.get::<T>().cloned()
}

#[handler(srvpro::AssembleConfiguration)]
#[register_to(crate::SRVPRO_GLOBAL_HANDLERS as crate::GlobalHandler)]
async fn on_assemble_configuration(assemble_configuration: &srvpro::AssembleConfiguration) {
    CONFIGURATION.rcu(|configuration| {
        let mut configuration = (**configuration).clone();
        for plugin_name in &assemble_configuration.plugin_names {
            configuration.enable_plugin(plugin_name.as_ref());
        }
        configuration
    });
    for module_name in get().enable_plugins.iter() {
        crate::process(srvpro::PluginEnabled { module_name: module_name.clone() }.into_message()).await;
    }
}

/// Enable a plugin at runtime and notify the handlers.
pub async fn enable(plugin_name: &str) {
    CONFIGURATION.rcu(|current| {
        let mut next = (**current).clone();
        next.enable_plugin(plugin_name);
        Arc::new(next)
    });
    crate::process(srvpro::PluginEnabled { module_name: plugin_name.to_string() }.into_message()).await;
}

/// Enable a plugin with a configuration value at runtime and notify the handlers.
pub async fn enable_with_configuration<PluginConfiguration>(plugin_name: &str, configuration: PluginConfiguration) where PluginConfiguration: Clone + Send + Sync + 'static {
    CONFIGURATION.rcu(|current| {
        let mut next = (**current).clone();
        next.enable_plugin_with_configuration(plugin_name, configuration.clone());
        Arc::new(next)
    });
    crate::process(srvpro::PluginEnabled { module_name: plugin_name.to_string() }.into_message()).await;
}

/// Disable a plugin at runtime and notify the handlers.
pub async fn disable(plugin_name: &str) {
    CONFIGURATION.rcu(|current| {
        let mut next = (**current).clone();
        next.disable_plugin::<()>(plugin_name);
        Arc::new(next)
    });
    crate::process(srvpro::PluginDisabled { module_name: plugin_name.to_string() }.into_message()).await;
}
