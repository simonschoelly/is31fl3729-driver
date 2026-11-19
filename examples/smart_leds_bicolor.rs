// This example drives an 8×8 matrix of red-green bi-color LEDs (64 pixels, 128 LEDs total).
// We use `smart-leds-fx` to create an interesting effect.
//
// Each pixel uses two consecutive CS lines (red, then green) on one SW line, so we configure
// SW = 8 and CS = 16 with `color_map::RedGreen` and the default `Interleaved` layout.

use embedded_hal::{delay::DelayNs, i2c::I2c};
use is31fl3729_driver::{Address, Error, IS31FL3729, color_map};
use smart_leds_fx::{
    StripFx,
    effect::Effect,
    utils::{BLACK, GREEN, RED},
};
use smart_leds_trait::SmartLedsWrite;

#[allow(dead_code)]
fn run_example<I2C: I2c>(i2c: I2C, mut delay: impl DelayNs) -> Result<(), Error<I2C::Error>> {
    let address = Address::AdGnd; // AD is connected to GND.

    // With R_ISET = 10 kOhm this gives 17.1 mA peak for red (odd CS) and 8.6 mA peak for green (even CS).
    let global_current = 64;
    // LEDs of different colors might have different perceived brightness
    let current_red = 128;
    let current_green = 64;
    let sink_currents = core::array::from_fn(|i| [current_red, current_green][i % 2]);

    let mut matrix = IS31FL3729::<_, 8, 16>::new(i2c, address, global_current, sink_currents)?;
    let mut strip = matrix.as_strip(color_map::RedGreen);
    strip.enable()?;

    let mut fx = StripFx::<64>::new(255);
    fx.set_effect(0, Effect::TwinkleFox);
    fx.set_colors(0, [RED, BLACK, GREEN]);

    let speed = 50;
    let mut now_ms = 0u64;
    loop {
        if fx.service(now_ms) {
            strip.write(fx.iter())?;
            // flush is called automatically on write
        }
        delay.delay_ms(speed);
        now_ms = now_ms.wrapping_add(speed as u64);
    }
}

fn main() {
    // Set up an embedded_hal::i2c::I2c bus and embedded_hal::delay::DelayNs;
    // Then use run_example(i2c, delay)
}
