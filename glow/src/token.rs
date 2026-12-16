use crate::error::Pos;


#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TokenKind{
    //keywords
    Leds, Set, On, Off, Wait, Repeat, All, Color, Brightness, Ms, S,
    // literals
    Int(u64),
    ColorLit(u8,u8,u8),
    Percent, Semi, LBrace, RBrace,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub struct Token{
    pub kind: TokenKind,
    pub pos: Pos
}