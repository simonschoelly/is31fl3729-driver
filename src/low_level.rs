//! Low-level access to the IS31FL3729 IC.
//!
//! Allows unbuffered access to all registers. Registers are not cached.
//!
//! Start here:
//! - [`RegisterDriver`]
//! - [`RegisterDriverAsync`] *(requires the `async` feature)*

use embedded_hal::i2c::{I2c, Operation::Write, SevenBitAddress};

#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as I2cAsync;

/// Error returned by the driver.
///
/// An I2C bus error or [`OutOfBoundsError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum Error<E> {
    /// Underlying I2C bus error.
    I2c(E),
    /// An index, value, or range is out of bounds (see [`OutOfBoundsError`]).
    OutOfBounds,
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::I2c(e) => write!(f, "I2C error: {e:?}"),
            Self::OutOfBounds => f.write_str("index or range out of bounds"),
        }
    }
}

impl<E: core::fmt::Debug> core::error::Error for Error<E> {}

/// An index or range is out of bounds.
///
/// - An LED, CS or SW outside the configured matrix.
/// - A bulk access (offset + length) past the end of a register block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct OutOfBoundsError;

impl core::fmt::Display for OutOfBoundsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("index or range out of bounds")
    }
}

impl core::error::Error for OutOfBoundsError {}

impl<E> From<OutOfBoundsError> for Error<E> {
    fn from(_: OutOfBoundsError) -> Self {
        Error::OutOfBounds
    }
}

impl<E: embedded_hal::i2c::Error> From<E> for Error<E> {
    fn from(e: E) -> Self {
        Error::I2c(e)
    }
}

/// I2C address of the IC.
///
/// Chosen by what the AD pin is connected to, or `Custom` for any other address.
///
/// # See also
/// - [`IS31FL3729::new`](crate::IS31FL3729::new)
/// - [`RegisterDriver::new`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Address {
    /// 0x34
    AdGnd,
    /// 0x35
    AdScl,
    /// 0x36
    AdSda,
    /// 0x37
    AdVcc,
    /// Might be useful if you use an I2C address translator.
    Custom(SevenBitAddress),
}

impl From<Address> for SevenBitAddress {
    fn from(address: Address) -> Self {
        match address {
            Address::AdGnd => 0x34,
            Address::AdScl => 0x35,
            Address::AdSda => 0x36,
            Address::AdVcc => 0x37,
            Address::Custom(address) => address,
        }
    }
}

/// Number of SW rows the IC scans.
///
/// # See also
/// - [`Configuration`]
/// - [`RegisterDriver::set_configuration`]
/// - [`RegisterDriver::read_configuration`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum ScanRows {
    /// All rows are on together. In my experiments it was not clear how exactly setting
    /// the PWM for an LED influences the brightness of all the LEDs in the same row.
    NoScan = 0b1000,
    /// Scan from SW1 - SW2.
    Rows2 = 0b0111,
    /// Scan from SW1 - SW3.
    Rows3 = 0b0110,
    /// Scan from SW1 - SW4.
    Rows4 = 0b0101,
    /// Scan from SW1 - SW5.
    Rows5 = 0b0100,
    /// Scan from SW1 - SW6.
    Rows6 = 0b0011,
    /// Scan from SW1 - SW7.
    Rows7 = 0b0010,
    /// Scan from SW1 - SW8 (default).
    #[default]
    Rows8 = 0b0001,
    /// Scan from SW1 - SW9. In this case only the current sinks CS1 - CS15 can be used.
    Rows9 = 0b0000,
}

/// Which open/short test to run.
///
/// Simply setting this in the configuration is not enough. The process is not well documented
/// in the datasheet. For better understanding, this
/// [document](https://www.lumissil.com/assets/pdf/support/app%20notes/AN-107%20OPEN%20SHORT%20TEST%20FUNCTION%20OF%20IS31FL3743B.pdf)
/// for a similar IC from Lumissil might
/// be helpful.
///
/// # See also
/// - [`Configuration`]
/// - [`RegisterDriver::set_configuration`]
/// - [`RegisterDriver::read_open_short`]
/// - [`OpenShortStatus`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum OpenShortDetection {
    /// Detection disabled (default).
    #[default]
    Off = 0b00,
    /// Detect open LEDs.
    Open = 0b01,
    /// Detect shorted LEDs.
    Short = 0b10,
}

