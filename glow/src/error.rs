use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos{
    pub line: usize,
    pub col: usize
}


#[derive(Debug, Clone, PartialEq)]
pub enum GlowErr{
    Lex{pos: Pos, msg: &'static str},
    Parse{pos: Pos, msg: String},
    Semantic{pos: Pos, msg: String},
    Device(String)
}

impl Display for GlowErr{
    
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use GlowErr::*;
        match self{
          Lex{pos,msg} => write!(f, "Lexical error!: {}, {}:{}", msg, pos.line, pos.col),
          Parse{pos,msg} => write!(f, "Parsing error!: {}, {}:{}", msg, pos.line, pos.col),
          Semantic{pos,msg} => write!(f, "Semantic error!: {}, {}:{}", msg, pos.line, pos.col),
          Device(msg) => write!(f, "Device errro!: {}", msg)
        }
    }
}