// rustc will discard the whole api cargo without that.
// check https://github.com/dtolnay/linkme/issues/31
#[cfg(feature = "api")]
extern crate srvpro_api;
#[cfg(feature = "portal")]
extern crate srvpro_portal;
#[cfg(feature = "embedded-windbot")]
extern crate srvpro_windbot;

#[tokio::main]
async fn main() {
    env_logger::init();
    if !srvpro::init().await {
        log::error!("A handler reported termination in Initialization event, so application dont starts.");
        std::process::exit(1);
    }
    tokio::signal::ctrl_c().await.ok();
}
