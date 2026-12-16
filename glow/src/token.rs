use std::fmt::{Display};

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

impl Display for TokenKind{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use TokenKind::*;
        match self{
            Leds => write!(f, "leds"),      Brightness => write!(f, "brightness"),
            Set => write!(f, "set"),        Ms => write!(f, "ms"),
            On => write!(f, "on"),          S => write!(f, "s"),
            Off => write!(f, "off"),        Int(v) => write!(f,"int :{v}"),
            Wait => write!(f, "wait"),      ColorLit(r,g,b) => write!(f, "rgb: ({r}, {g}, {b}"),
            Repeat => write!(f, "repeat"),  Percent => write!(f, "%"),
            All => write!(f, "all"),        Semi => write!(f, ";"),
            Color => write!(f, "color"),    LBrace => write!(f, "{{"),
            RBrace => write!(f, "}}"),      Eof => write!(f, "end of file")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub struct Token{
    pub kind: TokenKind,
    pub pos: Pos
}