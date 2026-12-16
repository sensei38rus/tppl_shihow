use glow::lexer::Lexer;
use glow::token::{TokenKind, TokenKind::*, Token};
use glow::error::{GlowErr, Pos};

fn lex(src: &str) -> Result<Vec<Token>, GlowErr> {
    Lexer::new(src).tokenize()
}

fn lex_ok(src: &str) -> Vec<Token> {
    match lex(src) {
        Ok(v) => v,
        Err(e) => panic!("ожидался успех для {:?}, получено {:?}", src, e),
    }
}

fn kinds(src: &str) -> Vec<TokenKind> {
    let mut v: Vec<TokenKind> = lex_ok(src).into_iter().map(|t| t.kind).collect();
    assert_eq!(v.pop(), Some(Eof), "последним должен быть Eof для {:?}", src);
    v
}

fn lex_err_pos(src: &str) -> Pos {
    match lex(src) {
        Err(GlowErr::Lex { pos, .. }) => pos,
        other => panic!("ожидалась Lex-ошибка для {:?}, получено {:?}", src, other),
    }
}

fn p(line: usize, col: usize) -> Pos { Pos { line, col } }


#[test]
fn test_all_keywords() {
    assert_eq!(
        kinds("leds set on off wait repeat all color brightness ms s"),
        vec![Leds, Set, On, Off, Wait, Repeat, All, Color, Brightness, Ms, S]
    );
}

#[test]
fn test_all_punctuation() {
    assert_eq!(kinds("; { } %"), vec![Semi, LBrace, RBrace, Percent]);
}

#[test]
fn test_punctuation_without_spaces() {
    assert_eq!(kinds(";{}%"), vec![Semi, LBrace, RBrace, Percent]);
}

#[test]
fn test_time_without_space() {
    let v = lex_ok("500ms");
    assert_eq!(
        v,
        vec![
            Token { kind: Int(500), pos: p(1, 1) },
            Token { kind: Ms, pos: p(1, 4) },
            Token { kind: Eof, pos: p(1, 6) },
        ]
    );
}

#[test]
fn test_time_with_space() {
    let v = lex_ok("500 ms");
    assert_eq!(
        v,
        vec![
            Token { kind: Int(500), pos: p(1, 1) },
            Token { kind: Ms, pos: p(1, 5) },
            Token { kind: Eof, pos: p(1, 7) },
        ]
    );
}

#[test]
fn test_seconds_unit() {
    assert_eq!(kinds("1s;"), vec![Int(1), S, Semi]);
}

#[test]
fn test_set_color_statement() {
    assert_eq!(
        kinds("set 0 color #FF0000;"),
        vec![Set, Int(0), Color, ColorLit(255, 0, 0), Semi]
    );
}

#[test]
fn test_set_brightness_statement() {
    assert_eq!(
        kinds("set all brightness 50%;"),
        vec![Set, All, Brightness, Int(50), Percent, Semi]
    );
}

#[test]
fn test_repeat_block_tokens() {
    assert_eq!(
        kinds("repeat 3 { on all; }"),
        vec![Repeat, Int(3), LBrace, On, All, Semi, RBrace]
    );
}

#[test]
fn test_color_is_case_insensitive_and_edge_values() {
    assert_eq!(kinds("#ff00aa"), vec![ColorLit(255, 0, 170)]);
    assert_eq!(kinds("#aBcDeF"), kinds("#ABCDEF"));
    assert_eq!(kinds("#000000"), vec![ColorLit(0, 0, 0)]);
    assert_eq!(kinds("#FFFFFF"), vec![ColorLit(255, 255, 255)]);
}

#[test]
fn test_color_followed_by_semicolon() {
    let v = lex_ok("#FF0000;");
    assert_eq!(v[0], Token { kind: ColorLit(255, 0, 0), pos: p(1, 1) });
    assert_eq!(v[1], Token { kind: Semi, pos: p(1, 8) });
}

#[test]
fn test_int_values() {
    assert_eq!(kinds("0"), vec![Int(0)]);
    assert_eq!(kinds("007"), vec![Int(7)]);
    assert_eq!(kinds("18446744073709551615"), vec![Int(u64::MAX)]);
}

#[test]
fn test_two_ints_are_two_tokens() {
    assert_eq!(kinds("1 2"), vec![Int(1), Int(2)]);
}



#[test]
fn test_eof_position_after_trailing_newline() {
    let v = lex_ok("leds\n");
    assert_eq!(v[1], Token { kind: Eof, pos: p(2, 1) });
}

#[test]
fn test_tab_counts_as_one_column() {
    let v = lex_ok("\tleds");
    assert_eq!(v[0], Token { kind: Leds, pos: p(1, 2) });
}

#[test]
fn test_crlf_line_endings() {
    let v = lex_ok("leds\r\nset");
    assert_eq!(v[1], Token { kind: Set, pos: p(2, 1) });
}

#[test]
fn test_blank_lines_are_skipped() {
    let v = lex_ok("\n\n\n   on");
    assert_eq!(v[0], Token { kind: On, pos: p(4, 4) });
}