/// Input thresholds of the SDA, SCL, AD and SDB pins.
///
/// # See also
/// - [`Config::logic_level`](crate::Config::logic_level)
/// - [`Configuration`]
/// - [`RegisterDriver::set_configuration`]
/// - [`RegisterDriver::read_configuration`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum LogicLevel {
    /// Logic "1" from 1.4 V, logic "0" up to 0.4 V (default).
    #[default]
    Low = 0,
    /// Logic "1" from 2.4 V, logic "0" up to 0.6 V.
    High = 1,
}

/// Configuration register: scan rows (SW), open/short detection, logic level and enabling/disabling
/// the LEDs.
///
/// # See also
/// - [`RegisterDriver::set_configuration`]
/// - [`RegisterDriver::read_configuration`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Configuration {
    /// Number of SW rows to scan.
    pub scan_rows: ScanRows,
    /// Open/short detection mode.
    pub open_short_detection: OpenShortDetection,
    /// Input logic level threshold.
    pub logic_level: LogicLevel,
    /// `true` for normal operation, `false` for software shutdown.
    pub enabled: bool,
}

/// Highest valid global current.
///
/// # See also
/// - [`IS31FL3729::new`](crate::IS31FL3729::new)
/// - [`RegisterDriver::set_global_current`]
/// - [`RegisterDriver::read_global_current`]
pub const MAX_GLOBAL_CURRENT: u8 = 64;

/// PWM frequency. Use higher values to avoid display flicker.
///
/// # See also
/// - [`Config::pwm_frequency`](crate::Config::pwm_frequency)
/// - [`RegisterDriver::set_pwm_frequency`]
/// - [`RegisterDriver::read_pwm_frequency`]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum PwmFrequency {
    Hz_250 = 0b110,
    Hz_500 = 0b101,
    KHz_1 = 0b100,
    KHz_2 = 0b011,
    KHz_4 = 0b010,
    /// Default.
    #[default]
    KHz_32 = 0b001,
    KHz_55 = 0b000,
    KHz_80 = 0b111,
}

/// PWM phase delay.
///
/// # See also
/// - [`Config::phase_delay`](crate::Config::phase_delay)
/// - [`PhasePullResistors`]
/// - [`RegisterDriver::set_phase_pull_resistors`]
/// - [`RegisterDriver::read_phase_pull_resistors`]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum PhaseDelay {
    /// Default.
    #[default]
    Degrees_0 = 0,
    Degrees_180 = 1,
}

/// Pull resistor values for de-ghosting.
///
/// `OffTime_*` variants enable the resistor only during the SW/CS off-time;
/// `Always_*` variants keep it enabled continuously.
///
/// # See also
/// - [`Config`](crate::Config)
/// - [`PhasePullResistors`]
/// - [`RegisterDriver::set_phase_pull_resistors`]
/// - [`RegisterDriver::read_phase_pull_resistors`]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum PullResistor {
    /// No pull resistor is used.
    Off = 0b000,
    OffTime_Ohm_500 = 0b001,
    OffTime_kOhm_1 = 0b010,
    /// Default.
    #[default]
    OffTime_kOhm_2 = 0b011,
    Always_kOhm_1 = 0b100,
    Always_kOhm_2 = 0b101,
    Always_kOhm_4 = 0b110,
    Always_kOhm_8 = 0b111,
}

impl PullResistor {
    const fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0b000 => Self::Off,
            0b001 => Self::OffTime_Ohm_500,
            0b010 => Self::OffTime_kOhm_1,
            0b011 => Self::OffTime_kOhm_2,
            0b100 => Self::Always_kOhm_1,
            0b101 => Self::Always_kOhm_2,
            0b110 => Self::Always_kOhm_4,
            0b111 => Self::Always_kOhm_8,
            _ => unreachable!(),
        }
    }
}

/// Phase delay (probably for the CS lines) and pull resistors for de-ghosting on the CS and
/// SW lines.
///
/// # See also
/// - [`RegisterDriver::set_phase_pull_resistors`]
/// - [`RegisterDriver::read_phase_pull_resistors`]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PhasePullResistors {
    /// PWM phase delay.
    pub phase_delay: PhaseDelay,
    /// Pull-down resistor on SW lines.
    pub sw_pull_down: PullResistor,
    /// Pull-up resistor on CS lines.
    pub cs_pull_up: PullResistor,
}

