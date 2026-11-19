//! Compatibility with [smart-leds](https://docs.rs/smart-leds).

use embedded_hal::i2c::I2c;

#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as I2cAsync;

use smart_leds_trait::{RGB8, SmartLedsWrite};

#[cfg(feature = "async")]
use smart_leds_trait::SmartLedsWriteAsync;

#[cfg(feature = "async")]
use crate::IS31FL3729Async;

use crate::{Error, IS31FL3729};

/// Maps an [`RGB8`] color onto the `LEDS_PER_PIXEL` single color LEDs of a pixel.
///
/// Implemented for closures `Fn(RGB8) -> [u8; LEDS_PER_PIXEL]`
///
/// # Example
/// For red-green bi-color LEDs:
/// ```rust
/// // Map the color to two-leds
/// # use smart_leds_trait::RGB8;
/// let red_green = |c: RGB8| [c.r, c.g];
/// ```
///
/// # See also
/// - [`crate::color_map`]
/// - [`Layout`]
pub trait ColorMap<const LEDS_PER_PIXEL: usize> {
    /// Brightness of each LED of the pixel for `color`.
    fn map(&self, color: RGB8) -> [u8; LEDS_PER_PIXEL];
}

impl<F: Fn(RGB8) -> [u8; LEDS_PER_PIXEL], const LEDS_PER_PIXEL: usize> ColorMap<LEDS_PER_PIXEL>
    for F
{
    fn map(&self, color: RGB8) -> [u8; LEDS_PER_PIXEL] {
        self(color)
    }
}

/// Specifies to which LEDs a pixel on [`Strip`] should map.
///
/// # See also
/// - [`Interleaved`]
/// - [`IS31FL3729::as_strip_with_layout`]
/// - [`ColorMap`]
pub trait Layout<const LEDS_PER_PIXEL: usize> {
    /// The `(sw, cs)` of each LED of `pixel`, one-based like [`IS31FL3729::set_led`].
    fn map(&self, pixel: u8) -> [(u8, u8); LEDS_PER_PIXEL];

    /// Number of whole pixels in this layout.
    fn num_pixels(&self) -> u8;
}

/// Layout where pixels are packed consecutively along each SW line (across the CS lines).
///
/// The colors, as specified by [`ColorMap`], are placed on consecutive CS lines of the same SW line.
/// For example, if we have `SW: 3`, `CS: 5` and the color map assigns two colors (`R`, `G`) to
/// each pixel, then `num_pixels` is `6` and
/// ```text
///                R         G
/// pixel ->   (sw, cs)  (sw, cs)
///   0   -> [ (1,  1 ), (1,  2 ) ]
///   1   -> [ (1,  3 ), (1,  4 ) ]
///   2   -> [ (2,  1 ), (2,  2 ) ]
/// ```
/// Pixels that fit only partially on an SW line are skipped.
///
/// # See also
/// - [`Layout`]
/// - [`IS31FL3729::as_strip`]
/// - [`IS31FL3729::as_strip_with_layout`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Interleaved<const LEDS_PER_PIXEL: usize, const SW: usize, const CS: usize>;

impl<const LEDS_PER_PIXEL: usize, const SW: usize, const CS: usize>
    Interleaved<LEDS_PER_PIXEL, SW, CS>
{
    const VALID: () = {
        assert!(
            LEDS_PER_PIXEL > 0 && LEDS_PER_PIXEL <= CS,
            "LEDS_PER_PIXEL must be in range 1..=CS"
        );
    };
}

