use glow::ast::Rgb;
use glow::led::Led;
use glow::protocol::{encode_frame, FRAME_LEDS};

fn led(on: bool, c: (u8, u8, u8), b: u8) -> Led {
    Led { on, color: Rgb(c.0, c.1, c.2), brightness: b }
}

#[test]
fn test_frame_length_and_format() {
    let f = encode_frame(&[Led::default(); 8]);
    assert_eq!(f.len(), 1 + FRAME_LEDS * 6 + 1); // 'F' + цвета + '\n'
    assert!(f.starts_with('F') && f.ends_with('\n'));
    assert!(f[1..f.len() - 1].chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn test_first_led_red_example_from_task() {
    let mut leds = [Led::default(); 8];
    leds[0] = led(true, (255, 0, 0), 100);
    assert_eq!(encode_frame(&leds), format!("FFF0000{}\n", "0".repeat(42)));
}

#[test]
fn test_off_led_is_black_even_with_color() {
    let leds = [led(false, (255, 255, 255), 100); 8];
    assert_eq!(encode_frame(&leds), format!("F{}\n", "0".repeat(48)));
}

#[test]
fn test_fewer_leds_than_frame_are_padded_with_black() {
    let f = encode_frame(&[led(true, (1, 2, 3), 100)]);
    assert_eq!(f, format!("F010203{}\n", "0".repeat(42)));
}

#[test]
fn test_brightness_scaling_ceil() {
    // ceil(255*50/100)=128=0x80, ceil(128*50/100)=64=0x40, 0 -> 0
    let f = encode_frame(&[led(true, (255, 128, 0), 50)]);
    assert!(f.starts_with("F804000"));
}

#[test]
fn test_brightness_extremes() {
    assert!(encode_frame(&[led(true, (255, 255, 255), 0)]).starts_with("F000000"));
    assert!(encode_frame(&[led(true, (255, 255, 255), 100)]).starts_with("FFFFFFF"));
    assert!(encode_frame(&[led(true, (1, 1, 1), 1)]).starts_with("F010101")); // ceil(0.01)=1
}

#[test]
fn test_hex_is_uppercase_two_digits() {
    let f = encode_frame(&[led(true, (10, 11, 12), 100)]);
    assert!(f.starts_with("F0A0B0C"));
}