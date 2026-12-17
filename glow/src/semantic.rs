use crate::ast::*;
use crate::error::GlowErr;

/// Максимум светодиодов. Должен совпадать с числом цветов в кадре (проверьте simulator.py).
pub const MAX_LEDS: u64 = 8;
/// Максимальная одиночная задержка, мс (1 час).
pub const MAX_WAIT_MS: u64 = 3_600_000;
/// Максимальное число повторений одного repeat.
pub const MAX_REPEAT: u64 = 1_000_000;
/// Максимальное суммарное число выполнений самого вложенного тела
/// (произведение счётчиков вложенных repeat), защита от "взрыва" циклов.
pub const MAX_TOTAL_ITERATIONS: u64 = 1_000_000;

/// Проверяет программу до исполнения и возвращает ВСЕ найденные ошибки
/// в порядке следования в исходнике. Пустой вектор означает, что программа корректна.
pub fn check(program: &Program) -> Vec<GlowErr> {
    let mut checker = Checker { leds: program.leds, errors: Vec::new() };

    if program.leds == 0 {
        checker.error(program.leds_pos, "количество светодиодов должно быть положительным".to_string());
    } else if program.leds > MAX_LEDS {
        checker.error(
            program.leds_pos,
            format!("количество светодиодов {} превышает предел {}", program.leds, MAX_LEDS),
        );
    }

    checker.block(&program.body, 1);
    checker.errors
}

struct Checker {
    leds: u64,
    errors: Vec<GlowErr>,
}

impl Checker {
    fn error(&mut self, pos: crate::error::Pos, msg: String) {
        self.errors.push(GlowErr::Semantic { pos, msg });
    }

    fn target(&mut self, target: Target, pos: crate::error::Pos) {
        // при leds == 0 ошибка уже зарегистрирована, диапазон "0..-1" не имеет смысла
        if self.leds == 0 {
            return;
        }
        if let Target::Led(i) = target {
            if i >= self.leds {
                self.error(
                    pos,
                    format!("индекс светодиода {} вне диапазона 0..{}", i, self.leds - 1),
                );
            }
        }
    }

    /// `mult` - сколько раз будет выполнено это тело (произведение внешних счётчиков).
    fn block(&mut self, body: &[Stmt], mult: u64) {
        for stmt in body {
            let pos = stmt.pos;
            match &stmt.kind {
                StmtKind::SetColor { target, .. } => self.target(*target, pos),
                StmtKind::On(target) | StmtKind::Off(target) => self.target(*target, pos),
                StmtKind::SetBrightness { target, value } => {
                    self.target(*target, pos);
                    if *value > 100 {
                        self.error(pos, format!("яркость {}% вне диапазона 0-100%", value));
                    }
                }
                StmtKind::Wait { value, unit } => {
                    let (ms, suffix) = match unit {
                        TimeUnit::Ms => (Some(*value), "ms"),
                        TimeUnit::S => (value.checked_mul(1000), "s"),
                    };
                    // None = переполнение u64 при переводе секунд в мс
                    if ms.map_or(true, |m| m > MAX_WAIT_MS) {
                        self.error(
                            pos,
                            format!("задержка {}{} превышает предел {} мс", value, suffix, MAX_WAIT_MS),
                        );
                    }
                }
                StmtKind::Repeat { count, body } => {
                    let inner_mult = if *count > MAX_REPEAT {
                        self.error(
                            pos,
                            format!("число повторений {} превышает предел {}", count, MAX_REPEAT),
                        );
                        1
                    } else {
                        match mult.checked_mul(*count) {
                            Some(m) if m <= MAX_TOTAL_ITERATIONS => m,
                            _ => {
                                self.error(
                                    pos,
                                    format!(
                                        "вложенные циклы выполнят тело более {} раз",
                                        MAX_TOTAL_ITERATIONS
                                    ),
                                );
                                1 // сбрасываем, чтобы не дублировать ошибку на каждом вложенном repeat
                            }
                        }
                    };
                    // тело проверяется ВСЕГДА, в том числе при count == 0
                    self.block(body, inner_mult);
                }
            }
        }
    }
}