pub mod trace;
pub mod device;

use crate::error::GlowErr;
use crate::led::Led;
pub trait Sink {
    /// Состояние изменилось в момент time_ms; changed — индексы затронутых светодиодов.
    fn on_change(&mut self, time_ms: u64, leds: &[Led], changed: &[usize]) -> Result<(), GlowErr>;
    /// Пауза на ms миллисекунд (симуляция — ничего, устройство — thread::sleep).
    fn on_wait(&mut self, ms: u64) -> Result<(), GlowErr>;
}
