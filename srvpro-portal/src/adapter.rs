#[cfg(feature = "embedded-adapter")]
#[distributed_slice(crate::plugin::portal::PORTAL_PACKS)]
static PACK: crate::plugin::portal::EmbeddedPack = crate::plugin::portal::EmbeddedPack {
    name: module_path!(),
    order: 10,
    bytes: include_bytes_aligned::include_bytes_aligned!(16, concat!(env!("CARGO_MANIFEST_DIR"), "/srvpro-portal-adapter.pack"))
};

mod auth;
mod bad_words;
mod core;
mod death;
mod deck_report;
mod dialogues;
mod duel_log;
mod field;
mod random_match;
mod reconnect;
mod report;
pub mod roomlist;
mod shout;
mod side_timeout;
mod stop;
mod tip;
mod user;
mod welcome;
