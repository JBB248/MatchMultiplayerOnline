use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct GameState
{
    pub id:String,
    pub players:Vec<Player>,

    pub deck:Vec<Card>,
    pub board:Vec<Card>,

    pub round:u32,
    pub gameover:bool
}

#[derive(Serialize, Clone)]
pub struct Player
{
    pub id:String,
    pub name:String,
    pub score:u32
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card
{
    pub id:u8, // Maybe?

    pub number:u8,
    pub color:Color,
    pub shape:Shape,
    pub shading:Shading
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color
{
    Color1,
    Color2,
    Color3
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape
{
    Shape1,
    Shape2,
    Shape3
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shading
{
    Shading1,
    Shading2,
    Shading3
}