impl<const LEDS_PER_PIXEL: usize, const SW: usize, const CS: usize> Layout<LEDS_PER_PIXEL>
    for Interleaved<LEDS_PER_PIXEL, SW, CS>
{
    fn map(&self, pixel: u8) -> [(u8, u8); LEDS_PER_PIXEL] {
        const { Self::VALID };
        let per_sw = (CS / LEDS_PER_PIXEL) as u8;
        let sw = (pixel / per_sw).saturating_add(1);
        let first_cs = (pixel % per_sw) * (LEDS_PER_PIXEL as u8) + 1;
        core::array::from_fn(|i| (sw, first_cs + i as u8))
    }

    fn num_pixels(&self) -> u8 {
        const { Self::VALID };

        let cs = CS as u8;
        let sw = SW as u8;
        let leds_per_pixel = LEDS_PER_PIXEL as u8;
        sw * (cs / leds_per_pixel)
    }
}

/// A [smart-leds](https://docs.rs/smart-leds) strip on top of the buffered driver.
///
/// Writing pixels via [`SmartLedsWrite::write`] automatically flushes changes to the IC.
/// Created by [`IS31FL3729::as_strip`] or [`IS31FL3729::as_strip_with_layout`].
///
/// # Type Parameters
/// * `I2C`: [embedded-hal](https://docs.rs/embedded-hal) I2C bus.
/// * `SW`: Number of SW lines.
/// * `CS`: Number of CS lines.
/// * `LEDS_PER_PIXEL`: Number of leds per pixel.
/// * `M`: [`ColorMap`] that maps each [`RGB8`] color to `LEDS_PER_PIXEL` leds.
/// * `L`: [`Layout`] that maps each pixel to `LEDS_PER_PIXEL` `(sw, cs)` coordinates.
///
/// # See also
/// - [`IS31FL3729::as_strip`]
/// - [`IS31FL3729::as_strip_with_layout`]
#[derive(Debug)]
pub struct Strip<'a, I2C, const SW: usize, const CS: usize, const LEDS_PER_PIXEL: usize, M, L> {
    driver: &'a mut IS31FL3729<I2C, SW, CS>,
    color_map: M,
    layout: L,
}

/// A [smart-leds](https://docs.rs/smart-leds) strip on top of the buffered driver.
///
/// Writing pixels via [`SmartLedsWrite::write`] automatically flushes changes to the IC.
/// Created by [`IS31FL3729Async::as_strip`] or [`IS31FL3729Async::as_strip_with_layout`].
///
/// # Type Parameters
/// * `I2C`: [embedded-hal-async](https://docs.rs/embedded-hal-async) I2C bus.
/// * `SW`: Number of SW lines.
/// * `CS`: Number of CS lines.
/// * `LEDS_PER_PIXEL`: Number of leds per pixel.
/// * `M`: [`ColorMap`] that maps each [`RGB8`] color to `LEDS_PER_PIXEL` leds.
/// * `L`: [`Layout`] that maps each pixel to `LEDS_PER_PIXEL` `(sw, cs)` coordinates.
///
/// # See also
/// - [`IS31FL3729Async::as_strip`]
/// - [`IS31FL3729Async::as_strip_with_layout`]
#[cfg(feature = "async")]
#[derive(Debug)]
pub struct StripAsync<'a, I2C, const SW: usize, const CS: usize, const LEDS_PER_PIXEL: usize, M, L>
{
    driver: &'a mut IS31FL3729Async<I2C, SW, CS>,
    color_map: M,
    layout: L,
}

#[maybe_async_cfg::maybe(
    idents(IS31FL3729(sync, async = "IS31FL3729Async"),),
    sync(keep_self),
    async(feature = "async")
)]
impl<
    'a,
    I2C,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    M: ColorMap<LEDS_PER_PIXEL>,
> Strip<'a, I2C, SW, CS, LEDS_PER_PIXEL, M, Interleaved<LEDS_PER_PIXEL, SW, CS>>
{
    pub(crate) fn new(driver: &'a mut IS31FL3729<I2C, SW, CS>, color_map: M) -> Self {
        const { Interleaved::<LEDS_PER_PIXEL, SW, CS>::VALID };
        let layout = Interleaved;
        Self {
            driver,
            color_map,
            layout,
        }
    }
}

