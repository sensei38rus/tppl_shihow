use std::{fs::{File, OpenOptions}, io::{BufRead, BufReader, Write}, thread, time::Duration};
use crate::interpreter::Sink;
use crate::led::Led;
use crate::error::GlowErr;

pub struct DeviceSink { writer: File, reader: BufReader<File> }

impl DeviceSink {
     fn read_reply(&mut self) -> Result<String, GlowErr> {
        loop {
            let mut resp = String::new();
            let n = self
                .reader
                .read_line(&mut resp)
                .map_err(|e| GlowErr::Device(e.to_string()))?;
            if n == 0 {
                return Err(GlowErr::Device("устройство закрыло соединение".to_string()));
            }
            let resp = resp.trim();
            if resp == "READY" {
                continue; // приветствие симулятора
            }
            return Ok(resp.to_string());
        }
    }
    pub fn open(path: &str) -> Result<Self, GlowErr> {
        let f = OpenOptions::new().read(true).write(true).open(path)
            .map_err(|e| GlowErr::Device(format!("не удалось открыть {}: {}", path, e)))?;
        let r = f.try_clone().map_err(|e| GlowErr::Device(e.to_string()))?;
        Ok(Self { writer: f, reader: BufReader::new(r) })
    }
}

impl Sink for DeviceSink {
   fn on_change(&mut self, _t: u64, leds: &[Led], _c: &[usize]) -> Result<(), GlowErr> {
    let frame = crate::protocol::encode_frame(leds);
    self.writer
        .write_all(frame.as_bytes())
        .and_then(|_| self.writer.flush())
        .map_err(|e| GlowErr::Device(e.to_string()))?;
    match self.read_reply()?.as_str() {
        "OK" => Ok(()),
        other => Err(GlowErr::Device(format!("устройство ответило '{}'", other))),
    }
}
    fn on_wait(&mut self, ms: u64) -> Result<(), GlowErr> {
        thread::sleep(Duration::from_millis(ms)); Ok(())
    }
}