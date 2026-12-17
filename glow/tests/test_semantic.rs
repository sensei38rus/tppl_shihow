use glow::error::{GlowErr, Pos};
use glow::lexer::Lexer;
use glow::parser::Parser;
use glow::semantic::{check, MAX_LEDS, MAX_REPEAT, MAX_WAIT_MS};

// ---------- хелперы ----------

fn errors(src: &str) -> Vec<GlowErr> {
    let tokens = Lexer::new(src).tokenize().expect("лексер");
    let program = Parser::new(tokens).program().expect("парсер");
    check(&program)
}

fn messages(src: &str) -> Vec<String> {
    errors(src)
        .into_iter()
        .map(|e| match e {
            GlowErr::Semantic { msg, .. } => msg,
            other => panic!("ожидалась Semantic-ошибка, получено {:?}", other),
        })
        .collect()
}

/// Пары (строка, текст сообщения).
fn located(src: &str) -> Vec<(usize, String)> {
    errors(src)
        .into_iter()
        .map(|e| match e {
            GlowErr::Semantic { pos, msg } => (pos.line, msg),
            other => panic!("ожидалась Semantic-ошибка, получено {:?}", other),
        })
        .collect()
}

fn assert_ok(src: &str) {
    let errs = errors(src);
    assert!(errs.is_empty(), "для {:?} ожидалась корректная программа, получено {:?}", src, errs);
}

/// Позиции (строки) всех семантических ошибок.
fn error_lines(src: &str) -> Vec<usize> {
    errors(src)
        .into_iter()
        .map(|e| match e {
            GlowErr::Semantic { pos: Pos { line, .. }, .. } => line,
            other => panic!("ожидалась Semantic-ошибка, получено {:?}", other),
        })
        .collect()
}

// ---------- корректные программы ----------

#[test]
fn test_valid_blink_example_from_task() {
    assert_ok(
        "leds 8;\nset all color #FF0000;\nset all brightness 50%;\n\
         repeat 3 {\n on all;\n wait 500ms;\n off all;\n wait 500ms;\n}",
    );
}

#[test]
fn test_valid_running_dot_example_from_task() {
    assert_ok(
        "leds 3;\nset all color #00AAFF;\nset all brightness 80%;\n\
         repeat 2 {\n on 0;\n wait 300ms;\n off 0;\n on 1;\n wait 300 ms;\n off 1;\n on 2;\n wait 300ms;\n off 2;\n}",
    );
}

#[test]
fn test_empty_body_is_valid() {
    assert_ok("leds 1;");
}

// ---------- сообщения из ТЗ ----------

#[test]
fn test_messages_match_task_example() {
    assert_eq!(
        located("leds 3;\nset 5 brightness 150%;"),
        vec![
            (2, "индекс светодиода 5 вне диапазона 0..2".to_string()),
            (2, "яркость 150% вне диапазона 0-100%".to_string()),
        ]
    );
}

// ---------- количество светодиодов ----------

#[test]
fn test_leds_zero_is_error() {
    assert_eq!(error_lines("leds 0;"), vec![1]);
}

#[test]
fn test_leds_zero_does_not_report_indices() {
    // единственная ошибка: количество светодиодов; индексы не проверяются
    assert_eq!(errors("leds 0; on 0; set 3 color #FF0000;").len(), 1);
}

#[test]
fn test_leds_at_limit_ok_and_above_limit_error() {
    assert_ok(&format!("leds {};", MAX_LEDS));
    assert_eq!(errors(&format!("leds {};", MAX_LEDS + 1)).len(), 1);
}

#[test]
fn test_leds_huge_number_error_without_panic() {
    assert_eq!(errors("leds 18446744073709551615;").len(), 1);
}

// ---------- индексы ----------

#[test]
fn test_index_boundaries() {
    assert_ok("leds 3; on 0; on 2;");
    assert_eq!(messages("leds 3; on 3;"), vec!["индекс светодиода 3 вне диапазона 0..2"]);
}

#[test]
fn test_index_checked_in_every_command() {
    let src = "leds 2;\nset 2 color #FF0000;\nset 2 brightness 10%;\non 2;\noff 2;";
    assert_eq!(error_lines(src), vec![2, 3, 4, 5]);
}

#[test]
fn test_single_led_program() {
    assert_ok("leds 1; on 0; off 0;");
    assert_eq!(error_lines("leds 1;\non 1;"), vec![2]);
}

#[test]
fn test_all_target_is_always_valid() {
    assert_ok("leds 1; set all color #FF0000; set all brightness 100%; on all; off all;");
}

#[test]
fn test_huge_index_error_without_panic() {
    assert_eq!(errors("leds 3; on 18446744073709551615;").len(), 1);
}

// ---------- яркость ----------

