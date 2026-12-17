use glow::ast::Rgb;
use glow::error::GlowErr;
use glow::interpreter::Interpreter;
use glow::sink::Sink; // если Sink у вас в другом модуле, поправьте путь
use glow::led::Led;
use glow::lexer::Lexer;
use glow::parser::Parser;
use glow::semantic::check;
use glow::sink::trace::TraceSink;

// ---------- вспомогательные приёмники ----------

#[derive(Debug, Clone)]
struct Event {
    time: u64,
    leds: Vec<Led>,
    changed: Vec<usize>,
}

/// Запоминает каждый вызов on_change / on_wait.
#[derive(Default)]
struct RecordingSink {
    events: Vec<Event>,
    waits: Vec<u64>,
}

impl Sink for RecordingSink {
    fn on_change(&mut self, time_ms: u64, leds: &[Led], changed: &[usize]) -> Result<(), GlowErr> {
        self.events.push(Event { time: time_ms, leds: leds.to_vec(), changed: changed.to_vec() });
        Ok(())
    }
    fn on_wait(&mut self, ms: u64) -> Result<(), GlowErr> {
        self.waits.push(ms);
        Ok(())
    }
}

/// Падает на N-м вызове on_change (нумерация с 1) и считает вызовы.
struct FailOnChange { fail_at: usize, calls: usize }

impl Sink for FailOnChange {
    fn on_change(&mut self, _t: u64, _l: &[Led], _c: &[usize]) -> Result<(), GlowErr> {
        self.calls += 1;
        if self.calls == self.fail_at { Err(GlowErr::Device("test failure".to_string())) } else { Ok(()) }
    }
    fn on_wait(&mut self, _ms: u64) -> Result<(), GlowErr> { Ok(()) }
}

/// Падает на первом wait.
struct FailOnWait { changes: usize }

impl Sink for FailOnWait {
    fn on_change(&mut self, _t: u64, _l: &[Led], _c: &[usize]) -> Result<(), GlowErr> {
        self.changes += 1;
        Ok(())
    }
    fn on_wait(&mut self, _ms: u64) -> Result<(), GlowErr> {
        Err(GlowErr::Device("wait failure".to_string()))
    }
}

// ---------- хелперы ----------

fn run_with<S: Sink>(src: &str, sink: &mut S) -> Result<u64, GlowErr> {
    let tokens = Lexer::new(src).tokenize().expect("лексер");
    let program = Parser::new(tokens).program().expect("парсер");
    let errs = check(&program);
    assert!(errs.is_empty(), "семантика: {:?}", errs);
    Interpreter::new(program.leds as usize, sink).run(&program)
}

/// Трасса и время завершения.
fn run(src: &str) -> (Vec<String>, u64) {
    let mut sink = TraceSink { lines: vec![] };
    let end = run_with(src, &mut sink).expect("исполнение");
    (sink.lines, end)
}

fn record(src: &str) -> (RecordingSink, u64) {
    let mut sink = RecordingSink::default();
    let end = run_with(src, &mut sink).expect("исполнение");
    (sink, end)
}

/// Ожидаемая строка трассы.
fn line(t: u64, i: usize, on: bool, color: &str, b: u32) -> String {
    format!("{}ms: LED {} {}, color #{}, brightness {}%", t, i, if on { "on" } else { "off" }, color, b)
}

// ---------- пример из ТЗ ----------

#[test]
fn test_trace_matches_task_example() {
    let (lines, end) = run("leds 1;\nset 0 color #FF0000;\non 0;\nwait 500ms;\noff 0;");
    assert_eq!(
        lines,
        vec![
            "0ms: LED 0 off, color #000000, brightness 100%",
            "0ms: LED 0 off, color #FF0000, brightness 100%",
            "0ms: LED 0 on, color #FF0000, brightness 100%",
            "500ms: LED 0 off, color #FF0000, brightness 100%",
        ]
    );
    assert_eq!(end, 500);
}

#[test]
fn test_blink_example_takes_three_seconds() {
    let (_, end) = run(
        "leds 8;\nset all color #FF0000;\nset all brightness 50%;\n\
         repeat 3 {\n on all;\n wait 500ms;\n off all;\n wait 500ms;\n}",
    );
    assert_eq!(end, 3000);
}

