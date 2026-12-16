use crate::error::{GlowErr};
use crate::token::{Token, TokenKind};
use crate::ast::*;


#[derive(Debug)]
pub struct Parser{
    tokens: Vec<Token>,
    i: usize,
   
}

impl Parser{
    pub fn new(tokens: Vec<Token>) -> Self{
        Parser{tokens, i: 0}
    }

    fn peek(&self) -> Token{
        self.tokens[self.i]
    }
    fn advance(&mut self) -> Token{
        let opt = self.peek();
        if opt.kind != TokenKind::Eof{
            self.i += 1;
           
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
        let token = self.advance();
        let leds = match token.kind{
            TokenKind::Int(v) => v,
            other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Invalid token: {}, int expected!", other)})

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
            TokenKind::On => self.on()?,
            TokenKind::Off => self.off()?,
            TokenKind::Wait => self.wait()?,
            TokenKind::Repeat => self.repeat()?,
            other => return Err(GlowErr::Parse { pos: tok.pos, msg: format!("Not a command: {}!", other) })
        };

        if tok.kind != TokenKind::Repeat{
            self.expect(TokenKind::Semi, "; expected at the end of  statement")?;
        }
        Ok(Stmt { pos: tok.pos, kind })
    }

    fn wait(&mut self) -> Result<StmtKind, GlowErr>{
        let token = self.advance();
        let value = match token.kind{
            TokenKind::Int(v) => v,
            other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Unexpected value:{}! Int expected", other)})
        };
        let token = self.advance();
        let unit = match token.kind {
            TokenKind::Ms => TimeUnit::Ms,
            TokenKind::S => TimeUnit::S,
            other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Unexpected value:{}! Time unit expected", other)})
        };
        Ok(StmtKind::Wait { value, unit})
    }

    fn repeat(&mut self) -> Result<StmtKind, GlowErr>{
        let token = self.advance();
        let count = match token.kind{
                TokenKind::Int(v) => v,
                other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Invalid value: {}!, Int expected", other) })
        };

        let lbrace = self.expect(TokenKind::LBrace, "{ expected in repeat block")?;
        let mut body = Vec::new();

        loop{
            match self.peek().kind{
                TokenKind::RBrace => {self.advance(); break},
                TokenKind::Eof => return Err(GlowErr::Parse { pos: lbrace.pos, msg: "Unclosed repeat block, } expected!".to_string() }),
                _ => {
                    let statement = self.statement()?;
                    body.push(statement);
                }
            }
        }
        Ok(StmtKind::Repeat { count, body })
    }

    fn on(&mut self) -> Result<StmtKind, GlowErr>{
        let target = self.target()?;
        Ok(StmtKind::On(target))
    }

     fn off(&mut self) -> Result<StmtKind, GlowErr>{
        let target = self.target()?;
        Ok(StmtKind::Off(target))
    }

    fn set(&mut self) -> Result<StmtKind, GlowErr>{
        let target = self.target()?;
        let t = self.advance();
        match t.kind{
            TokenKind::Color => self.set_color(target),
            TokenKind::Brightness => self.set_brightness(target),
            other => Err(GlowErr::Parse { pos:  t.pos, msg: format!("Invalid target: {}", other) })
        }
    }

    fn target(&mut self) -> Result<Target, GlowErr>{
        let t = self.advance();
        match t.kind{
            TokenKind::All => Ok(Target::All),
            TokenKind::Int(v) => Ok(Target::Led(v)),
            other => Err(GlowErr::Parse { pos:  t.pos, msg: format!("Invalid target: {}", other) })
        }
    }

    fn set_color(&mut self, target: Target) -> Result<StmtKind, GlowErr>{
        let color = self.advance();
        let rgb = match color.kind{
            TokenKind::ColorLit(r,g ,b ) => Rgb(r,g,b),
            other => return Err(GlowErr::Parse { pos: color.pos, msg: format!("Invalid expression: {}!, Color expected", other) })
        };
        let kind = StmtKind::SetColor { target, color: rgb };
        Ok(kind)
    }
    fn set_brightness(&mut self, target: Target) -> Result<StmtKind, GlowErr>{
        let token = self.advance();
        let value = match token.kind{
            TokenKind::Int(v) => v,
            other => return Err(GlowErr::Parse { pos: token.pos, msg: format!("Invalid expression: {}!, Color expected", other) })
        };
        let kind = StmtKind::SetBrightness { target, value };

        let token = self.advance();
        if token.kind != TokenKind::Percent{
            return Err(GlowErr::Parse { pos: token.pos, msg: "% expected in set brightness".to_string() });
        }
        Ok(kind)
    }

  
    
    
}