#[maybe_async_cfg::maybe(
    idents(
        IS31FL3729(sync, async = "IS31FL3729Async"),
        I2c(sync, async = "I2cAsync"),
    ),
    sync(keep_self),
    async(feature = "async")
)]
impl<
    'a,
    I2C: I2c,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    M: ColorMap<LEDS_PER_PIXEL>,
    L: Layout<LEDS_PER_PIXEL>,
> Strip<'a, I2C, SW, CS, LEDS_PER_PIXEL, M, L>
{
    pub(crate) fn with_layout(
        driver: &'a mut IS31FL3729<I2C, SW, CS>,
        color_map: M,
        layout: L,
    ) -> Self {
        Self {
            driver,
            color_map,
            layout,
        }
    }

    /// Number of whole pixels that fit on the matrix, as counted by the layout.
    pub fn num_pixels(&self) -> u8 {
        self.layout.num_pixels()
    }

    /// Turns the LEDs on the matrix on.
    ///
    /// See also [`disable`](Self::disable).
    pub async fn enable(&mut self) -> Result<(), Error<I2C::Error>> {
        self.driver.enable().await
    }

    /// Turns the LEDs on the matrix off.
    ///
    /// See also [`enable`](Self::enable).
    pub async fn disable(&mut self) -> Result<(), Error<I2C::Error>> {
        self.driver.disable().await
    }
}

#[maybe_async_cfg::maybe(
    idents(
        Strip(sync, async = "StripAsync"),
        SmartLedsWrite(sync, async = "SmartLedsWriteAsync"),
        I2c(sync, async = "I2cAsync"),
    ),
    sync(keep_self),
    async(feature = "async")
)]
impl<
    I2C: I2c,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    M: ColorMap<LEDS_PER_PIXEL>,
    L: Layout<LEDS_PER_PIXEL>,
> SmartLedsWrite for Strip<'_, I2C, SW, CS, LEDS_PER_PIXEL, M, L>
{
    type Error = Error<I2C::Error>;
    type Color = RGB8;

    /// Writes whole pixels until the matrix is full, then flushes.
    ///
    /// Items after the last pixel that fits are not taken from the iterator. If the iterator
    /// yields fewer pixels than [`num_pixels`](Self::num_pixels), the remaining pixels keep their
    /// previous brightness.
    async fn write<T, I>(&mut self, iterator: T) -> Result<(), Self::Error>
    where
        T: IntoIterator<Item = I>,
        I: Into<Self::Color>,
    {
        // `0..num_pixels` is polled first by `zip`, so items after the last whole pixel are not
        // pulled from `iterator` (a caller passing `iter.by_ref()` keeps the rest).
        for (pixel, color) in (0..self.num_pixels()).zip(iterator) {
            let leds = self.color_map.map(color.into());
            for ((sw, cs), brightness) in self.layout.map(pixel).into_iter().zip(leds) {
                self.driver.set_led(sw, cs, brightness)?;
            }
        }
        self.driver.flush().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod interleaved {
        use super::*;

        #[test]
        fn num_pixels() {
            assert_eq!(Interleaved::<1, 2, 5>.num_pixels(), 10);
            assert_eq!(Interleaved::<2, 2, 5>.num_pixels(), 4);
            assert_eq!(Interleaved::<3, 2, 5>.num_pixels(), 2);
            assert_eq!(Interleaved::<4, 2, 5>.num_pixels(), 2);
            assert_eq!(Interleaved::<5, 2, 5>.num_pixels(), 2);
        }

        #[test]
        fn map() {
            let layout = Interleaved::<2, 3, 5>;
            assert_eq!(layout.map(0), [(1, 1), (1, 2)]);
            assert_eq!(layout.map(1), [(1, 3), (1, 4)]);
            assert_eq!(layout.map(2), [(2, 1), (2, 2)]);
            assert_eq!(layout.map(3), [(2, 3), (2, 4)]);
            assert_eq!(layout.map(4), [(3, 1), (3, 2)]);
            assert_eq!(layout.map(5), [(3, 3), (3, 4)]);
        }
    }
}