/// Frequency deviation of the spread spectrum modulation (±%).
///
/// # See also
/// - [`Config::spread_spectrum`](crate::Config::spread_spectrum)
/// - [`SpreadSpectrum`]
/// - [`RegisterDriver::set_spread_spectrum`]
/// - [`RegisterDriver::read_spread_spectrum`]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum SpreadSpectrumRange {
    #[default]
    Percent_5 = 0b00,
    Percent_15 = 0b01,
    Percent_24 = 0b10,
    Percent_34 = 0b11,
}

/// Period of one spread spectrum modulation cycle.
///
/// # See also
/// - [`Config::spread_spectrum`](crate::Config::spread_spectrum)
/// - [`SpreadSpectrum`]
/// - [`RegisterDriver::set_spread_spectrum`]
/// - [`RegisterDriver::read_spread_spectrum`]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum SpreadSpectrumCycleTime {
    Us_660 = 0b11,
    Us_820 = 0b10,
    Us_1200 = 0b01,
    #[default]
    Us_1980 = 0b00,
}

/// Spread spectrum settings: modulates the PWM frequency to reduce EMI.
///
/// # See also
/// - [`RegisterDriver::set_spread_spectrum`]
/// - [`RegisterDriver::read_spread_spectrum`]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SpreadSpectrum {
    /// Whether spread spectrum modulation is enabled.
    pub enabled: bool,
    /// Frequency deviation range.
    pub range: SpreadSpectrumRange,
    /// Modulation cycle period.
    pub cycle_time: SpreadSpectrumCycleTime,
}

/// Result of an open or short test.
///
/// One bit per LED; a set bit is a fault (open or short, depending on the test that ran).
///
/// # See also
/// - [`RegisterDriver::read_open_short`]
/// - [`OpenShortDetection`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
// Two bytes per SW: B3h = SW1 CS1–CS8, B4h = SW1 CS9–CS16, ...; D0 is the lowest CS.
pub struct OpenShortStatus([u8; 18]);

/// Iterator over faulty `(sw, cs)` LEDs in an [`OpenShortStatus`].
#[derive(Debug, Clone)]
#[must_use]
pub struct OpenShortIter<'a> {
    status: &'a OpenShortStatus,
    next_idx: u8,
}

impl Iterator for OpenShortIter<'_> {
    type Item = (u8, u8);

    fn next(&mut self) -> Option<Self::Item> {
        while self.next_idx < 9 * 16 - 1 {
            let idx = self.next_idx;
            self.next_idx += 1;
            let sw = idx / 16 + 1;
            let cs = idx % 16 + 1;
            if self.status.is_fault(sw, cs) == Ok(true) {
                return Some((sw, cs));
            }
        }
        None
    }
}

