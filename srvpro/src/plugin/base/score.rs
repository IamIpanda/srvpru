//! Record the winner of every duel.

use ygopro_data::constants::CorePlayer;
use ygopro_data::constants::DuelStage;
use ygopro_data::constants::Netplayer;
use ygopro_data::message::gm;
use ygopro_derive::Attachment;
use ygopro_derive::handler;
use ygopro_derive::register_to;

use crate::message as srvpro;
use crate::mode::TagFlag;
use crate::mode::opponent;
use crate::plugin::base::first_attack::FirstAttack;
use crate::plugin::base::position::Host;
use crate::plugin::base::stage::Stage;
use crate::plugin::register_dependencies;
use crate::room::GM_HANDLERS;
use crate::room::GameMessageHandler;
use crate::room::SRVPRO_HANDLERS;
use crate::room::SrvproMessageHandler;

/// Name for activitating this module in the plugin system.
pub static NAME: &'static str = module_path!();

register_dependencies!(
    crate::plugin::base::position::NAME,
    crate::plugin::base::first_attack::NAME,
    crate::plugin::base::stage::NAME
);

#[derive(Attachment)]
pub struct Score {
    pub winners: Vec<Option<Netplayer>>,
    pub dropped: Option<Netplayer>,
}

#[handler(srvpro::ClientLeave, priority = 250)]
#[register_to(SRVPRO_HANDLERS as SrvproMessageHandler)]
fn on_client_leave(client_leave: &mut srvpro::ClientLeave, stage: &mut Stage, score: &mut Score) {
    if stage.stage == DuelStage::Begin || stage.stage == DuelStage::End { return }
    score.dropped = Some(Netplayer::Player(client_leave.position as u8));
}

#[handler(gm::Win)]
#[register_to(GM_HANDLERS as GameMessageHandler)]
fn on_win(_: Host, score: &mut Score, first_attack: &mut FirstAttack, tag: TagFlag, win: &gm::Win) {
    let Some(first_attacker) = first_attack.first_attack.last() else { return };
    let winner = if win.winner == CorePlayer::FirstAttackPlayer {
        Some(*first_attacker)
    } else if win.winner == CorePlayer::None {
        None
    } else {
        Some(opponent(tag.0, *first_attacker))
    };
    score.winners.push(winner);
}
