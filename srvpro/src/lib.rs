#![doc = include_str!("../README.md")]

pub mod configuration;
pub mod managers;
pub mod message;
pub mod mode;
pub mod plugin;
pub mod room;
pub mod server;
pub mod windbot;

#[macro_use]
extern crate linkme;
#[macro_use]
extern crate ygopro_derive;

use std::sync::LazyLock;

use ygopro_handler::Bundle;
use ygopro_handler::MessageKey;
use ygopro_handler::Processor;
use ygopro_handler::TowerHandler;
pub use ygopro_handler::extract::Response;
use message as srvpro;

/// The handler chain processing [`message::Message`] at the process level.
pub type GlobalHandler = TowerHandler<srvpro::Message, (), Response<srvpro::Message>>;
type Handler = GlobalHandler;

/// Handlers of the process-wide event loop, collected at link time.
#[distributed_slice]
pub static SRVPRO_GLOBAL_HANDLERS: [fn() -> (u8, GlobalHandler)];

static GLOBAL_PROCESSOR: LazyLock<Processor<u8, srvpro::Message, (), Response<srvpro::Message>, GlobalHandler>> = LazyLock::new(|| {
    Processor::new_with_groups(&SRVPRO_GLOBAL_HANDLERS, &hashbrown::HashSet::new(), |handler| handler.module_name, |key| *key == 0)
});

/// Dispatch one global event through [`SRVPRO_GLOBAL_HANDLERS`].
pub async fn process(event: srvpro::Message) -> Bundle<srvpro::Message, (), Response<srvpro::Message>> {
    let key = event.message_key();
    GLOBAL_PROCESSOR.process_bundle(Bundle::new(event, (), Response::Continue), key).await
}

/// Sends the [`message::Init`] signal.
pub async fn init() -> bool {
    let bundle = process(message::Init::default().into_message()).await;
    !matches!(bundle.response, Response::Terminate)
}


#[handler(srvpro::Init, priority = 10)]
#[register_to(SRVPRO_GLOBAL_HANDLERS)]
async fn on_init_load_config_source(init: &mut srvpro::Init) -> bool {
    process(srvpro::LoadSettings.into()).await;
    if let srvpro::Message::DecidePluginList(decide_plugin_list) = process(srvpro::DecidePluginList { enable_plugins: init.enable_plugins.clone() }.into()).await.request {
        init.enable_plugins = decide_plugin_list.enable_plugins;
        false
    } else {
        log::error!("cannot decide plugin list");
        true
    }
}


#[handler(srvpro::Init, priority = 20)]
#[register_to(SRVPRO_GLOBAL_HANDLERS)]
fn on_init_ygopro() {
    ygopro::init();
}

#[handler(srvpro::Init)]
#[register_to(SRVPRO_GLOBAL_HANDLERS)]
async fn on_init_assemble_configuration(init: &mut srvpro::Init) {
    process(srvpro::AssembleConfiguration { plugin_names: init.enable_plugins.clone() }.into()).await;
}