impl<'a> IntoIterator for &'a OpenShortStatus {
    type Item = (u8, u8);
    type IntoIter = OpenShortIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl OpenShortStatus {
    /// Whether the LED at `sw` (`1..=9`) and `cs` (`1..=16`, or `1..=15` when `sw == 9`)
    /// reported a fault.
    pub fn is_fault(&self, sw: u8, cs: u8) -> Result<bool, OutOfBoundsError> {
        if !(1..=9).contains(&sw) || !(1..=16).contains(&cs) || (sw == 9 && cs == 16) {
            return Err(OutOfBoundsError);
        }
        let (sw, cs) = (sw as usize - 1, cs as usize - 1);
        Ok(self.0[2 * sw + cs / 8] & (1 << (cs % 8)) != 0)
    }

    /// The faulty LEDs as `(sw, cs)`, one-based, in register order (SW1 CS1, SW1 CS2, …).
    ///
    /// No item means no faults.
    pub fn iter(&self) -> OpenShortIter<'_> {
        OpenShortIter {
            status: self,
            next_idx: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
enum Register {
    Pwm = 0x01,
    Scaling = 0x90,
    Configuration = 0xA0,
    GlobalCurrent = 0xA1,
    PullResistor = 0xB0,
    SpreadSpectrum = 0xB1,
    PwmFrequency = 0xB2,
    OpenShort = 0xB3,
    Reset = 0xCF,
}
impl Register {
    fn bulk_len(self) -> usize {
        match self {
            Self::Pwm => 143,
            Self::Scaling => 16,
            Self::OpenShort => 18,
            _ => 1,
        }
    }
}

/// Register-level driver: one method per register, no buffering.
/// For buffered access to LEDs use [`crate::IS31FL3729`].
///
/// ```rust
/// # use is31fl3729_driver::low_level::Error;
/// # fn example<I2C: embedded_hal::i2c::I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
/// use is31fl3729_driver::low_level::{Address, Configuration, RegisterDriver, ScanRows};
///
/// // A matrix of 4 SW: SW1 - SW4
/// let mut driver = RegisterDriver::new(i2c, Address::AdGnd);
/// driver.set_configuration(Configuration {
///     scan_rows: ScanRows::Rows4,
///     // Could also be enabled later after writing all other values
///     enabled: true,
///     ..Default::default()
/// })?;
/// // Set the global current and the sink currents. Start with low values so that you don't
/// // destroy your LEDs.
/// driver.set_global_current(0x10)?;
/// // Enable the current for the first 8 CS: CS1-CS8
/// driver.set_sink_current_bulk(0, &[0xA0; 8])?;
///
/// // PWM offsets are (SW - 1) × 16 + (CS - 1).
/// driver.set_pwm(0, 255)?; // SW1 CS1
/// driver.set_pwm_bulk(16, &[64, 128, 255])?; // SW2 CS1–CS3
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct RegisterDriver<I2C> {
    i2c: I2C,
    address: Address,
}

/// Async register-level driver: one method per register, no buffering.
/// For buffered access to LEDs use [`crate::IS31FL3729Async`].
///
/// Requires the `async` feature.
///
/// ```rust
/// # use is31fl3729_driver::low_level::Error;
/// # async fn example<I2C: embedded_hal_async::i2c::I2c>(i2c: I2C) -> Result<(), Error<I2C::Error>> {
/// use is31fl3729_driver::low_level::{Address, Configuration, RegisterDriverAsync, ScanRows};
///
/// // A matrix of 4 SW: SW1 - SW4
/// let mut driver = RegisterDriverAsync::new(i2c, Address::AdGnd);
/// driver.set_configuration(Configuration {
///     scan_rows: ScanRows::Rows4,
///     enabled: true,
///     ..Default::default()
/// }).await?;
/// // Set the global current and the sink currents. Start with low values so that you don't
/// // destroy your LEDs.
/// driver.set_global_current(0x10).await?;
/// driver.set_sink_current_bulk(0, &[0xA0; 8]).await?; // CS1–CS8
///
/// // PWM offsets are (SW - 1) × 16 + (CS - 1).
/// driver.set_pwm(0, 255).await?; // SW1 CS1
/// driver.set_pwm_bulk(16, &[64, 128, 255]).await?; // SW2 CS1–CS3
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "async")]
#[derive(Debug)]
pub struct RegisterDriverAsync<I2C> {
    i2c: I2C,
    address: Address,
}

#[maybe_async_cfg::maybe(
    idents(I2c(sync, async = "I2cAsync")),
    sync(keep_self),
    async(feature = "async")
)]
impl<I2C: I2c> RegisterDriver<I2C> {
    /// Creates the driver; does not talk to the IC.
    ///
    /// See also [`release`](Self::release).
    pub fn new(i2c: I2C, address: Address) -> Self {
        Self { i2c, address }
    }

    /// Resets all registers to their default values.
    pub async fn reset(&mut self) -> Result<(), Error<I2C::Error>> {
        self.write_byte(Register::Reset, 0xAE).await
    }

    /// Writes the configuration register.
    ///
    /// See also [`read_configuration`](Self::read_configuration).
    pub async fn set_configuration(
        &mut self,
        configuration_register: Configuration,
    ) -> Result<(), Error<I2C::Error>> {
        let sws = configuration_register.scan_rows as u8;
        let lgc = configuration_register.logic_level as u8;
        let osde = configuration_register.open_short_detection as u8;
        let ssd = u8::from(configuration_register.enabled);
        let data = (sws << 4) | (lgc << 3) | (osde << 1) | ssd;

        self.write_byte(Register::Configuration, data).await
    }

