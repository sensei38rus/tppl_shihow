use crate::error::{GlowErr, Pos};
use crate::token::{Token, TokenKind};

#[derive(Debug)]
pub struct Parser{
    tokens: Vec<Token>,
    i: usize,
}

impl Parser{
    pub fn new(tokens: Vec<Token>) -> Self{
        Parser{tokens, i: 0}
    }

    fn peek(&self) -> Option<Token>{
        self.tokens.get(self.i).copied()
    }
    fn advance(&mut self) -> Option<Token>{
        let opt = self.peek();
        self.i += 1;
        opt
    }
    fn expect(&mut self, kind: TokenKind, msg: &str) -> Result<Token, GlowErr>{
        let opt = self.advance();
        match opt{
           Some(token) => {
                if token.kind != kind{
                    return Err(GlowErr::Parse { pos: token.pos, msg: String::from(msg)});
                }
                else {
                    return Ok(token);
                }
           }
           None => return  Err(GlowErr::Parse { pos: Pos{line: 0, col: 0}, msg: String::from(msg)})
        }
    }
    
}