#[test]
fn test_running_dot_example_time() {
    let (_, end) = run(
        "leds 3;\nset all color #00AAFF;\nset all brightness 80%;\n\
         repeat 2 {\n on 0;\n wait 300ms;\n off 0;\n on 1;\n wait 300 ms;\n off 1;\n on 2;\n wait 300ms;\n off 2;\n}",
    );
    assert_eq!(end, 1800);
}

// ---------- начальное состояние ----------

#[test]
fn test_initial_state_is_printed_for_every_led() {
    let (lines, end) = run("leds 3;");
    assert_eq!(
        lines,
        vec![
            line(0, 0, false, "000000", 100),
            line(0, 1, false, "000000", 100),
            line(0, 2, false, "000000", 100),
        ]
    );
    assert_eq!(end, 0);
}

#[test]
fn test_initial_state_event_has_default_leds() {
    let (rec, _) = record("leds 2;");
    assert_eq!(rec.events.len(), 1);
    assert_eq!(rec.events[0].time, 0);
    assert_eq!(rec.events[0].changed, vec![0, 1]);
    assert_eq!(rec.events[0].leds, vec![Led::default(); 2]);
}

// ---------- семантика состояния ----------

#[test]
fn test_set_color_does_not_turn_led_on() {
    let (rec, _) = record("leds 1; set 0 color #112233;");
    let last = rec.events.last().unwrap();
    assert!(!last.leds[0].on);
    assert_eq!(last.leds[0].color, Rgb(0x11, 0x22, 0x33));
}

#[test]
fn test_set_brightness_does_not_turn_led_on() {
    let (rec, _) = record("leds 1; set 0 brightness 40%;");
    let last = rec.events.last().unwrap();
    assert!(!last.leds[0].on);
    assert_eq!(last.leds[0].brightness, 40);
}

#[test]
fn test_off_keeps_color_and_brightness_after_on_again() {
    let (lines, _) = run(
        "leds 1; set 0 color #FF8000; set 0 brightness 30%; on 0; off 0; on 0;",
    );
    let n = lines.len();
    assert_eq!(lines[n - 2], line(0, 0, false, "FF8000", 30));
    assert_eq!(lines[n - 1], line(0, 0, true, "FF8000", 30));
}

#[test]
fn test_trace_shows_original_color_not_effective() {
    // в трассе исходный цвет, яркость отдельно
    let (lines, _) = run("leds 1; set 0 color #FF0000; set 0 brightness 50%; on 0;");
    assert_eq!(lines.last().unwrap(), &line(0, 0, true, "FF0000", 50));
}

#[test]
fn test_brightness_zero_and_hundred() {
    let (rec, _) = record("leds 1; set 0 brightness 0%; set 0 brightness 100%;");
    let n = rec.events.len();
    assert_eq!(rec.events[n - 2].leds[0].brightness, 0);
    assert_eq!(rec.events[n - 1].leds[0].brightness, 100);
}

#[test]
fn test_later_set_overrides_earlier() {
    let (rec, _) = record("leds 1; set 0 color #FF0000; set 0 color #00FF00;");
    assert_eq!(rec.events.last().unwrap().leds[0].color, Rgb(0, 255, 0));
}

#[test]
fn test_commands_change_only_their_field() {
    let (rec, _) = record("leds 1; set 0 color #0A0B0C; set 0 brightness 70%; on 0; off 0;");
    let l = &rec.events.last().unwrap().leds[0];
    assert_eq!((l.on, l.color, l.brightness), (false, Rgb(0x0A, 0x0B, 0x0C), 70));
}

// ---------- target: all и одиночный светодиод ----------

#[test]
fn test_all_is_one_action_with_one_timestamp() {
    let (rec, _) = record("leds 4; on all;");
    assert_eq!(rec.events.len(), 2); // начальное состояние + on all
    let ev = &rec.events[1];
    assert_eq!(ev.changed, vec![0, 1, 2, 3]);
    assert!(ev.leds.iter().all(|l| l.on));
}

#[test]
fn test_all_trace_has_n_lines_with_same_time() {
    let (lines, _) = run("leds 3; wait 10ms; on all;");
    let tail: Vec<_> = lines[3..].to_vec();
    assert_eq!(
        tail,
        vec![
            line(10, 0, true, "000000", 100),
            line(10, 1, true, "000000", 100),
            line(10, 2, true, "000000", 100),
        ]
    );
}

