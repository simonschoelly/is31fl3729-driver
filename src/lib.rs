//! Driver for the [Lumissil IS31FL3729 LED matrix IC](https://www.lumissil.com/productsdetail/IS31FL3729.html).
//!
//! `no_std`, built on [embedded-hal](https://docs.rs/embedded-hal) 1.0.
//!
//! # Quick Start
//! - Study the [examples](#examples).
//! - High-level buffered driver [`IS31FL3729`] and [`IS31FL3729Async`].
//! - Low-level register driver [`low_level::RegisterDriver`] and [`low_level::RegisterDriverAsync`].
//!
//! # Terminology
//! - *LED*: A single (monochromatic) LED.
//! - *Pixel*: A pixel consists of multiple LEDs of different colors. For example, an RGB pixel
//!     on a WS2812B LED strip light.
//! - *SW*: The *switches* (anodes) on the IC.
//! - *CS*: The *current sinks* (cathodes) on the IC.
//!
//! # Feature Flags
//!
//! The following features can be enabled:
//! - `async`: Async variants [`IS31FL3729Async`], [`low_level::RegisterDriverAsync`], [`DisplayAsync`] and [`StripAsync`].
//! - `defmt`: Formatting with [defmt](https://docs.rs/defmt) for public error and data types.
//! - `embedded-graphics`: Write pixels on a two-dimensional [DrawTarget](https://docs.rs/embedded-graphics/latest/embedded_graphics/draw_target/trait.DrawTarget.html) from [embedded-graphics](https://docs.rs/embedded-graphics). Enables the [`IS31FL3729::as_display`] method.
//! - `smart-leds`: Write pixels as if they were a smart LED strip defined by [SmartLedsWrite](https://docs.rs/smart-leds/latest/smart_leds/trait.SmartLedsWrite.html) and [SmartLedsWriteAsync](https://docs.rs/smart-leds/latest/smart_leds/trait.SmartLedsWriteAsync.html) from [smart-leds](https://docs.rs/smart-leds). Enables the [`IS31FL3729::as_strip`] method.
//!
//! # Examples
//!
//! ## 7-segment display
//!
//! ```rust
#![doc = include_str!("../examples/seven_segment.rs")]
//! ```
#![cfg_attr(
    all(feature = "async", feature = "embedded-graphics"),
    doc = "\n## embedded-graphics text\n\n```rust\n",
    doc = include_str!("../examples/embedded_graphics_text.rs"),
    doc = "\n```"
)]
#![cfg_attr(
    feature = "smart-leds",
    doc = "\n## smart-leds bi-color\n\n```rust\n",
    doc = include_str!("../examples/smart_leds_bicolor.rs"),
    doc = "\n```"
)]
#![cfg_attr(not(test), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    not(all(
        feature = "async",
        feature = "embedded-graphics",
        feature = "smart-leds"
    )),
    allow(rustdoc::broken_intra_doc_links)
)]

#[cfg(any(feature = "embedded-graphics", feature = "smart-leds"))]
pub mod color_map;

#[cfg(feature = "embedded-graphics")]
pub mod embedded_graphics;
pub mod low_level;

#[cfg(feature = "smart-leds")]
pub mod smart_leds;

#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as I2cAsync;

#[cfg(feature = "embedded-graphics")]
use embedded_graphics::Display;

#[cfg(all(feature = "async", feature = "embedded-graphics"))]
use crate::embedded_graphics::DisplayAsync;

#[cfg(feature = "smart-leds")]
use crate::smart_leds::{Interleaved, Strip};

#[cfg(all(feature = "async", feature = "smart-leds"))]
use crate::smart_leds::StripAsync;

#[doc(inline)]
pub use low_level::{
    Address, Error, LogicLevel, OutOfBoundsError, PhaseDelay, PullResistor, PwmFrequency,
    SpreadSpectrumCycleTime, SpreadSpectrumRange,
};

