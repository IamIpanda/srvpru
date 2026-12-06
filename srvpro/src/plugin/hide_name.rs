//! Hide player names during the duel.

use std::str::FromStr;

use hashbrown::HashMap;
use ygopro_data::constants::DuelStage;
use ygopro_data::constants::Netplayer;
use ygopro_data::message::stoc;
use ygopro_derive::Attachment;
use ygopro_derive::Configuration;
use ygopro_derive::handler;
use ygopro_derive::register_to;

use crate::plugin::base::stage::Stage;
use crate::plugin::register_dependencies;
use crate::room::Player;
use crate::room::Room;
use crate::room::STOC_HANDLERS;
use crate::room::ServerToClientHandler;

/// Name for activitating this module in the plugin system.
pub static NAME: &'static str = module_path!();

register_dependencies!(
    crate::plugin::base::stage::NAME
);

#[derive(Clone, Default, Configuration)]
#[config(sync)]
pub struct Configuration {
    /// Whether and how other players' names are hidden during the duel start stage.
    pub mode: HideNameMode,
}

/// Whether other players' names are hidden during the duel start stage.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum HideNameMode {
    /// Names stay visible.
    #[default]
    Disabled,
    /// Names are hidden until the duel starts.
    Start,
    /// Names stay hidden.
    Always,
}

impl FromStr for HideNameMode {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "start" => HideNameMode::Start,
            "always" => HideNameMode::Always,
            _ => HideNameMode::Disabled,
        })
    }
}

impl Configuration {
    fn should_mask(&self, index: usize, pos: Netplayer, stage: &Stage) -> bool {
        if self.mode == HideNameMode::Disabled { return false }
        if stage.stage != DuelStage::Begin { return false }
        let pos = u8::from(pos);
        if pos >= 4 { return false }
        if pos as usize == index { return false }
        true
    }
}

#[derive(Attachment)]
pub struct HideNameState {
    names: HashMap<u8, String>,
    revealed: bool,
}

#[handler(stoc::HsPlayerEnter)]
#[register_to(STOC_HANDLERS as ServerToClientHandler)]
fn on_hs_player_enter(index: usize, player_enter: &stoc::HsPlayerEnter, stage: &mut Stage, state: &mut HideNameState, configuration: Configuration) -> Option<stoc::HsPlayerEnter> {
    if let Netplayer::Player(pos) = player_enter.pos {
        state.names.insert(pos, player_enter.name.to_string());
    }
    masked_name(index, player_enter.pos, stage, configuration).map(|name| stoc::HsPlayerEnter { name: name.into(), pos: player_enter.pos })
}

pub fn masked_name(index: usize, pos: Netplayer, stage: &Stage, configuration: Configuration) -> Option<String> {
    configuration.should_mask(index, pos, stage).then(|| format!("Player {}", u8::from(pos) + 1))
}

pub fn may_masked_name(index: usize, pos: Netplayer, stage: &Stage, configuration: Configuration, player: &Player) -> String {
    masked_name(index, pos, stage, configuration).unwrap_or_else(|| player.states.get::<String>().cloned().unwrap_or_default())
}

#[handler(stoc::DuelStart)]
#[register_to(STOC_HANDLERS as ServerToClientHandler)]
fn on_duel_start(room: &mut Room, stage: &mut Stage, state: &mut HideNameState, configuration: Configuration) {
    stage.stage = DuelStage::Dueling;
    if state.revealed { return }
    state.revealed = true;
    if configuration.mode != HideNameMode::Start { return }
    for (pos, name) in &state.names {
        room.broadcast(stoc::HsPlayerEnter { name: name.clone().into(), pos: Netplayer::Player(*pos) }.into());
    }
}
