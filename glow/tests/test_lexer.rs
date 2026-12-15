use glow::lexer::Lexer;
use glow::token::{TokenKind::*,Token};
use glow::error::Pos;

#[test]
fn test_empty(){
    let lexer = Lexer::new("");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(1, v.len());
    assert_eq!(Token{kind: Eof, pos: Pos{line: 1, col: 1}}, v[0]);
}

#[test]
fn test_one_char(){
    let lexer = Lexer::new("%");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: Percent, pos: Pos{line: 1, col: 1}}, v[0]);

}

#[test]
fn test_color(){
    let lexer = Lexer::new("#FF8000");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: ColorLit(255, 128, 0), pos: Pos{line: 1, col: 1}}, v[0]);
}

#[test]
fn test_int(){
    let lexer = Lexer::new("128");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: Int(128), pos: Pos{line: 1, col: 1}}, v[0]);
}

#[test]
fn test_word(){
    let lexer = Lexer::new("set");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: Set, pos: Pos{line: 1, col: 1}}, v[0]);

    
}

#[test]
fn test_comms(){
    let lexer = Lexer::new("//comms\nrepeat");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: Repeat, pos: Pos{line: 2, col: 1}}, v[0]);
}

#[test]
fn test_ws(){
    let lexer = Lexer::new("   leds");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(2, v.len());
    assert_eq!(Token{kind: Leds, pos: Pos{line: 1, col: 4}}, v[0])
}

#[test]
fn test_complex(){
    let lexer = Lexer::new("leds 10;\ncolor #FFFFFF");
    let res = lexer.tokenize();
    assert!(res.is_ok());
    let v = res.unwrap();
    assert_eq!(6, v.len());
    let exp_v = vec![Token{kind: Leds, pos: Pos{line:1,col:1}},
                                 Token{kind: Int(10), pos: Pos{line:1, col: 6}},
                                 Token{kind: Semi, pos: Pos{line:1, col:8}},
                                 Token{kind: Color, pos: Pos{line: 2, col: 1}},
                                 Token{kind:ColorLit(255, 255, 255), pos: Pos{line:2, col: 7}},
                                 Token{kind:Eof, pos: Pos{line:2, col:14}}];
    
    assert_eq!(exp_v, v);
}