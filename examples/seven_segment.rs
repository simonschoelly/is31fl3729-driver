// This example shows how to run a single 5161AS 7-segment display.
// It uses a common-cathode layout with a single cathode and 8 anodes.
// This means we use the IS31FL3729 driver with SW == 8 and CS == 1.
// The code can easily be extended to up to 16 displays by increasing CS.
//
// The datasheet can be found at https://www.xlitx.com/datasheet/5161AS.pdf.
//
//
// Here we map the pins from the datasheet as follows:
// Pin 1  (E)  -> sw 1
// Pin 2  (D)  -> sw 2
// Pin 3       -> cs 1
// Pin 4  (C)  -> sw 3
// Pin 5  (DP) -> sw 4
// Pin 6  (B)  -> sw 5
// Pin 7  (A)  -> sw 6
// Pin 8       -> internally connected to Pin 3, so we can ignore it
// Pin 9  (F)  -> sw 7
// Pin 10 (G)  -> sw 8

use embedded_hal::i2c::I2c;
use is31fl3729_driver::{Address, Error, IS31FL3729, OutOfBoundsError};

// G, F, A, B, DP, C, D, E
const DIGITS: [u8; 10] = [
    0b01110111, // 0
    0b00010100, // 1
    0b10110011, // 2
    0b10110110, // 3
    0b11010100, // 4
    0b11100110, // 5
    0b11100111, // 6
    0b00110100, // 7
    0b11110111, // 8
    0b11110110, // 9
];

type Matrix<I2C> = IS31FL3729<I2C, 8, 1>;

fn set_digit(
    matrix: &mut Matrix<impl I2c>,
    digit: u8,
    dot: bool,
    brightness: u8,
) -> Result<(), OutOfBoundsError> {
    let led_mask = DIGITS[digit as usize] | ((dot as u8) << 3);

    for i in 0..=7 {
        let set_led = (led_mask >> i) & 1 == 1;
        let sw: u8 = i + 1;
        let brightness = if set_led { brightness } else { 0 };
        matrix.set_led(sw, 1, brightness)?
    }
    Ok(())
}

#[allow(dead_code)]
fn run_example<I2C: I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
    let address = Address::AdGnd; // AD is connected to GND.

    // With the resistor R_ISET = 10 kOhm this results in a peak current of 17.1 mA per LED.
    let global_current = 64;
    let sink_currents = [128];

    let mut matrix = Matrix::new(i2c, address, global_current, sink_currents)?;

    set_digit(&mut matrix, 7, false, 128)?;
    matrix.flush()?;

    matrix.enable()
}

fn main() {
    // Set up the I2C bus from your embedded_hal::i2c::I2c;
    // Then use run_example(i2c)
}
