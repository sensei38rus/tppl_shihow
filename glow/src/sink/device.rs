use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::thread;
use std::time::{Duration, Instant};
use serialport::SerialPort;
use super::Sink;
use crate::error::GlowErr;
use crate::led::Led;

pub const DEFAULT_BAUD: u32 = 115_200;

pub struct DeviceSink {
    writer: Box<dyn SerialPort>,
    reader: BufReader<Box<dyn SerialPort>>,
}

impl DeviceSink {
    pub fn open(path: &str, baud_rate: u32, startup_wait: Duration, timeout: Duration) -> Result<Self, GlowErr> {
        let err = |e: serialport::Error| {
            GlowErr::Device(format!("не удалось открыть {}: {}", path, e))
        };

        let mut port = serialport::new(path, baud_rate)
            .timeout(Duration::from_millis(200))
            .open()
            .map_err(err)?;

      
        let deadline = Instant::now() + startup_wait;
        let mut buf = [0u8; 256];
        let mut got_any = false;
        while Instant::now() < deadline {
            match port.read(&mut buf) {
                Ok(0) => break,
                Ok(_) => got_any = true,
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    if got_any { break; }
                }
                Err(_) => break,
            }
        }

       
        port.set_timeout(timeout).map_err(err)?;
        let reader = port.try_clone().map_err(err)?;
        Ok(Self { writer: port, reader: BufReader::new(reader) })
    }

      fn read_reply(&mut self) -> Result<String, GlowErr> {
        loop {
            let mut resp = String::new();
            let n = self
                .reader
                .read_line(&mut resp)
                .map_err(|e| match e.kind() {
                        ErrorKind::TimedOut => GlowErr::Device("устройство не ответило вовремя".to_string()),
                    _ => GlowErr::Device(e.to_string()),
                    })?;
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
