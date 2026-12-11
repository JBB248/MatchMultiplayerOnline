use serde::{Deserialize, Serialize};

#[Derive(Serialize, Deserialize)]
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

pub fn processAction(state:&mut GameState, playerID:&String, action:PlayerAction) -> Result<(), String>
{
    ok(());
}