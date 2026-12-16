use glow::error::Pos;
use glow::parser::Parser;
use glow::lexer::Lexer;
use glow::ast::*;
use glow::ast::StmtKind::*;
use glow::error::GlowErr;


fn parse(src: &str) -> Result<Program, GlowErr> {
    let tokens = Lexer::new(src).tokenize()?;
    Parser::new(tokens).program()
}

fn parse_ok(src: &str) -> Program {
    match parse(src) {
        Ok(p) => p,
        Err(e) => panic!("ожидался успешный разбор {:?}, получено {:?}", src, e),
    }
}


fn parse_err_pos(src: &str) -> Pos {
    match parse(src) {
        Err(GlowErr::Parse { pos, .. }) => pos,
        other => panic!("ожидалась Parse-ошибка для {:?}, получено {:?}", src, other),
    }
}

fn p(line: usize, col: usize) -> Pos { Pos { line, col } }



#[test]
fn test_set_color_for_single_led() {
    let tree = parse_ok("leds 3; set 2 color #FF8000;");
    assert_eq!(
        tree.body,
        vec![Stmt { pos: p(1, 9), kind: SetColor { target: Target::Led(2), color: Rgb(255, 128, 0) } }]
    );
}

#[test]
fn test_set_brightness_for_single_led() {
    let tree = parse_ok("leds 3; set 1 brightness 75%;");
    assert_eq!(
        tree.body,
        vec![Stmt { pos: p(1, 9), kind: SetBrightness { target: Target::Led(1), value: 75 } }]
    );
}

#[test]
fn test_on_off_targets() {
    let tree = parse_ok("leds 3; on 2; off all;");
    assert_eq!(
        tree.body,
        vec![
            Stmt { pos: p(1, 9), kind: On(Target::Led(2)) },
            Stmt { pos: p(1, 15), kind: Off(Target::All) },
        ]
    );
}

#[test]
fn test_wait_seconds() {
    let tree = parse_ok("leds 1; wait 1s;");
    assert_eq!(tree.body[0].kind, Wait { value: 1, unit: TimeUnit::S });
}

#[test]
fn test_wait_zero() {
    let tree = parse_ok("leds 1; wait 0ms;");
    assert_eq!(tree.body[0].kind, Wait { value: 0, unit: TimeUnit::Ms });
}

#[test]
fn test_wait_with_and_without_space_are_equal() {
    let a = parse_ok("leds 1; wait 500ms;");
    let b = parse_ok("leds 1; wait 500 ms;");
    assert_eq!(a.body[0].kind, b.body[0].kind);
}

#[test]
fn test_statement_order_is_preserved() {
    let tree = parse_ok("leds 2; on 0; off 1; wait 5ms; set all color #000001;");
    let kinds: Vec<StmtKind> = tree.body.into_iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            On(Target::Led(0)),
            Off(Target::Led(1)),
            Wait { value: 5, unit: TimeUnit::Ms },
            SetColor { target: Target::All, color: Rgb(0, 0, 1) },
        ]
    );
}

#[test]
fn test_repeat_zero_with_empty_body() {
    let tree = parse_ok("leds 1; repeat 0 {}");
    assert_eq!(tree.body[0].kind, Repeat { count: 0, body: vec![] });
}

#[test]
fn test_repeat_zero_keeps_body() {
    // тело repeat 0 должно попасть в AST (его проверит семантика)
    let tree = parse_ok("leds 1; repeat 0 { on 0; }");
    match &tree.body[0].kind {
        Repeat { count, body } => {
            assert_eq!(*count, 0);
            assert_eq!(body.len(), 1);
        }
        other => panic!("ожидался Repeat, получено {:?}", other),
    }
}

#[test]
fn test_repeat_multiple_statements_then_more_after() {
    let tree = parse_ok("leds 1; repeat 2 { on 0; wait 1s; off 0; } wait 5ms;");
    assert_eq!(tree.body.len(), 2);
    match &tree.body[0].kind {
        Repeat { count: 2, body } => assert_eq!(body.len(), 3),
        other => panic!("{:?}", other),
    }
    assert_eq!(tree.body[1].kind, Wait { value: 5, unit: TimeUnit::Ms });
}

#[test]
fn test_nested_repeat() {
    let tree = parse_ok("leds 1; repeat 2 { repeat 3 { wait 10ms; } }");
    match &tree.body[0].kind {
        Repeat { count: 2, body: outer } => {
            assert_eq!(outer.len(), 1);
            match &outer[0].kind {
                Repeat { count: 3, body: inner } => {
                    assert_eq!(inner.len(), 1);
                    assert_eq!(inner[0].kind, Wait { value: 10, unit: TimeUnit::Ms });
                }
                other => panic!("{:?}", other),
            }
        }
        other => panic!("{:?}", other),
    }
}

#[test]
fn test_positions_on_multiple_lines() {
    let tree = parse_ok("leds 2;\nrepeat 2 {\n  on 0;\n}\noff all;");
    assert_eq!(tree.body[0].pos, p(2, 1));
    match &tree.body[0].kind {
        Repeat { body, .. } => assert_eq!(body[0].pos, p(3, 3)),
        other => panic!("{:?}", other),
    }
    assert_eq!(tree.body[1].pos, p(5, 1));
}

#[test]
fn test_comments_and_whitespace_are_ignored() {
    // FIX: требует исправленного skip_ws_and_comments в лексере
    let tree = parse_ok("// шапка\nleds 1;\n// c\n   on all; // хвост");
    assert_eq!(tree.body, vec![Stmt { pos: p(4, 4), kind: On(Target::All) }]);
}

