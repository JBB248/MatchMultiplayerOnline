use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct GameState
{
    pub id:String,
    pub players:Vec<Player>,
    pub round:u32,
    pub gameOver:bool
}

#[derive(Serialize, Clone)]
pub struct Player
{
    pub id:String,
    pub name:String,
    pub score:u32
}