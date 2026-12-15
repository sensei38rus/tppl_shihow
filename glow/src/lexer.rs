use crate::error::{GlowErr,Pos};
use crate::token::{Token, TokenKind};
pub struct Lexer{
    chars: Vec<char>,
    i: usize,
    line: usize,
    col: usize,
}

impl Lexer{
    pub fn new(src: &str) -> Self{
        Self{chars: src.chars().collect(), i: 0, line: 1, col: 1}
    }

    fn peek(&self) -> Option<char>{
        self.chars.get(self.i).copied()
    }
    fn next(&mut self) -> Option<char>{
        let c = self.peek()?;
        self.i += 1;
        if c == '\n'{
            self.line += 1;
            self.col = 1;
        }
        else{
            self.col += 1;
        }
        Some(c)
    }
    fn pos(&self) -> Pos{
        Pos{line: self.line, col: self.col}
    }
    fn skip_ws_and_comments(&mut self){

        while let Some(c) = self.peek(){
            if !c.is_whitespace(){
                break;
            }
            self.next();
        } 
        let c = match self.peek(){Some(c) => c, None => return};
        if c == '/' || self.chars.get(self.i+1).copied().unwrap_or_default() == '/'{
            while let Some(ch) = self.next(){
                if ch == '\n'{
                    break;
                }
                
            }
        }
        
        
    }
    fn lex_color(&mut self, pos: Pos) -> Result<TokenKind, GlowErr>{
        self.next();
        let mut color:[u8; 3] =  [0;3];
        for i in 0..3{
            let first = match self.next(){
                Some(c) => c,
                None =>  return Err(GlowErr::Lex { pos, msg: "Invalid color: end of file" })
            };
            let second = match  self.next(){
                Some(c) => c,
                None =>  return Err(GlowErr::Lex { pos, msg: "Invalid color: end of file" })
            };
            let hex = first.to_string() + &second.to_string();
            let dec = match u32::from_str_radix(&hex, 16){
                Ok(v) => v,
                Err(_) => return Err(GlowErr::Lex { pos, msg: "Invalid color: invalid numbers"})
            };
            color[i as usize] = dec as u8;
            

        }
        Ok(TokenKind::ColorLit(color[0], color[1], color[2]))

    }
    fn lex_int(&mut self, pos: Pos) -> Result<TokenKind, GlowErr>{
        let mut num_str = String::new();
        while let Some(c) = self.peek(){
            if !c.is_ascii_digit(){
                break;
            }
            self.next();
            num_str.push(c);
        }
        let num: u64 = match num_str.parse(){
            Ok(v) => v,
            Err(_) => return Err(GlowErr::Lex { pos, msg: "Invalid number" })
        }; 
        Ok(TokenKind::Int(num))

    }
    fn lex_word(&mut self, pos: Pos) -> Result<TokenKind, GlowErr>{
        use crate::token::TokenKind::*;

        let mut word = String::new();
        while let Some(c) = self.peek(){
            if !c.is_ascii_alphabetic(){
                break;
            }
            self.next();
            word.push(c);
        }
        let kind = match word.as_str(){
            "leds" => Leds,
            "set" => Set,
            "on" => On,
            "off" => Off,
            "wait" => Wait,
            "repeat" => Repeat,
            "all" => All,
            "color" => Color,
            "brightness" => Brightness,
            "ms" => Ms,
            "s" => S,
            _other => return Err(GlowErr::Lex { pos, msg: "Unexcepted word" })
        };
        Ok(kind)

        
    }
    pub fn tokenize(mut self) -> Result<Vec<Token>,GlowErr>{
        let mut out = Vec::new();
        loop{
            self.skip_ws_and_comments();
            let pos = self.pos();
            let Some(c) = self.peek() else{
                out.push(Token{kind: TokenKind::Eof, pos});
                return Ok(out);
            };
            let kind = match c{
                ';' => {self.next(); TokenKind::Semi},
                '{' => {self.next(); TokenKind::LBrace},
                '}' => {self.next(); TokenKind::RBrace},
                '%' => {self.next(); TokenKind::Percent},
                '#' => self.lex_color(pos)?,
                c if c.is_ascii_digit() => self.lex_int(pos)?,
                c if c.is_ascii_alphabetic() => self.lex_word(pos)?,
                _other => return  Err(GlowErr::Lex { pos, msg: "Unexcepted symbol" })
            };
            out.push(Token { kind, pos });

            
        }
    }
}