#[test]
fn test_brightness_boundaries() {
    assert_ok("leds 1; set 0 brightness 0%; set 0 brightness 100%; set all brightness 1%;");
    assert_eq!(messages("leds 1; set 0 brightness 101%;"), vec!["яркость 101% вне диапазона 0-100%"]);
}

#[test]
fn test_brightness_error_for_all_target() {
    assert_eq!(messages("leds 2; set all brightness 150%;"), vec!["яркость 150% вне диапазона 0-100%"]);
}   
// ---------- задержки ----------

#[test]
fn test_wait_zero_ok() {
    assert_ok("leds 1; wait 0ms; wait 0s;");
}

#[test]
fn test_wait_ms_limit() {
    assert_ok(&format!("leds 1; wait {}ms;", MAX_WAIT_MS));
    assert_eq!(errors(&format!("leds 1; wait {}ms;", MAX_WAIT_MS + 1)).len(), 1);
}

#[test]
fn test_wait_seconds_limit() {
    assert_ok(&format!("leds 1; wait {}s;", MAX_WAIT_MS / 1000));
    assert_eq!(errors(&format!("leds 1; wait {}s;", MAX_WAIT_MS / 1000 + 1)).len(), 1);
}

#[test]
fn test_wait_seconds_overflow_is_error_not_panic() {
    assert_eq!(errors("leds 1; wait 18446744073709551615s;").len(), 1);
}

#[test]
fn test_wait_error_message_contains_value() {
    let l = located("leds 1; wait 9999999ms;");
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].0, 1);
    assert!(l[0].1.contains("9999999ms"));
}


// ---------- repeat ----------

#[test]
fn test_repeat_limit() {
    assert_ok(&format!("leds 1; repeat {} {{ }}", MAX_REPEAT));
    assert_eq!(errors(&format!("leds 1; repeat {} {{ }}", MAX_REPEAT + 1)).len(), 1);
}

#[test]
fn test_repeat_zero_body_is_still_checked() {
    assert_eq!(
        located("leds 2;\nrepeat 0 {\n on 5;\n}"),
        vec![(3, "индекс светодиода 5 вне диапазона 0..1".to_string())]
    );
}

#[test]
fn test_repeat_zero_valid_body_ok() {
    assert_ok("leds 2; repeat 0 { on 0; wait 1s; }");
}

#[test]
fn test_nested_repeat_errors_are_found() {
    let src = "leds 2;\nrepeat 2 {\n repeat 3 {\n  set 0 brightness 200%;\n  on 9;\n }\n}";
    assert_eq!(error_lines(src), vec![4, 5]);
}

#[test]
fn test_valid_nested_repeat() {
    assert_ok("leds 2; repeat 2 { repeat 3 { wait 10ms; } }");
}

#[test]
fn test_error_after_repeat_block_is_found() {
    assert_eq!(error_lines("leds 1;\nrepeat 1 {\n on 0;\n}\non 4;"), vec![5]);
}

// ---------- защита от "взрыва" вложенных циклов ----------

#[test]
fn test_nested_loops_explosion_is_error() {
    let src = "leds 1;\nrepeat 1000 {\nrepeat 1000 {\nrepeat 2 {\nwait 1ms;\n}\n}\n}";
    assert_eq!(error_lines(src), vec![4]); // ошибка на самом внутреннем repeat, один раз
}

#[test]
fn test_nested_loops_at_limit_ok() {
    assert_ok("leds 1; repeat 1000 { repeat 1000 { wait 1ms; } }");
}

#[test]
fn test_overflowing_product_does_not_panic() {
    let src = "leds 1; repeat 1000000 { repeat 1000000 { repeat 1000000 { repeat 1000000 { wait 1ms; } } } }";
    assert!(!errors(src).is_empty());
}

#[test]
fn test_zero_outer_repeat_disables_explosion_check() {
    // внешний repeat 0: тело не исполнится, взрыва нет
    assert_ok("leds 1; repeat 0 { repeat 1000000 { repeat 1000000 { wait 1ms; } } }");
}

// ---------- несколько ошибок ----------

#[test]
fn test_all_errors_collected_in_source_order() {
    let src = "leds 2;\non 5;\nset 0 brightness 101%;\nwait 99999999ms;\nrepeat 2000000 { }";
    assert_eq!(error_lines(src), vec![2, 3, 4, 5]);
}

#[test]
fn test_leds_error_comes_first() {
    let src = "leds 0;\nset 0 brightness 500%;";
    assert_eq!(error_lines(src), vec![1, 2]);
}

#[test]
fn test_errors_are_semantic_variant() {
    for e in errors("leds 1; on 7; set 0 brightness 300%;") {
        assert!(matches!(e, GlowErr::Semantic { .. }));
    }
}