use crate::low_level::{
    Configuration, MAX_GLOBAL_CURRENT, OpenShortDetection, PhasePullResistors, ScanRows,
};

#[cfg(feature = "embedded-graphics")]
use embedded_graphics_core::pixelcolor::PixelColor;

use embedded_hal::i2c::I2c;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DirtyRange {
    start: u8,
    end: u8,
}

impl DirtyRange {
    const EMPTY: Self = Self {
        start: u8::MAX,
        end: 0,
    };

    const fn full(len: usize) -> Self {
        Self {
            start: 0,
            end: len as u8,
        }
    }

    const fn is_empty(self) -> bool {
        self.start >= self.end
    }

    fn include(&mut self, idx: u8) {
        self.start = self.start.min(idx);
        self.end = self.end.max(idx + 1);
    }
}

/// Spread spectrum modulation settings for [`Config`].
///
/// Modulates the PWM frequency to reduce electromagnetic interference (EMI).
///
/// # See also
/// - [`Config::spread_spectrum`]
/// - [`SpreadSpectrumRange`]
/// - [`SpreadSpectrumCycleTime`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SpreadSpectrum {
    /// Frequency deviation range. Defaults to [`SpreadSpectrumRange::Percent_5`].
    pub range: SpreadSpectrumRange,
    /// Modulation cycle period. Defaults to [`SpreadSpectrumCycleTime::Us_1980`].
    pub cycle_time: SpreadSpectrumCycleTime,
}

/// Hardware configuration for [`IS31FL3729`] and [`IS31FL3729Async`].
///
/// Defaults match the IC's power-on reset values. Pass to [`IS31FL3729::with_config`] or
/// [`IS31FL3729Async::with_config`] with `..Default::default()` to override only the settings
/// you need.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// Voltage threshold for the IC's logic inputs (I2C and SDB). Defaults to [`LogicLevel::Low`].
    pub logic_level: LogicLevel,
    /// Pull-down resistor on SW lines for de-ghosting. Defaults to [`PullResistor::OffTime_kOhm_2`].
    pub sw_pull_down: PullResistor,
    /// Pull-up resistor on CS lines for de-ghosting. Defaults to [`PullResistor::OffTime_kOhm_2`].
    pub cs_pull_up: PullResistor,
    /// PWM phase delay. Defaults to [`PhaseDelay::Degrees_0`].
    pub phase_delay: PhaseDelay,
    /// PWM frequency. Higher values reduce flicker at the cost of power. Defaults to [`PwmFrequency::KHz_32`].
    pub pwm_frequency: PwmFrequency,
    /// Spread spectrum modulation to reduce EMI, or `None` to disable (default).
    pub spread_spectrum: Option<SpreadSpectrum>,
}

/// High-level buffered matrix driver.
///
/// After creating a matrix, set the individual LEDs in the buffer with [`set_led`](Self::set_led) and
/// then write them all together with [`flush`](Self::flush). One also has to call [`enable`](Self::enable)
/// to actually enable the LEDs.
///
/// # Type parameters
/// - `I2C`: Type of the [embedded-hal](https://docs.rs/embedded-hal) I2C bus.
/// - `SW`: The number of SW current outputs.
/// - `CS`: The number of CS current sinks.
///
/// `SW` must be in `2..=9` and `CS` in `1..=16`; if `SW == 9`, `CS` must be at most `15`.
///
/// # Example
/// ```rust
/// # use is31fl3729_driver::Error;
/// # fn example<I2C: embedded_hal::i2c::I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
/// use is31fl3729_driver::{Address, IS31FL3729};
///
/// // 4 SW × 8 CS, low global and sink currents to start with.
/// let global_current = 10;
/// let sink_currents = [16; 8];
/// let mut matrix = IS31FL3729::<_, 4, 8>::new(i2c, Address::AdGnd, global_current, sink_currents)?;
/// matrix.enable()?;
///
/// matrix.set_led(1, 1, 255)?; // SW1, CS1
/// matrix.set_led(2, 3, 128)?; // SW2, CS3
/// matrix.flush()?;
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// - [`Config`]
/// - [`low_level::RegisterDriver`]
/// - [7-segment display example](crate#7-segment-display)
#[cfg_attr(
    feature = "smart-leds",
    doc = "- [smart-leds bi-color example](crate#smart-leds-bi-color)"
)]
#[derive(Debug)]
pub struct IS31FL3729<I2C, const SW: usize, const CS: usize> {
    register_driver: low_level::RegisterDriver<I2C>,
    global_current: u8,
    sink_currents: [u8; CS],
    config: Config,
    buffer: [[u8; 16]; SW],
    dirty_ranges: [DirtyRange; SW],
    enabled: bool,
    needs_init: bool,
}