    /// Reads the configuration register.
    ///
    /// See also [`set_configuration`](Self::set_configuration).
    pub async fn read_configuration(&mut self) -> Result<Configuration, Error<I2C::Error>> {
        let data = self.read_byte(Register::Configuration).await?;
        let sws = (data >> 4) & 0b1111;
        let lgc = (data >> 3) & 0b1;
        let osde = (data >> 1) & 0b11;
        let ssd = data & 0b1;
        Ok(Configuration {
            scan_rows: match sws {
                0b0000 => ScanRows::Rows9,
                0b0001 => ScanRows::Rows8,
                0b0010 => ScanRows::Rows7,
                0b0011 => ScanRows::Rows6,
                0b0100 => ScanRows::Rows5,
                0b0101 => ScanRows::Rows4,
                0b0110 => ScanRows::Rows3,
                0b0111 => ScanRows::Rows2,
                0b1000 => ScanRows::NoScan,
                _ => ScanRows::Rows9,
            },
            open_short_detection: match osde {
                0b00 => OpenShortDetection::Off,
                0b01 | 0b11 => OpenShortDetection::Open,
                0b10 => OpenShortDetection::Short,
                _ => unreachable!(),
            },
            logic_level: if lgc == 1 {
                LogicLevel::High
            } else {
                LogicLevel::Low
            },
            enabled: ssd == 1,
        })
    }

    /// Sets the PWM of one LED by register offset (SW row × 16 + CS, 0-based).
    /// Returns [`Error::OutOfBounds`] past the last PWM register.
    ///
    /// See also [`read_pwm`](Self::read_pwm).
    pub async fn set_pwm(&mut self, led: u8, pwm: u8) -> Result<(), Error<I2C::Error>> {
        self.write_bulk(Register::Pwm, led, &[pwm]).await
    }

    /// Reads the PWM of one LED by register offset (SW row × 16 + CS, 0-based).
    /// Returns [`Error::OutOfBounds`] past the last PWM register.
    ///
    /// See also [`set_pwm`](Self::set_pwm).
    pub async fn read_pwm(&mut self, led: u8) -> Result<u8, Error<I2C::Error>> {
        let mut pwm = [0u8; 1];
        self.read_bulk(Register::Pwm, led, &mut pwm).await?;
        Ok(pwm[0])
    }

    /// Sets the PWM of consecutive LEDs starting at register offset `start_led`.
    /// Returns [`Error::OutOfBounds`] if the range goes past the 143 PWM registers.
    ///
    /// See also [`read_pwm_bulk`](Self::read_pwm_bulk).
    pub async fn set_pwm_bulk(
        &mut self,
        start_led: u8,
        pwm: &[u8],
    ) -> Result<(), Error<I2C::Error>> {
        self.write_bulk(Register::Pwm, start_led, pwm).await
    }

    /// Reads the PWM of consecutive LEDs starting at register offset `start_led` into `pwm`.
    /// Returns [`Error::OutOfBounds`] if the range goes past the 143 PWM registers.
    ///
    /// See also [`set_pwm_bulk`](Self::set_pwm_bulk).
    pub async fn read_pwm_bulk(
        &mut self,
        start_led: u8,
        pwm: &mut [u8],
    ) -> Result<(), Error<I2C::Error>> {
        self.read_bulk(Register::Pwm, start_led, pwm).await
    }

    /// Sets the global current, which scales the current of every LED.
    /// Can be at most [`MAX_GLOBAL_CURRENT`].
    ///
    /// See also [`read_global_current`](Self::read_global_current).
    pub async fn set_global_current(&mut self, current: u8) -> Result<(), Error<I2C::Error>> {
        if current > MAX_GLOBAL_CURRENT {
            return Err(Error::OutOfBounds);
        }
        self.write_byte(Register::GlobalCurrent, current).await?;
        Ok(())
    }

    /// Reads the global current.
    ///
    /// See also [`set_global_current`](Self::set_global_current).
    pub async fn read_global_current(&mut self) -> Result<u8, Error<I2C::Error>> {
        self.read_byte(Register::GlobalCurrent).await
    }

