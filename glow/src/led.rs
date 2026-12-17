use crate::ast::Rgb;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Led { pub on: bool, pub color: Rgb, pub brightness: u8 }

impl Default for Led {
    fn default() -> Self { Led { on: false, color: Rgb(0,0,0), brightness: 100 } }
}

fn scale(c: u8, b: u8) -> u8 { ((c as u32 * b as u32 + 99) / 100) as u8 } // ceil

impl Led {
    pub fn effective(&self) -> Rgb {
        if !self.on { return Rgb(0,0,0); }
        Rgb(scale(self.color.0, self.brightness), scale(self.color.1, self.brightness), scale(self.color.2, self.brightness))
    }
}