use crate::error::{GlowErr, Pos};
use crate::token::{Token, TokenKind};
use crate::ast::*;


#[derive(Debug)]
pub struct Parser{
    tokens: Vec<Token>,
    i: usize,
    pos: Pos
}

impl Parser{
    pub fn new(tokens: Vec<Token>) -> Self{
        Parser{tokens, i: 0, pos: Pos{line: 1, col: 1}}
    }

    fn peek(&self) -> Token{
        self.tokens[self.i]
    }
    fn advance(&mut self) -> Token{
        let opt = self.peek();
        if opt.kind != TokenKind::Eof{
            self.i += 1;
            self.pos = opt.pos;
        }
        opt
    }
    fn expect(&mut self, kind: TokenKind, msg: &str) -> Result<Token, GlowErr>{
        let token = self.advance();
        if token.kind != kind{
            return Err(GlowErr::Parse { pos: token.pos, msg: String::from(msg)});
        }
        else {
            return Ok(token);
        }
       
    }

    pub fn program(mut self) -> Result<Program, GlowErr>{
        let t = self.expect(TokenKind::Leds, "Program must start with leds!")?;
        let leds_pos = t.pos;
        let leds = match self.advance().kind{
            TokenKind::Int(v) => v,
            other => return Err(GlowErr::Parse { pos: leds_pos, msg: format!("Invalid token: {}, int expected!", other)})

        };
        let mut stmts = Vec::new();
        self.expect(TokenKind::Semi, "; expected")?;
        while self.peek().kind != TokenKind::Eof{
             let statement = self.statement()?;
             stmts.push(statement);
        } 
        Ok(Program { leds, leds_pos, body: stmts })
    }

    fn statement(&mut self) -> Result<Stmt, GlowErr>{
        let tok = self.advance();
        let kind = match tok.kind{
            TokenKind::Set => self.set()?,
            _ => return Err(GlowErr::Parse { pos: tok.pos, msg: format!("Not a command: {}!", tok.kind) })
        };
        self.expect(TokenKind::Semi, "; expected at the end of  statement")?;
        Ok(Stmt { pos: tok.pos, kind })
    }


    fn set(&mut self) -> Result<StmtKind, GlowErr>{
        let target = self.target()?;
        let t = self.advance();
        match t.kind{
            TokenKind::Color => self.set_color(target),
            TokenKind::Brightness => self.set_brightness(target),
            TokenKind::Eof => Err(GlowErr::Parse { pos: t.pos, msg: "Unexpected end of file".to_string() }),
            other => Err(GlowErr::Parse { pos:  t.pos, msg: format!("Invalid target: {}", other) })
        }
    }

    fn target(&mut self) -> Result<Target, GlowErr>{
        let t = self.advance();
        match t.kind{
            TokenKind::All => Ok(Target::All),
            TokenKind::Int(v) => Ok(Target::Led(v)),
            TokenKind::Eof => Err(GlowErr::Parse { pos: t.pos, msg: "Unexpected end of file".to_string() }),
            other => Err(GlowErr::Parse { pos:  t.pos, msg: format!("Invalid target: {}", other) })
        }
    }

    fn set_color(&mut self, target: Target) -> Result<StmtKind, GlowErr>{
        let color = self.advance();
        let rgb = match color.kind{
            TokenKind::ColorLit(r,g ,b ) => Rgb(r,g,b),
            TokenKind::Eof => return Err(GlowErr::Parse { pos: color.pos, msg: "Unexpected end of file".to_string() }),
            other => return Err(GlowErr::Parse { pos: color.pos, msg: format!("Invalid expression: {}!, Color expected", other) })
        };
        let kind = StmtKind::SetColor { target, color: rgb };
        Ok(kind)
    }
    fn set_brightness(&mut self, target: Target) -> Result<StmtKind, GlowErr>{
        let token = self.advance();
        let value = match token.kind{
            TokenKind::Int(v) => v,
            TokenKind::Eof => return Err(GlowErr::Parse { pos: token.pos, msg: "Unexpected end of file".to_string() }),
            other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Invalid expression: {}!, Color expected", other) })
        };
        let kind = StmtKind::SetBrightness { target, value };
        Ok(kind)
    }

    
    
}
