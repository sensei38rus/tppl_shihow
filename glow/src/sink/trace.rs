use crate::interpreter::Sink;
use crate::led::Led;
use crate::error::GlowErr;

pub struct TraceSink { pub lines: Vec<String> }

impl Sink for TraceSink {
    fn on_change(&mut self, t: u64, leds: &[Led], changed: &[usize]) -> Result<(), GlowErr> {
        for &i in changed {
            let l = &leds[i];
            self.lines.push(format!("{}ms: LED {} {}, color #{:02X}{:02X}{:02X}, brightness {}%",
                t, i, if l.on {"on"} else {"off"}, l.color.0, l.color.1, l.color.2, l.brightness));
        }
        Ok(())
    }
    fn on_wait(&mut self, _ms: u64) -> Result<(), GlowErr> { Ok(()) }
}