    /// Sets the sink current of consecutive CS lines from 0-based `start_cs`.
    /// Returns [`Error::OutOfBounds`] if the range goes past CS16.
    ///
    /// See also [`read_sink_current_bulk`](Self::read_sink_current_bulk).
    pub async fn set_sink_current_bulk(
        &mut self,
        start_cs: u8,
        values: &[u8],
    ) -> Result<(), Error<I2C::Error>> {
        self.write_bulk(Register::Scaling, start_cs, values).await
    }

    /// Reads the sink current of consecutive CS lines from 0-based `start_cs` into `values`.
    /// Returns [`Error::OutOfBounds`] if the range goes past CS16.
    ///
    /// See also [`set_sink_current_bulk`](Self::set_sink_current_bulk).
    pub async fn read_sink_current_bulk(
        &mut self,
        start_cs: u8,
        values: &mut [u8],
    ) -> Result<(), Error<I2C::Error>> {
        self.read_bulk(Register::Scaling, start_cs, values).await
    }

    /// Writes the PWM frequency.
    ///
    /// See also [`read_pwm_frequency`](Self::read_pwm_frequency).
    pub async fn set_pwm_frequency(
        &mut self,
        frequency: PwmFrequency,
    ) -> Result<(), Error<I2C::Error>> {
        self.write_byte(Register::PwmFrequency, frequency as u8)
            .await
    }

    /// Reads the PWM frequency.
    ///
    /// See also [`set_pwm_frequency`](Self::set_pwm_frequency).
    pub async fn read_pwm_frequency(&mut self) -> Result<PwmFrequency, Error<I2C::Error>> {
        Ok(
            match self.read_byte(Register::PwmFrequency).await? & 0b111 {
                0b000 => PwmFrequency::KHz_55,
                0b001 => PwmFrequency::KHz_32,
                0b010 => PwmFrequency::KHz_4,
                0b011 => PwmFrequency::KHz_2,
                0b100 => PwmFrequency::KHz_1,
                0b101 => PwmFrequency::Hz_500,
                0b110 => PwmFrequency::Hz_250,
                0b111 => PwmFrequency::KHz_80,
                _ => unreachable!(),
            },
        )
    }

    /// Writes the phase delay and pull resistors.
    ///
    /// See also [`read_phase_pull_resistors`](Self::read_phase_pull_resistors).
    pub async fn set_phase_pull_resistors(
        &mut self,
        phase_pull_resistors: PhasePullResistors,
    ) -> Result<(), Error<I2C::Error>> {
        let phase_delay = phase_pull_resistors.phase_delay as u8;
        let swpdr = phase_pull_resistors.sw_pull_down as u8;
        let cspur = phase_pull_resistors.cs_pull_up as u8;
        self.write_byte(
            Register::PullResistor,
            phase_delay << 7 | swpdr << 4 | cspur,
        )
        .await
    }

    /// Reads the phase delay and pull resistors.
    ///
    /// See also [`set_phase_pull_resistors`](Self::set_phase_pull_resistors).
    pub async fn read_phase_pull_resistors(
        &mut self,
    ) -> Result<PhasePullResistors, Error<I2C::Error>> {
        let data = self.read_byte(Register::PullResistor).await?;
        let phase_delay = if (data >> 7) & 0b1 == 1 {
            PhaseDelay::Degrees_180
        } else {
            PhaseDelay::Degrees_0
        };
        let sw_pull_down = PullResistor::from_bits((data >> 4) & 0b111);
        let cs_pull_up = PullResistor::from_bits(data & 0b111);

        Ok(PhasePullResistors {
            phase_delay,
            sw_pull_down,
            cs_pull_up,
        })
    }

    /// Writes the spread spectrum settings.
    ///
    /// See also [`read_spread_spectrum`](Self::read_spread_spectrum).
    pub async fn set_spread_spectrum(
        &mut self,
        spectrum: SpreadSpectrum,
    ) -> Result<(), Error<I2C::Error>> {
        let enabled = u8::from(spectrum.enabled);
        let rng = spectrum.range as u8;
        let clt = spectrum.cycle_time as u8;
        self.write_byte(Register::SpreadSpectrum, enabled << 4 | rng << 2 | clt)
            .await
    }

