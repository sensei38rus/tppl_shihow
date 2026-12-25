use std::{env, fs, process};
use glow::*;
use std::time::Duration;

fn secs_arg(args: &[String], name: &str, default: f64) -> Duration {
    let value = match args.iter().position(|a| a == name) {
        None => Some(default),
        Some(i) => args.get(i + 1).and_then(|v| v.parse().ok()),
    };
    match value.and_then(|v| Duration::try_from_secs_f64(v).ok()) {
        Some(d) => d,
        None => {
            eprintln!("{}: ожидается неотрицательное число секунд", name);
            process::exit(2)
        }
    }
}
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(path) = args.first() else { eprintln!("Использование: glow <файл.glow> [--device <порт>]"); process::exit(2) };
    let device = args.iter().position(|a| a == "--device").and_then(|i| args.get(i + 1));
    let baud: u32 = match args.iter().position(|a| a == "--baud") {
    None => sink::device::DEFAULT_BAUD,
    Some(i) => match args.get(i + 1).and_then(|v| v.parse().ok()) {
        Some(v) if v > 0 => v,
        _ => {
            eprintln!("--baud: ожидается положительное число");
            process::exit(2)
        }
    },
    };
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => { eprintln!("Не удалось прочитать файл {}: {}", path, e); process::exit(1) }
    };

    // 1) лексер -> 2) парсер -> 3) семантика
    let tokens = lexer::Lexer::new(&src).tokenize().unwrap_or_else(|e| fail(e));
    let program = parser::Parser::new(tokens).program().unwrap_or_else(|e| fail(e));
    let errs = semantic::check(&program);
    if !errs.is_empty() { for e in &errs { eprintln!("{}", e); } process::exit(3); }

    // 4) исполнение
    let n = program.leds as usize;
    match device {
        None => {
            let mut sink = sink::trace::TraceSink { lines: vec![] };
            let end = interpreter::Interpreter::new(n, &mut sink).run(&program).unwrap_or_else(|e| fail(e));
            for l in &sink.lines { println!("{}", l); }
            println!("Время завершения программы {} ms", end);
        }
        Some(port) => {
            
            let startup_wait = secs_arg(&args, "--startup-wait", 2.0);
            let timeout = secs_arg(&args, "--timeout", 2.0);
            if timeout.is_zero() {
                eprintln!("--timeout должен быть больше нуля");
                process::exit(2);
            }
            let mut sink = sink::device::DeviceSink::open(port, baud, startup_wait, timeout)
                .unwrap_or_else(|e| fail(e));
                        interpreter::Interpreter::new(n, &mut sink).run(&program).unwrap_or_else(|e| fail(e));
                    }
                }
            }

fn fail<T>(e: error::GlowErr) -> T { eprintln!("{}", e); process::exit(3) }