/// Async high-level buffered matrix driver.
///
/// Requires the `async` feature.
///
/// After creating a matrix, set the individual LEDs in the buffer with [`set_led`](Self::set_led) and
/// then write them all together with [`flush`](Self::flush). One also has to call [`enable`](Self::enable)
/// to actually enable the LEDs.
///
/// # Type parameters
/// - `I2C`: Type of the [embedded-hal-async](https://docs.rs/embedded-hal-async) I2C bus.
/// - `SW`: The number of SW current outputs.
/// - `CS`: The number of CS current sinks.
///
/// `SW` must be in `2..=9` and `CS` in `1..=16`; if `SW == 9`, `CS` must be at most `15`
/// (checked at compile time in [`new`](Self::new)).
///
/// # Example
/// ```rust
/// # use is31fl3729_driver::Error;
/// # async fn example<I2C: embedded_hal_async::i2c::I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
/// use is31fl3729_driver::{Address, IS31FL3729Async};
///
/// // 4 SW × 8 CS, low global and sink currents to start with.
/// let global_current = 10;
/// let sink_currents = [16; 8];
/// let mut matrix = IS31FL3729Async::<_, 4, 8>::new(i2c, Address::AdGnd, global_current, sink_currents)?;
/// matrix.enable().await?;
///
/// matrix.set_led(1, 1, 255)?; // SW1, CS1
/// matrix.set_led(2, 3, 128)?; // SW2, CS3
/// matrix.flush().await?;
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// - [`Config`]
/// - [`low_level::RegisterDriverAsync`]
#[cfg_attr(
    feature = "embedded-graphics",
    doc = "- [embedded-graphics text example](crate#embedded-graphics-text)"
)]
#[cfg(feature = "async")]
#[derive(Debug)]
pub struct IS31FL3729Async<I2C, const SW: usize, const CS: usize> {
    register_driver: low_level::RegisterDriverAsync<I2C>,
    global_current: u8,
    sink_currents: [u8; CS],
    config: Config,
    buffer: [[u8; 16]; SW],
    dirty_ranges: [DirtyRange; SW],
    enabled: bool,
    needs_init: bool,
}

#[maybe_async_cfg::maybe(
    idents(
        I2c(sync, async = "I2cAsync"),
        IS31FL3729(sync, async = "IS31FL3729Async"),
        RegisterDriver(sync, async = "RegisterDriverAsync"),
        Strip(sync, async = "StripAsync", feature = "smart-leds"),
        Display(sync, async = "DisplayAsync", feature = "embedded-graphics"),
    ),
    sync(keep_self),
    async(feature = "async")
)]
impl<I2C: I2c, const SW: usize, const CS: usize> IS31FL3729<I2C, SW, CS> {
    /// Creates a new driver with default [`Config`] without talking to the IC yet.
    ///
    /// The IC starts in software shudown, which means that values can be written but
    /// the LEDs are not on until [`enable`](Self::enable) is used.
    ///
    /// The current for each LED is a product of `global_current` (up to 64) and `sink_current`
    /// which can be specified separately for each CS line.
    ///
    /// # See also
    /// * [`with_config`](Self::with_config)
    /// * [`enable`](Self::enable)
    /// * [`disable`](Self::disable)
    /// * [`reset`](Self::reset).
    pub fn new(
        i2c: I2C,
        address: Address,
        global_current: u8,
        sink_currents: [u8; CS],
    ) -> Result<Self, OutOfBoundsError> {
        Self::with_config(
            i2c,
            address,
            global_current,
            sink_currents,
            Config::default(),
        )
    }