#[test]
fn test_positions_in_full_example_from_task() {
    let src = "leds 8;\n\
               set all color #FF0000;\n\
               set all brightness 50%;\n\
               repeat 3 {\n\
               \x20 on all;\n\
               \x20 wait 500ms;\n\
               \x20 off all;\n\
               \x20 wait 500ms;\n\
               }";
    let v = lex_ok(src);
    assert_eq!(v.len(), 33);
    assert_eq!(v[3], Token { kind: Set, pos: p(2, 1) });
    assert_eq!(v[8], Token { kind: Set, pos: p(3, 1) });
    assert_eq!(v[14], Token { kind: Repeat, pos: p(4, 1) });
    assert_eq!(v[17], Token { kind: On, pos: p(5, 3) });
    assert_eq!(v[31], Token { kind: RBrace, pos: p(9, 1) });
    assert_eq!(v[32].kind, Eof);
}



#[test]
fn test_comment_only_file() {
    assert_eq!(kinds("// only a comment"), vec![]);
}

#[test]
fn test_double_slash_alone() {
    assert_eq!(kinds("//"), vec![]);
}

#[test]
fn test_comment_at_end_without_newline() {
    assert_eq!(kinds("leds 3; // tail"), vec![Leds, Int(3), Semi]);
}

#[test]
fn test_comment_after_statement_then_next_line() {
    let v = lex_ok("on 0; // c\noff 0;");
    assert_eq!(v[3], Token { kind: Off, pos: p(2, 1) });
}

#[test]
fn test_several_comments_in_a_row_with_indent() {
    let v = lex_ok("// a\n// b\n  leds");
    assert_eq!(v[0], Token { kind: Leds, pos: p(3, 3) });
}

#[test]
fn test_comment_between_whitespace() {
    assert_eq!(kinds("  // c\n   \n  // d\n   on"), vec![On]);
}

#[test]
fn test_slashes_inside_comment() {
    // FIX
    let v = lex_ok("// a // b /// c\nleds");
    assert_eq!(v[0], Token { kind: Leds, pos: p(2, 1) });
}

#[test]
fn test_unicode_comment() {
    let v = lex_ok("// привет, мир\nleds");
    assert_eq!(v[0], Token { kind: Leds, pos: p(2, 1) });
}

#[test]
fn test_comment_hides_invalid_content() {
    assert_eq!(kinds("// @#$ SET #GG\nleds"), vec![Leds]);
}

#[test]
fn test_comment_right_after_token_without_space() {
    assert_eq!(kinds("5// c\n6"), vec![Int(5), Int(6)]);
}

#[test]
fn test_invalid_symbols_and_positions() {
    let cases = [
        ("@", 1, 1),
        ("leds 1;\n  @", 2, 3),
        ("-5", 1, 1),
        ("leds 1; wait -5ms;", 1, 14),
        ("/", 1, 1),
        ("5/", 1, 2),
        ("leds 3 / 2;", 1, 8),
        (".", 1, 1),
        (",", 1, 1),
        ("(", 1, 1),
        ("\"", 1, 1),
        ("é", 1, 1),
        ("лед", 1, 1),
    ];
    for (src, line, col) in cases {
        assert_eq!(lex_err_pos(src), p(line, col), "src = {:?}", src);
    }
}


#[test]
fn test_unknown_words_and_positions() {
    let cases = [
        ("SET", 1, 1),
        ("Leds", 1, 1),
        ("LEDS", 1, 1),
        ("foo", 1, 1),
        ("true", 1, 1),
        ("setall", 1, 1),   
        ("onall", 1, 1),
        ("msx", 1, 1),
        ("leds 1; Set", 1, 9),
        ("wait 5MS;", 1, 7), 
    ];
    for (src, line, col) in cases {
        assert_eq!(lex_err_pos(src), p(line, col), "src = {:?}", src);
    }
}



#[test]
fn test_integer_overflow() {
    assert_eq!(lex_err_pos("18446744073709551616"), p(1, 1));
    assert_eq!(lex_err_pos("leds 99999999999999999999;"), p(1, 6));
}


#[test]
fn test_invalid_color_literals() {
    let cases = [
        ("#", 1, 1),
        ("#FF", 1, 1),
        ("#FF00", 1, 1),
        ("#FFFFF", 1, 1),
        ("#FF00000", 1, 1),    // 7 цифр
        ("#GG0000", 1, 1),     // не hex
        ("#+F0000", 1, 1),     // знак, который принимает from_str_radix
        ("#FF0000G", 1, 1),    // мусор после 6 цифр
        ("# FF0000", 1, 1),    // пробел после '#'
        ("#FF;", 1, 1),        // обрыв перед ';'
        ("#ЯЯЯЯЯЯ", 1, 1),
        ("leds 1; #12", 1, 9),
        ("leds 1;\nset 0 color #12345;", 2, 13),
    ];
    for (src, line, col) in cases {
        assert_eq!(lex_err_pos(src), p(line, col), "src = {:?}", src);
    }
}

#[test]
fn test_color_error_does_not_swallow_next_lines() {
    // ошибка указывает на '#', а не на конец файла
    assert_eq!(lex_err_pos("#12\nleds 3;\n"), p(1, 1));
}

#[test]
fn test_lexer_never_panics_on_garbage() {
    let cases = [
        "#", "/", "//", "5/", "\0", "\u{FEFF}leds", "}}}{{{", "%%%", ";;;;",
        "leds 3;;", "#FF0000#FF0000", "500ms500ms", "ms ms ms", "\n\n\n", "   ",
    ];
    for src in cases {
        let _ = lex(src); // допустимы и Ok, и Err, главное без паники
    }
}

#[test]
fn test_lex_errors_are_lex_variant() {
    for src in ["@", "SET", "#GG0000", "99999999999999999999999"] {
        assert!(matches!(lex(src), Err(GlowErr::Lex { .. })), "src = {:?}", src);
    }
}