    /// Reads the spread spectrum settings.
    ///
    /// See also [`set_spread_spectrum`](Self::set_spread_spectrum).
    pub async fn read_spread_spectrum(&mut self) -> Result<SpreadSpectrum, Error<I2C::Error>> {
        let data = self.read_byte(Register::SpreadSpectrum).await?;
        let enabled = ((data >> 4) & 0b1) == 1;
        let range = match (data >> 2) & 0b11 {
            0b00 => SpreadSpectrumRange::Percent_5,
            0b01 => SpreadSpectrumRange::Percent_15,
            0b10 => SpreadSpectrumRange::Percent_24,
            0b11 => SpreadSpectrumRange::Percent_34,
            _ => unreachable!(),
        };
        let cycle_time = match data & 0b11 {
            0b00 => SpreadSpectrumCycleTime::Us_1980,
            0b01 => SpreadSpectrumCycleTime::Us_1200,
            0b10 => SpreadSpectrumCycleTime::Us_820,
            0b11 => SpreadSpectrumCycleTime::Us_660,
            _ => unreachable!(),
        };
        Ok(SpreadSpectrum {
            enabled,
            range,
            cycle_time,
        })
    }

    /// Reads the result of the last open/short test.
    ///
    /// See also [`OpenShortDetection`] and [`OpenShortStatus`].
    pub async fn read_open_short(&mut self) -> Result<OpenShortStatus, Error<I2C::Error>> {
        let mut status = OpenShortStatus([0; 18]);
        self.read_bulk(Register::OpenShort, 0, &mut status.0)
            .await?;
        Ok(status)
    }

    /// Consumes the driver and returns the I2C bus.
    ///
    /// See also [`new`](Self::new).
    pub fn release(self) -> I2C {
        self.i2c
    }

    async fn write_byte(&mut self, reg: Register, byte: u8) -> Result<(), Error<I2C::Error>> {
        self.i2c
            .write(self.address.into(), &[reg as u8, byte])
            .await?;
        Ok(())
    }

    async fn read_byte(&mut self, reg: Register) -> Result<u8, Error<I2C::Error>> {
        let mut data = [0u8; 1];
        self.i2c
            .write_read(self.address.into(), &[reg as u8], &mut data)
            .await?;
        Ok(data[0])
    }

    async fn write_bulk(
        &mut self,
        reg: Register,
        offset: u8,
        data: &[u8],
    ) -> Result<(), Error<I2C::Error>> {
        if (offset as usize) + data.len() > reg.bulk_len() {
            return Err(OutOfBoundsError.into());
        }

        if data.is_empty() {
            return Ok(());
        }

        let reg_address = reg as u8 + offset;
        self.i2c
            .transaction(
                self.address.into(),
                &mut [Write(&[reg_address]), Write(data)],
            )
            .await?;
        Ok(())
    }

    async fn read_bulk(
        &mut self,
        reg: Register,
        offset: u8,
        data: &mut [u8],
    ) -> Result<(), Error<I2C::Error>> {
        if (offset as usize) + data.len() > reg.bulk_len() {
            return Err(OutOfBoundsError.into());
        }

        if data.is_empty() {
            return Ok(());
        }

        let reg_address = reg as u8 + offset;
        self.i2c
            .write_read(self.address.into(), &[reg_address], data)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // This is mainly because of RustRover
    extern crate std;
    use std::{vec, vec::Vec};

    use super::*;
    use embedded_hal_mock::eh1::i2c::{
        Mock as I2cMock, Transaction as I2cTransaction, Transaction,
    };

    #[test]
    fn set_pwm_frequency() {
        let expectations = [I2cTransaction::write(0x34, vec![0xB2, 0b101])];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdGnd);
        driver.set_pwm_frequency(PwmFrequency::Hz_500).unwrap();
        i2c.done();
    }

