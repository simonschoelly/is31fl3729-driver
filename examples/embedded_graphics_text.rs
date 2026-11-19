// This example shows how to draw text on an 8×8 1088AS LED matrix using embedded-graphics.
//
// The 1088AS has 8 anodes and 8 cathodes, therefore we use SW = 8 and CS = 8.
// Unfortunately, the pins are not arranged in a logical order, so one should study the datasheet
// on how to wire them correctly: https://www.datasheetcafe.com/1088as-datasheet-matrix-led-display/.

use embedded_graphics::{
    Drawable,
    geometry::Dimensions,
    mono_font::{MonoTextStyle, ascii::FONT_4X6},
    pixelcolor::{Gray8, GrayColor},
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};
use embedded_hal_async::i2c::I2c;
use is31fl3729_driver::{Address, Error, IS31FL3729Async, color_map};

#[allow(dead_code)]
async fn run_example<I2C: I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
    let address = Address::AdGnd; // AD is connected to GND.

    // With R_ISET = 10 kOhm this results in a peak current of 17.1 mA per LED.
    let global_current = 64;
    let sink_currents = [128; 8];

    let mut matrix = IS31FL3729Async::<_, 8, 8>::new(i2c, address, global_current, sink_currents)?;
    let mut display = matrix.as_display(color_map::Luma);

    let character_style = MonoTextStyle::new(&FONT_4X6, Gray8::WHITE);
    let text_style = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Middle)
        .build();
    Text::with_text_style(
        "Hi",
        display.bounding_box().center(),
        character_style,
        text_style,
    )
    .draw(&mut display)?;

    display.flush().await?;
    display.enable().await
}

fn main() {
    // Set up the I2C bus from your embedded_hal_async::i2c::I2c;
    // Then call run_example(i2c).await in your async runtime
}
