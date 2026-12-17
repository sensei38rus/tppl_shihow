use crate::{ast::*, led::Led, error::GlowErr};

pub trait Sink {
    /// Состояние изменилось в момент time_ms; changed — индексы затронутых светодиодов.
    fn on_change(&mut self, time_ms: u64, leds: &[Led], changed: &[usize]) -> Result<(), GlowErr>;
    /// Пауза на ms миллисекунд (симуляция — ничего, устройство — thread::sleep).
    fn on_wait(&mut self, ms: u64) -> Result<(), GlowErr>;
}

pub struct Interpreter<'a, S: Sink> {
    leds: Vec<Led>, time_ms: u64, sink: &'a mut S,
}

impl<'a, S: Sink> Interpreter<'a, S> {
    pub fn new(n: usize, sink: &'a mut S) -> Self {
          Interpreter {
            leds: vec![Led::default(); n],
            time_ms: 0,
            sink,
        }
    }

    pub fn run(&mut self, p: &Program) -> Result<u64, GlowErr> {
        let all: Vec<usize> = (0..self.leds.len()).collect();
        self.sink.on_change(0, &self.leds, &all)?;      // начальное состояние (строки "0ms: ..." в трассе)
        self.exec_block(&p.body)?;
        Ok(self.time_ms)                                 // время завершения
    }

    fn exec_block(&mut self, body: &[Stmt]) -> Result<(), GlowErr> {
        for s in body { self.exec(s)?; }
        Ok(())
    }

    fn indices(&self, t: Target) -> Vec<usize> {
        match t { Target::All => (0..self.leds.len()).collect(), Target::Led(i) => vec![i as usize] }
    }

    fn exec(&mut self, s: &Stmt) -> Result<(), GlowErr> {
        match &s.kind {
            StmtKind::SetColor { target, color } => {
                let idx = self.indices(*target);
                for &i in &idx { self.leds[i].color = *color; }
                self.sink.on_change(self.time_ms, &self.leds, &idx)?;
            }
           
            StmtKind::Wait { value, unit } => {
                let ms = match unit { TimeUnit::Ms => *value, TimeUnit::S => value * 1000 };
                self.sink.on_wait(ms)?;
                self.time_ms += ms;
            }
            StmtKind::Repeat { count, body } => {
                for _ in 0..*count { self.exec_block(body)?; }  // count == 0 -> тело не исполняется
            }
            StmtKind::SetBrightness { target, value } => {
                let idx = self.indices(*target);
                for &i in &idx { self.leds[i].brightness = *value as u8; }
                self.sink.on_change(self.time_ms, &self.leds, &idx)?;
            }
            StmtKind::On(target) => {
                let idx = self.indices(*target);
                for &i in &idx { self.leds[i].on = true; }
                self.sink.on_change(self.time_ms, &self.leds, &idx)?;
            }
            StmtKind::Off(target) => {
                let idx = self.indices(*target);
                for &i in &idx { self.leds[i].on = false; }
                self.sink.on_change(self.time_ms, &self.leds, &idx)?;
            }
        }
        Ok(())
    }
}