#[test]
fn test_set_all_color_and_brightness() {
    let (rec, _) = record("leds 3; set all color #123456; set all brightness 20%;");
    for l in &rec.events.last().unwrap().leds {
        assert_eq!(l.color, Rgb(0x12, 0x34, 0x56));
        assert_eq!(l.brightness, 20);
    }
}

#[test]
fn test_off_all_after_on_all() {
    let (rec, _) = record("leds 3; on all; off all;");
    assert!(rec.events.last().unwrap().leds.iter().all(|l| !l.on));
}

#[test]
fn test_single_target_changes_only_that_led() {
    let (rec, _) = record("leds 3; on 1;");
    let ev = rec.events.last().unwrap();
    assert_eq!(ev.changed, vec![1]);
    assert_eq!(ev.leds.iter().map(|l| l.on).collect::<Vec<_>>(), vec![false, true, false]);
}

#[test]
fn test_single_target_trace_is_one_line() {
    let (lines, _) = run("leds 3; on 2;");
    assert_eq!(lines.len(), 3 + 1);
    assert_eq!(lines[3], line(0, 2, true, "000000", 100));
}

#[test]
fn test_set_all_then_override_single() {
    let (rec, _) = record("leds 3; set all color #FF0000; set 1 color #0000FF;");
    let colors: Vec<Rgb> = rec.events.last().unwrap().leds.iter().map(|l| l.color).collect();
    assert_eq!(colors, vec![Rgb(255, 0, 0), Rgb(0, 0, 255), Rgb(255, 0, 0)]);
}

// ---------- время ----------

#[test]
fn test_no_waits_means_zero_time() {
    let (_, end) = run("leds 2; on all; off all;");
    assert_eq!(end, 0);
}

#[test]
fn test_wait_milliseconds_and_seconds_accumulate() {
    let (_, end) = run("leds 1; wait 1s; wait 250ms;");
    assert_eq!(end, 1250);
}

#[test]
fn test_wait_zero_does_not_change_time() {
    let (_, end) = run("leds 1; wait 0ms; wait 0s;");
    assert_eq!(end, 0);
}

#[test]
fn test_wait_passes_milliseconds_to_sink() {
    let (rec, _) = record("leds 1; wait 2s; wait 15ms; wait 0ms;");
    assert_eq!(rec.waits, vec![2000, 15, 0]);
}

#[test]
fn test_wait_does_not_emit_state_change() {
    let (rec, _) = record("leds 1; wait 100ms;");
    assert_eq!(rec.events.len(), 1); // только начальное состояние
}

#[test]
fn test_wait_does_not_change_led_state() {
    let (rec, _) = record("leds 1; set 0 color #FF0000; on 0; wait 500ms; off 0;");
    let n = rec.events.len();
    // состояние до и после wait совпадает, пока не пришёл off
    assert_eq!(rec.events[n - 2].leds, rec.events[n - 2].leds.clone());
    assert_eq!(rec.events[n - 1].time, 500);
    assert!(rec.events[n - 2].leds[0].on);
}

#[test]
fn test_timestamps_of_changes_follow_waits() {
    let (rec, end) = record("leds 1; on 0; wait 100ms; off 0; wait 250ms; on 0;");
    let times: Vec<u64> = rec.events.iter().map(|e| e.time).collect();
    assert_eq!(times, vec![0, 0, 100, 350]);
    assert_eq!(end, 350);
}

#[test]
fn test_end_time_includes_trailing_wait() {
    let (_, end) = run("leds 1; on 0; wait 700ms;");
    assert_eq!(end, 700);
}

// ---------- repeat ----------

#[test]
fn test_repeat_zero_does_not_execute_body() {
    let (lines, end) = run("leds 1; repeat 0 { on 0; wait 1s; }");
    assert_eq!(lines, vec![line(0, 0, false, "000000", 100)]);
    assert_eq!(end, 0);
}

#[test]
fn test_repeat_zero_does_not_call_sink_for_waits() {
    let (rec, _) = record("leds 1; repeat 0 { wait 1s; }");
    assert!(rec.waits.is_empty());
}

#[test]
fn test_repeat_empty_body() {
    let (lines, end) = run("leds 1; repeat 5 { }");
    assert_eq!(lines.len(), 1);
    assert_eq!(end, 0);
}

#[test]
fn test_repeat_one_equals_plain_body() {
    let (a, ta) = run("leds 1; repeat 1 { on 0; wait 5ms; off 0; }");
    let (b, tb) = run("leds 1; on 0; wait 5ms; off 0;");
    assert_eq!(a, b);
    assert_eq!(ta, tb);
}