    /// Like [`new`](Self::new), with a custom [`Config`].
    pub fn with_config(
        i2c: I2C,
        address: Address,
        global_current: u8,
        sink_currents: [u8; CS],
        config: Config,
    ) -> Result<Self, OutOfBoundsError> {
        const {
            assert!(SW >= 2 && SW <= 9, "SW must be 2..=9");
            assert!(CS >= 1 && CS <= 16, "CS must be 1..=16");
            assert!(
                SW < 9 || CS <= 15,
                "with SW = 9, pin SW9/CS16 is SW9, so CS must be <= 15"
            );
        };

        if global_current > MAX_GLOBAL_CURRENT {
            return Err(OutOfBoundsError);
        }

        Ok(Self {
            register_driver: low_level::RegisterDriver::new(i2c, address),
            global_current,
            sink_currents,
            config,
            buffer: [[0; 16]; SW],
            dirty_ranges: [DirtyRange::full(CS); SW],
            enabled: false,
            needs_init: true,
        })
    }

    /// Resets the IC and clears the buffer.
    ///
    /// The IC returns to software shutdown; currents, scan rows, and [`Config`] are re-applied on
    /// the next [`enable`](Self::enable).
    ///
    /// See also [`clear_all`](Self::clear_all).
    pub async fn reset(&mut self) -> Result<(), Error<I2C::Error>> {
        // Only after the chip reset worked, or buffer and chip would disagree.
        self.register_driver.reset().await?;

        self.buffer.as_flattened_mut().fill(0);
        self.dirty_ranges.fill(DirtyRange::EMPTY);
        self.enabled = false;
        self.needs_init = true;

        Ok(())
    }

    /// Turns the LEDs on the matrix on. LED values can be written before this, but nothing lights
    /// up until enabled.
    ///
    /// See also [`disable`](Self::disable).
    pub async fn enable(&mut self) -> Result<(), Error<I2C::Error>> {
        if self.needs_init {
            return self.init().await;
        }
        if !self.enabled {
            self.register_driver
                .set_configuration(self.configuration(true))
                .await?;
            self.enabled = true;
        }
        Ok(())
    }

    /// Turns the LEDs on the matrix off. LED values can still be written after this.
    ///
    /// See also [`enable`](Self::enable).
    pub async fn disable(&mut self) -> Result<(), Error<I2C::Error>> {
        if self.enabled {
            self.register_driver
                .set_configuration(self.configuration(false))
                .await?;
            self.enabled = false;
        }
        Ok(())
    }

    /// The number of LEDs that can be controlled by this driver. Simply (`SW` × `CS`).
    pub fn num_leds(&self) -> u8 {
        (SW * CS) as u8
    }

    /// Sets the brightness (PWM) of an LED by the switch `sw` and current sink `cs`.
    /// In order to be consistent with the datasheet, this function is one-based, i.e.
    /// `sw` must be in the range `1..=SW` and `cs` in the range `1..=CS`. Returns [`OutOfBoundsError`]
    /// if this is not the case.
    ///
    /// This driver uses a buffer. To see the effect of setting an LED, you have to call
    /// [`flush`](Self::flush).
    ///
    /// Also, don't forget to enable the matrix with [`enable`](Self::enable).
    ///
    /// See also [`clear_all`](Self::clear_all).
    pub fn set_led(&mut self, sw: u8, cs: u8, brightness: u8) -> Result<(), OutOfBoundsError> {
        if !(1..=SW as u8).contains(&sw) {
            return Err(OutOfBoundsError);
        }
        if !(1..=CS as u8).contains(&cs) {
            return Err(OutOfBoundsError);
        }
        let sw = sw - 1;
        let cs = cs - 1;
        if self.buffer[sw as usize][cs as usize] != brightness {
            self.dirty_ranges[sw as usize].include(cs);
            self.buffer[sw as usize][cs as usize] = brightness;
        }
        Ok(())
    }