    #[test]
    fn read_pwm_frequency() {
        let expectations = [I2cTransaction::write_read(0x37, vec![0xB2], vec![0b001])];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdVcc);
        let result = driver.read_pwm_frequency();
        assert_eq!(result, Ok(PwmFrequency::KHz_32));
        i2c.done();
    }

    #[test]
    fn set_pwm_bulk() {
        let data: Vec<u8> = (5..).take(143).collect();
        let expectations = [
            I2cTransaction::transaction_start(0x35),
            I2cTransaction::write(0x35, vec![0x01]),
            I2cTransaction::write(0x35, data.clone()),
            I2cTransaction::transaction_end(0x35),
        ];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdScl);
        driver.set_pwm_bulk(0, &data).unwrap();
        i2c.done();
    }

    #[test]
    fn set_pwm_bulk2() {
        let data: Vec<u8> = (5..).take(143).collect();
        let expectations = [];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdScl);
        let result = driver.set_pwm_bulk(1, &data);
        assert_eq!(result, Err(Error::OutOfBounds));
        i2c.done();
    }

    #[test]
    fn set_pwm_bulk3() {
        let data: Vec<u8> = (5..).take(142).collect();
        let expectations = [
            I2cTransaction::transaction_start(0x35),
            I2cTransaction::write(0x35, vec![0x02]),
            I2cTransaction::write(0x35, data.clone()),
            I2cTransaction::transaction_end(0x35),
        ];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdScl);
        driver.set_pwm_bulk(1, &data).unwrap();
        i2c.done();
    }

    #[test]
    fn from_address() {
        for (address, expected) in [
            (Address::AdGnd, 0x34),
            (Address::AdScl, 0x35),
            (Address::AdSda, 0x36),
            (Address::AdVcc, 0x37),
            (Address::Custom(0x42), 0x42),
        ] {
            let actual = SevenBitAddress::from(address);
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn pull_resistor_from_bits() {
        for resistor in [
            PullResistor::Off,
            PullResistor::OffTime_Ohm_500,
            PullResistor::OffTime_kOhm_1,
            PullResistor::OffTime_kOhm_2,
            PullResistor::Always_kOhm_1,
            PullResistor::Always_kOhm_2,
            PullResistor::Always_kOhm_4,
            PullResistor::Always_kOhm_8,
        ] {
            let actual = PullResistor::from_bits(resistor as u8);
            assert_eq!(actual, resistor);
        }
    }

    #[test]
    fn open_short_status_iterator_max_length() {
        let open_short_status = OpenShortStatus([0xFF; 18]);
        let actual = open_short_status.into_iter().count();
        assert_eq!(actual, 143);
    }
    #[test]
    fn open_short_status_iterator() {
        for case in [
            [0; 18],
            [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
            ],
            [0xFF; 18],
        ] {
            let open_short_status = OpenShortStatus(case);
            let count_iter = open_short_status.into_iter().count();
            let mut count_is_fault = 0;
            for sw in 1..=9 {
                for cs in 1..=16 {
                    if sw == 9 && cs == 16 {
                        continue;
                    }
                    count_is_fault += open_short_status.is_fault(sw, cs).unwrap() as usize;
                }
            }
            assert_eq!(count_is_fault, count_iter);
        }
    }

    #[test]
    fn register_driver_new_no_i2c() {
        let expectations = [];
        let mut i2c = I2cMock::new(&expectations);
        RegisterDriver::new(&mut i2c, Address::AdGnd);
        i2c.done();
    }
    #[test]
    fn register_driver_reset() {
        let expectations = [Transaction::write(0x36, vec![0xCF, 0xAE])];
        let mut i2c = I2cMock::new(&expectations);
        let mut driver = RegisterDriver::new(&mut i2c, Address::AdSda);
        driver.reset().unwrap();
        i2c.done();
    }

    #[test]
    fn register_driver_set_configuration() {
        #[allow(clippy::unusual_byte_groupings)]
        for (configuration, expected) in [
            (
                Configuration {
                    scan_rows: ScanRows::Rows4,
                    ..Configuration::default()
                },
                0b0101_0_00_0,
            ),
            (
                Configuration {
                    open_short_detection: OpenShortDetection::Short,
                    ..Configuration::default()
                },
                0b0001_0_10_0,
            ),
            (
                Configuration {
                    logic_level: LogicLevel::High,
                    ..Configuration::default()
                },
                0b0001_1_00_0,
            ),
            (
                Configuration {
                    enabled: true,
                    ..Configuration::default()
                },
                0b0001_0_00_1,
            ),
        ] {
            let expectations = [Transaction::write(0x34, vec![0xA0, expected])];
            let mut i2c = I2cMock::new(&expectations);
            let mut driver = RegisterDriver::new(&mut i2c, Address::AdGnd);
            driver.set_configuration(configuration).unwrap();
            i2c.done();
        }
    }
}