#[test]
fn test_repeat_trace_with_timestamps() {
    let (lines, end) = run("leds 1; repeat 2 { on 0; wait 100ms; off 0; }");
    assert_eq!(
        lines,
        vec![
            line(0, 0, false, "000000", 100),
            line(0, 0, true, "000000", 100),
            line(100, 0, false, "000000", 100),
            line(100, 0, true, "000000", 100),
            line(200, 0, false, "000000", 100),
        ]
    );
    assert_eq!(end, 200);
}

#[test]
fn test_repeat_executes_body_exact_number_of_times() {
    let (rec, _) = record("leds 1; repeat 7 { on 0; }");
    assert_eq!(rec.events.len(), 1 + 7);
}

#[test]
fn test_nested_repeat_time() {
    let (_, end) = run("leds 1; repeat 2 { repeat 3 { wait 10ms; } }");
    assert_eq!(end, 60);
}

#[test]
fn test_nested_repeat_counts_and_order() {
    // 2 * (on, 3 * wait, off): события on/off чередуются 2 раза
    let (rec, end) = record("leds 1; repeat 2 { on 0; repeat 3 { wait 10ms; } off 0; }");
    assert_eq!(rec.waits, vec![10; 6]);
    assert_eq!(rec.events.len(), 1 + 4);
    assert_eq!(end, 60);
    let states: Vec<bool> = rec.events[1..].iter().map(|e| e.leds[0].on).collect();
    assert_eq!(states, vec![true, false, true, false]);
}

#[test]
fn test_triple_nesting() {
    let (_, end) = run("leds 1; repeat 2 { repeat 3 { repeat 4 { wait 1ms; } } }");
    assert_eq!(end, 24);
}

#[test]
fn test_nested_zero_inside_repeat() {
    let (_, end) = run("leds 1; repeat 3 { repeat 0 { wait 1s; } wait 5ms; }");
    assert_eq!(end, 15);
}

#[test]
fn test_statements_after_repeat_run_once() {
    let (_, end) = run("leds 1; repeat 2 { wait 10ms; } wait 5ms;");
    assert_eq!(end, 25);
}

#[test]
fn test_state_persists_between_iterations() {
    // яркость задана в 1-й итерации и остаётся в следующих
    let (rec, _) = record("leds 1; repeat 2 { on 0; set 0 brightness 25%; }");
    assert_eq!(rec.events.last().unwrap().leds[0].brightness, 25);
}

// ---------- ошибки приёмника ----------

#[test]
fn test_sink_error_on_initial_state_is_propagated() {
    let mut sink = FailOnChange { fail_at: 1, calls: 0 };
    let res = run_with("leds 1; on 0;", &mut sink);
    assert!(matches!(res, Err(GlowErr::Device(_))));
    assert_eq!(sink.calls, 1); // дальше выполнение не пошло
}

#[test]
fn test_sink_error_midway_stops_execution() {
    let mut sink = FailOnChange { fail_at: 3, calls: 0 };
    let res = run_with("leds 1; on 0; off 0; on 0; off 0;", &mut sink);
    assert!(matches!(res, Err(GlowErr::Device(_))));
    assert_eq!(sink.calls, 3);
}

#[test]
fn test_sink_error_inside_repeat_stops_loop() {
    let mut sink = FailOnChange { fail_at: 2, calls: 0 };
    let res = run_with("leds 1; repeat 1000 { on 0; }", &mut sink);
    assert!(res.is_err());
    assert_eq!(sink.calls, 2);
}

#[test]
fn test_wait_error_is_propagated() {
    let mut sink = FailOnWait { changes: 0 };
    let res = run_with("leds 1; on 0; wait 10ms; off 0;", &mut sink);
    assert!(matches!(res, Err(GlowErr::Device(_))));
    assert_eq!(sink.changes, 2); // начальное состояние и on; off не выполнен
}

// ---------- устойчивость ----------

#[test]
fn test_max_leds_program() {
    let (lines, _) = run("leds 8; on all;");
    assert_eq!(lines.len(), 16);
}

#[test]
fn test_large_virtual_time_is_instant() {
    // виртуальное время: час задержки в цикле не должен реально ждать
    let (_, end) = run("leds 1; repeat 10 { wait 3600s; }");
    assert_eq!(end, 36_000_000);
}