    /// Sets the brightness of all LEDs on the matrix to 0 (off) in the buffer.
    ///
    /// To see the effect, call [`flush`](Self::flush).
    ///
    /// See also [`set_led`](Self::set_led) and [`reset`](Self::reset).
    pub fn clear_all(&mut self) {
        for sw in 0..SW {
            for cs in 0..CS {
                if self.buffer[sw][cs] != 0 {
                    self.dirty_ranges[sw].include(cs as u8);
                    self.buffer[sw][cs] = 0;
                }
            }
        }
    }

    /// Flushes pending buffer changes to the IC in a single I2C transfer.
    ///
    /// See also [`set_led`](Self::set_led) and [`clear_all`](Self::clear_all).
    pub async fn flush(&mut self) -> Result<(), Error<I2C::Error>> {
        let Some((first_sw, first_range)) = self
            .dirty_ranges
            .iter()
            .enumerate()
            .find(|(_, r)| !r.is_empty())
        else {
            return Ok(());
        };
        let (last_sw, last_range) = self
            .dirty_ranges
            .iter()
            .enumerate()
            .rev()
            .find(|(_, r)| !r.is_empty())
            .unwrap();

        let start = (first_sw as u8) * 16 + first_range.start;
        let end = (last_sw as u8) * 16 + last_range.end;

        self.register_driver
            .set_pwm_bulk(
                start,
                &self.buffer.as_flattened()[(start as usize)..(end as usize)],
            )
            .await?;

        self.dirty_ranges.fill(DirtyRange::EMPTY);
        Ok(())
    }

    /// Consumes the driver and returns the I2C bus.
    ///
    /// See also [`new`](Self::new).
    pub fn release(self) -> I2C {
        self.register_driver.release()
    }

    /// An [embedded-graphics](https://docs.rs/embedded-graphics) draw target on this matrix; `color_map` turns each color into `LEDS_PER_PIXEL` LEDs.
    ///
    /// Drawing only updates the buffer; call [`Display::flush`] on the returned display to send changes to the IC.
    ///
    /// See also [`as_display_with_layout`](Self::as_display_with_layout).
    #[cfg(feature = "embedded-graphics")]
    pub fn as_display<
        const LEDS_PER_PIXEL: usize,
        M: embedded_graphics::ColorMap<C, LEDS_PER_PIXEL>,
        C: PixelColor,
    >(
        &mut self,
        color_map: M,
    ) -> Display<
        '_,
        I2C,
        SW,
        CS,
        LEDS_PER_PIXEL,
        C,
        M,
        embedded_graphics::Interleaved<LEDS_PER_PIXEL, SW, CS>,
    > {
        Display::new(self, color_map)
    }

