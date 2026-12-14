use crate::game::state::GameState;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag="type", content="data")]
pub enum PlayerAction
{
    SelectCard,
    UnselectCard,
    SubmitSet {
        answer:String
    },

    Ready,
    LeaveGame
}

pub fn process_action(state:&mut GameState, player_id:&String, action:PlayerAction) -> Result<(), String>
{
    return Ok(());
}