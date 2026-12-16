use crate::error::Pos;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target { All, Led(u64) }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeUnit { Ms, S }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    SetColor { target: Target, color: Rgb },
    SetBrightness { target: Target, value: u64 }, // u64, чтобы 150 дошло до семантики
    On(Target),
    Off(Target),
    Wait { value: u64, unit: TimeUnit },
    Repeat { count: u64, body: Vec<Stmt> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt { pub pos: Pos, pub kind: StmtKind }

#[derive(Debug, Clone, PartialEq)]
pub struct Program { pub leds: u64, pub leds_pos: Pos, pub body: Vec<Stmt> }