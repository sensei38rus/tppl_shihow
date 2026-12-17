use crate::led::Led;
pub const FRAME_LEDS: usize = 8; // сверить с simulator.py!

pub fn encode_frame(leds: &[Led]) -> String {
    let mut s = String::from("F");
    for i in 0..FRAME_LEDS {
        let c = leds.get(i).map(|l| l.effective()).unwrap_or(crate::ast::Rgb(0,0,0));
        s.push_str(&format!("{:02X}{:02X}{:02X}", c.0, c.1, c.2));
    }
    s.push('\n');
    s
}