    /// Like [`as_display`](Self::as_display), with a custom [`Layout`](embedded_graphics::Layout).
    #[cfg(feature = "embedded-graphics")]
    pub fn as_display_with_layout<
        const LEDS_PER_PIXEL: usize,
        M: embedded_graphics::ColorMap<C, LEDS_PER_PIXEL>,
        C: PixelColor,
        L: embedded_graphics::Layout<LEDS_PER_PIXEL>,
    >(
        &mut self,
        color_map: M,
        layout: L,
    ) -> Display<'_, I2C, SW, CS, LEDS_PER_PIXEL, C, M, L> {
        Display::with_layout(self, color_map, layout)
    }

    /// A [smart-leds](https://docs.rs/smart-leds) strip on this matrix; `color_map` turns each color into `LEDS_PER_PIXEL` LEDs.
    ///
    /// Writing to the strip flushes changes to the IC automatically.
    ///
    /// See also [`as_strip_with_layout`](Self::as_strip_with_layout).
    #[cfg(feature = "smart-leds")]
    pub fn as_strip<const LEDS_PER_PIXEL: usize, M: smart_leds::ColorMap<LEDS_PER_PIXEL>>(
        &mut self,
        color_map: M,
    ) -> Strip<'_, I2C, SW, CS, LEDS_PER_PIXEL, M, Interleaved<LEDS_PER_PIXEL, SW, CS>> {
        Strip::new(self, color_map)
    }

    /// Like [`as_strip`](Self::as_strip), with a custom [`Layout`](smart_leds::Layout).
    #[cfg(feature = "smart-leds")]
    pub fn as_strip_with_layout<
        const LEDS_PER_PIXEL: usize,
        M: smart_leds::ColorMap<LEDS_PER_PIXEL>,
        L: smart_leds::Layout<LEDS_PER_PIXEL>,
    >(
        &mut self,
        color_map: M,
        layout: L,
    ) -> Strip<'_, I2C, SW, CS, LEDS_PER_PIXEL, M, L> {
        Strip::with_layout(self, color_map, layout)
    }

    fn configuration(&self, enabled: bool) -> Configuration {
        let scan_rows = match SW {
            2 => ScanRows::Rows2,
            3 => ScanRows::Rows3,
            4 => ScanRows::Rows4,
            5 => ScanRows::Rows5,
            6 => ScanRows::Rows6,
            7 => ScanRows::Rows7,
            8 => ScanRows::Rows8,
            9 => ScanRows::Rows9,
            _ => unreachable!(),
        };
        Configuration {
            scan_rows,
            open_short_detection: OpenShortDetection::Off,
            logic_level: self.config.logic_level,
            enabled,
        }
    }

    /// Borrows the register-level driver wrapped by this driver. This allows one to read and write
    /// all IC registers, even those not covered by this driver.
    ///
    /// <div class="warning">
    /// Writing to the register level is not synchronized with this driver.
    /// </div>
    pub fn register_driver_mut(&mut self) -> &mut low_level::RegisterDriver<I2C> {
        &mut self.register_driver
    }

    async fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.register_driver
            .set_global_current(self.global_current)
            .await?;
        self.register_driver
            .set_sink_current_bulk(0, &self.sink_currents)
            .await?;
        self.register_driver
            .set_phase_pull_resistors(PhasePullResistors {
                phase_delay: self.config.phase_delay,
                sw_pull_down: self.config.sw_pull_down,
                cs_pull_up: self.config.cs_pull_up,
            })
            .await?;
        self.register_driver
            .set_pwm_frequency(self.config.pwm_frequency)
            .await?;
        let spread_spectrum = match self.config.spread_spectrum {
            Some(SpreadSpectrum { range, cycle_time }) => low_level::SpreadSpectrum {
                enabled: true,
                range,
                cycle_time,
            },
            None => low_level::SpreadSpectrum::default(),
        };
        self.register_driver
            .set_spread_spectrum(spread_spectrum)
            .await?;
        // Write Configuration last so currents and settings are in place before enabling LEDs.
        self.register_driver
            .set_configuration(self.configuration(true))
            .await?;

        self.enabled = true;
        self.needs_init = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // This is mainly because of RustRover
    extern crate std;

    use super::*;

    mod is31fl3729 {
        use super::*;
        use std::vec;

        use embedded_hal_mock::eh1::i2c::{Mock as I2cMock, Transaction};

        fn matrix_3x4<I2C: I2c>(i2c: I2C) -> IS31FL3729<I2C, 3, 4> {
            IS31FL3729::new(i2c, Address::AdGnd, 64, [128; 4]).unwrap()
        }

        fn init_i2c_expectations(
            sw: u8,
            sink_currents: &[u8],
            global_current: u8,
            enabled: bool,
        ) -> [Transaction; 9] {
            let address = 0x34;
            let cfg = ((9 - sw) << 4) | u8::from(enabled);
            [
                Transaction::write(address, vec![0xA1, global_current]),
                Transaction::transaction_start(address),
                Transaction::write(address, vec![0x90]),
                Transaction::write(address, sink_currents.to_vec()),
                Transaction::transaction_end(address),
                Transaction::write(address, vec![0xB0, 0b0011_0011]),
                Transaction::write(address, vec![0xB2, 0b001]),
                Transaction::write(address, vec![0xB1, 0x00]),
                Transaction::write(address, vec![0xA0, cfg]),
            ]
        }

        #[test]
        fn new_no_i2c() {
            let mut i2c = I2cMock::new(&[]);
            IS31FL3729::<_, 2, _>::new(&mut i2c, Address::AdGnd, 64, [128; 1]).unwrap();

            i2c.done();
        }

        #[test]
        fn new_verify_global_current_limit() {
            for global_current in [0, 1, 64, 65, 255] {
                let mut i2c = I2cMock::new(&[]);
                let result =
                    IS31FL3729::<_, 2, _>::new(&mut i2c, Address::AdGnd, global_current, [128; 1]);
                assert_eq!(result.is_ok(), global_current <= 64);
                i2c.done();
            }
        }

        #[test]
        fn set_led_no_i2c() {
            let mut i2c = I2cMock::new(&[]);
            let mut matrix = matrix_3x4(&mut i2c);
            matrix.set_led(1, 1, 10).unwrap();
            matrix.set_led(1, 1, 20).unwrap();
            i2c.done();
        }

        #[test]
        fn flush_only_last_change() {
            let sw = 2;
            let cs = 3;
            let address = 0x34;
            let pwm_register = 0x01;
            let offset = 16 * (sw - 1) + (cs - 1);

            // First flush writes all zeros
            let mut i2c = I2cMock::new(&[
                Transaction::transaction_start(address),
                Transaction::write(address, vec![pwm_register]),
                Transaction::write(address, vec![0; 16 * 2 + 4]),
                Transaction::transaction_end(address),
            ]);
            let mut matrix = matrix_3x4(i2c.clone());
            matrix.flush().unwrap();

            i2c.update_expectations(&[
                Transaction::transaction_start(address),
                Transaction::write(address, vec![pwm_register + offset]),
                Transaction::write(address, vec![2]),
                Transaction::transaction_end(address),
            ]);
            matrix.set_led(sw, cs, 1).unwrap();
            matrix.set_led(sw, cs, 3).unwrap();
            matrix.set_led(sw, cs, 2).unwrap();
            matrix.flush().unwrap();

            i2c.done();
        }

        #[test]
        fn enable_writes_config_only_first_time() {
            let mut i2c = I2cMock::new([]);
            let mut matrix = matrix_3x4(i2c.clone());
            i2c.update_expectations(&init_i2c_expectations(
                3,
                &matrix.sink_currents,
                matrix.global_current,
                true,
            ));

            matrix.enable().unwrap();
            i2c.update_expectations([]);
            matrix.enable().unwrap();
            i2c.done();
        }

        #[test]
        fn reset_causes_next_enable_to_reinit() {
            let mut i2c = I2cMock::new([]);
            let mut matrix = matrix_3x4(i2c.clone());

            i2c.update_expectations(&init_i2c_expectations(
                3,
                &matrix.sink_currents,
                matrix.global_current,
                true,
            ));
            matrix.enable().unwrap();

            i2c.update_expectations(&[Transaction::write(0x34, vec![0xCF, 0xAE])]);
            matrix.reset().unwrap();

            i2c.update_expectations(&init_i2c_expectations(
                3,
                &matrix.sink_currents,
                matrix.global_current,
                true,
            ));
            matrix.enable().unwrap();
            i2c.done();
        }
    }
}