#[test]
fn test_uppercase_and_lowercase_hex_color_equal() {
    let a = parse_ok("leds 1; set 0 color #aBcDeF;");
    let b = parse_ok("leds 1; set 0 color #ABCDEF;");
    assert_eq!(a.body[0].kind, b.body[0].kind);
}

#[test]
fn test_parser_does_not_check_ranges() {
    // диапазоны проверяет семантика, парсер обязан пропустить такую программу
    let tree = parse_ok("leds 3; set 5 brightness 150%;");
    assert_eq!(
        tree.body[0].kind,
        SetBrightness { target: Target::Led(5), value: 150 }
    );
    assert!(parse("leds 0;").is_ok());
}

#[test]
fn test_large_numbers_survive_parsing() {
    let tree = parse_ok("leds 1; wait 18446744073709551615ms;");
    assert_eq!(tree.body[0].kind, Wait { value: u64::MAX, unit: TimeUnit::Ms });
}



#[test]
fn test_empty_program_is_error() {
    assert_eq!(parse_err_pos(""), p(1, 1));
}

#[test]
fn test_program_must_start_with_leds() {
    assert_eq!(parse_err_pos("on 0;"), p(1, 1));
}

#[test]
fn test_leds_declared_twice() {
    assert_eq!(parse_err_pos("leds 1; leds 2;"), p(1, 9));
}

#[test]
fn test_leds_without_number() {
    assert_eq!(parse_err_pos("leds;"), p(1, 5));
}

#[test]
fn test_all_errors_are_parse_errors_not_panics() {
    let cases = [
        "leds", "leds 1", "leds 1; set", "leds 1; set 0", "leds 1; set 0 color",
        "leds 1; set 0 brightness", "leds 1; set 0 brightness 5", "leds 1; on",
        "leds 1; off", "leds 1; wait", "leds 1; wait 5", "leds 1; repeat",
        "leds 1; repeat 2", "leds 1; repeat 2 {", "leds 1; repeat 2 { on",
    ];
    for src in cases {
        match parse(src) {
            Err(GlowErr::Parse { .. }) => {}
            other => panic!("для {:?} ожидалась Parse-ошибка, получено {:?}", src, other),
        }
    }
}


#[test]
fn test_missing_semicolon_after_leds_reports_next_line() {
    assert_eq!(parse_err_pos("leds 2\nset 0 color #FF0000;"), p(2, 1));
}

#[test]
fn test_missing_semicolon_at_end_of_file() {
    assert_eq!(parse_err_pos("leds 2; on 0"), p(1, 13));
}

#[test]
fn test_missing_semicolon_between_statements() {
   
    assert_eq!(parse_err_pos("leds 2; on 0 off 1;"), p(1, 14));
}


#[test]
fn test_set_without_target() {
    assert_eq!(parse_err_pos("leds 1; set color #FF0000;"), p(1, 13));
}

#[test]
fn test_set_with_unknown_property() {
    assert_eq!(parse_err_pos("leds 1; set 0 on;"), p(1, 15));
}

#[test]
fn test_set_color_with_number_instead_of_color() {
    assert_eq!(parse_err_pos("leds 1; set 0 color 5;"), p(1, 21));
}

#[test]
fn test_set_brightness_without_percent() {
    assert_eq!(parse_err_pos("leds 1; set 0 brightness 50;"), p(1, 28));
}

#[test]
fn test_set_brightness_with_color_instead_of_number() {
    assert_eq!(parse_err_pos("leds 1; set 0 brightness #FF0000;"), p(1, 26));
}

#[test]
fn test_on_without_target() {
    assert_eq!(parse_err_pos("leds 1; on;"), p(1, 11));
}

#[test]
fn test_wait_without_unit() {
    assert_eq!(parse_err_pos("leds 1; wait 5;"), p(1, 15));
}

#[test]
fn test_wait_without_number() {
    assert_eq!(parse_err_pos("leds 1; wait ms;"), p(1, 14));
}

#[test]
fn test_negative_number_is_not_supported() {
    assert!(matches!(parse("leds 1; wait -5ms;"), Err(GlowErr::Lex { .. })));
}


#[test]
fn test_repeat_without_brace() {
    assert_eq!(parse_err_pos("leds 1; repeat 3 on 0;"), p(1, 18));
}

#[test]
fn test_repeat_without_count() {
    assert_eq!(parse_err_pos("leds 1; repeat { on 0; }"), p(1, 16));
}

#[test]
fn test_unclosed_block_points_to_opening_brace() {
    assert_eq!(parse_err_pos("leds 2; repeat 2 { on 0;"), p(1, 18));
}

#[test]
fn test_unclosed_block_multiline() {
    assert_eq!(parse_err_pos("leds 2;\nrepeat 2 {\n  on 0;\n"), p(2, 10));
}

#[test]
fn test_unclosed_inner_block_points_to_inner_brace() {
    assert_eq!(parse_err_pos("leds 1; repeat 1 { repeat 1 { on 0; }"), p(1, 18));
}

#[test]
fn test_extra_closing_brace_at_top_level() {
    assert_eq!(parse_err_pos("leds 2; on 0; }"), p(1, 15));
}

#[test]
fn test_missing_semicolon_inside_block() {
    assert_eq!(parse_err_pos("leds 1; repeat 1 { on 0 }"), p(1, 25));
}