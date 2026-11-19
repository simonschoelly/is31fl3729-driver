//! Compatibility with [embedded-graphics](https://docs.rs/embedded-graphics).

use crate::{Error, IS31FL3729, OutOfBoundsError};
use core::marker::PhantomData;
use embedded_graphics_core::Pixel;
use embedded_graphics_core::geometry::{OriginDimensions, Size};
use embedded_graphics_core::pixelcolor::PixelColor;
use embedded_graphics_core::prelude::{DrawTarget, Point};
use embedded_hal::i2c::I2c;

#[cfg(feature = "async")]
use crate::IS31FL3729Async;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as I2cAsync;

/// Maps a color `C` onto the `LEDS_PER_PIXEL` single color LEDs of a pixel.
///
/// Implemented for closures `Fn(C) -> [u8; LEDS_PER_PIXEL]`.
/// # Example
/// For red-green bi-color LEDs:
/// ```rust
/// # use embedded_graphics_core::pixelcolor::{Gray8, GrayColor, Rgb888, RgbColor};
/// // Map the color to two-leds
/// let red_green = |c: Rgb888| [c.r(), c.g()];
/// ```
///
/// # See also
/// - [`crate::color_map`]
/// - [`Layout`]
pub trait ColorMap<C, const LEDS_PER_PIXEL: usize> {
    /// Brightness of each LED of the pixel for `color`.
    fn map(&self, color: C) -> [u8; LEDS_PER_PIXEL];
}

impl<F: Fn(C) -> [u8; LEDS_PER_PIXEL], C, const LEDS_PER_PIXEL: usize> ColorMap<C, LEDS_PER_PIXEL>
    for F
{
    fn map(&self, color: C) -> [u8; LEDS_PER_PIXEL] {
        self(color)
    }
}

/// Specifies to which LEDs a pixel on [`Display`] should map.
///
/// # See also
/// - [`Interleaved`]
/// - [`IS31FL3729::as_display_with_layout`]
/// - [`ColorMap`]
pub trait Layout<const LEDS_PER_PIXEL: usize> {
    /// The `(sw, cs)` of each LED of the pixel at `point`.
    ///
    /// While `point` is zero-based, the output coordinates (sw, cs) are one-based.
    /// Should return the same number of elements as the [`ColorMap`].
    fn map(&self, point: Point) -> [(u8, u8); LEDS_PER_PIXEL];

    /// Width and height of the display in pixels.
    fn size(&self) -> Size;
}

/// Layout where x picks the SW line and y the position along it (across the CS lines).
///
/// The colors, as specified by [`ColorMap`], are packed consecutively along the SW lines.
/// For example, if we have `SW: 3`, `CS: 5` and the color map assigned two colors (`R`, `G`) to
/// each point, then we have `width: 3` and `height: 2` and
/// ```text
///                R         G
///  x  y  ->   (sw, cs)  (sw, cs)
/// (0, 0) -> [ (1,  1 ), (1,  2 ) ]
/// (0, 1) -> [ (1,  3 ), (1,  4 ) ]
/// (1, 0) -> [ (2,  1 ), (2,  2 ) ]
/// ```
/// Pixels that fit only partially on a SW line are skipped
///
/// # See also
/// - [`Layout`]
/// - [`IS31FL3729::as_display`]
/// - [`IS31FL3729::as_display_with_layout`]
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
    fn map(&self, point: Point) -> [(u8, u8); LEDS_PER_PIXEL] {
        const { Self::VALID };
        // Inside `size`, so x < SW ≤ 9 and y * LEDS_PER_PIXEL < CS ≤ 16: no overflow.
        let sw = point.x as u8 + 1;
        let first_cs = point.y as usize * LEDS_PER_PIXEL + 1;
        core::array::from_fn(|i| (sw, (first_cs + i) as u8))
    }

    fn size(&self) -> Size {
        const { Self::VALID };

        Size {
            width: SW as u32,
            height: (CS / LEDS_PER_PIXEL) as u32,
        }
    }
}

/// An [embedded-graphics](https://docs.rs/embedded-graphics) draw target on top of the buffered driver.
///
/// Created by [`IS31FL3729::as_display`] or [`IS31FL3729::as_display_with_layout`].
///
/// # Type Parameters
/// * `I2C`: [embedded-hal](https://docs.rs/embedded-hal) I2C bus.
/// * `SW`: Number of SW lines.
/// * `CS`: Number of CS lines.
/// * `LEDS_PER_PIXEL`: Number of leds per pixel.
/// * `M`: [`ColorMap`] that maps each color to `LEDS_PER_PIXEL` leds.
/// * `L`: [`Layout`] that maps each pixel to `LEDS_PER_PIXEL` `(sw, cs)` coordinates.
///
/// # See also
/// - [`IS31FL3729::as_display`]
/// - [`IS31FL3729::as_display_with_layout`]
#[derive(Debug)]
pub struct Display<'a, I2C, const SW: usize, const CS: usize, const LEDS_PER_PIXEL: usize, C, M, L>
{
    driver: &'a mut IS31FL3729<I2C, SW, CS>,
    color_map: M,
    layout: L,
    _color: PhantomData<C>,
}

/// An [embedded-graphics](https://docs.rs/embedded-graphics) draw target on top of the buffered driver.
///
/// Created by [`IS31FL3729Async::as_display`] or [`IS31FL3729Async::as_display_with_layout`].
///
/// # Type Parameters
/// * `I2C`: [embedded-hal](https://docs.rs/embedded-hal) I2C bus.
/// * `SW`: Number of SW lines.
/// * `CS`: Number of CS lines.
/// * `LEDS_PER_PIXEL`: Number of leds per pixel.
/// * `M`: [`ColorMap`] that maps each color to `LEDS_PER_PIXEL` leds.
/// * `L`: [`Layout`] that maps each pixel to `LEDS_PER_PIXEL` `(sw, cs)` coordinates.
///
/// # See also
/// - [`IS31FL3729Async::as_display`]
/// - [`IS31FL3729Async::as_display_with_layout`]
#[cfg(feature = "async")]
#[derive(Debug)]
pub struct DisplayAsync<
    'a,
    I2C,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    C,
    M,
    L,
> {
    driver: &'a mut IS31FL3729Async<I2C, SW, CS>,
    color_map: M,
    layout: L,
    _color: PhantomData<C>,
}

#[maybe_async_cfg::maybe(
    idents(
        I2c(sync, async = "I2cAsync"),
        IS31FL3729(sync, async = "IS31FL3729Async"),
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
    C: PixelColor,
    M: ColorMap<C, LEDS_PER_PIXEL>,
> Display<'a, I2C, SW, CS, LEDS_PER_PIXEL, C, M, Interleaved<LEDS_PER_PIXEL, SW, CS>>
{
    pub(crate) fn new(driver: &'a mut IS31FL3729<I2C, SW, CS>, color_map: M) -> Self {
        const { Interleaved::<LEDS_PER_PIXEL, SW, CS>::VALID };
        Self::with_layout(driver, color_map, Interleaved)
    }
}

#[maybe_async_cfg::maybe(
    idents(
        I2c(sync, async = "I2cAsync"),
        IS31FL3729(sync, async = "IS31FL3729Async"),
    ),
    sync(keep_self),
    async(feature = "async")
)]
impl<'a, I2C: I2c, const SW: usize, const CS: usize, const LEDS_PER_PIXEL: usize, C, M, L>
    Display<'a, I2C, SW, CS, LEDS_PER_PIXEL, C, M, L>
{
    pub(crate) fn with_layout(
        driver: &'a mut IS31FL3729<I2C, SW, CS>,
        color_map: M,
        layout: L,
    ) -> Self
    where
        C: PixelColor,
        M: ColorMap<C, LEDS_PER_PIXEL>,
        L: Layout<LEDS_PER_PIXEL>,
    {
        Self {
            driver,
            color_map,
            layout,
            _color: PhantomData,
        }
    }

    /// Sends what was drawn to the IC.
    pub async fn flush(&mut self) -> Result<(), Error<I2C::Error>> {
        self.driver.flush().await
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
    idents(I2c(sync, async = "I2cAsync"),),
    sync(keep_self),
    async(feature = "async")
)]
impl<
    I2C: I2c,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    C: PixelColor,
    M: ColorMap<C, LEDS_PER_PIXEL>,
    L: Layout<LEDS_PER_PIXEL>,
> DrawTarget for Display<'_, I2C, SW, CS, LEDS_PER_PIXEL, C, M, L>
{
    type Color = C;
    type Error = OutOfBoundsError;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let size = self.size();
        for Pixel(coord, color) in pixels {
            let (x, y) = (coord.x, coord.y);
            if (0..size.width as i32).contains(&x) && (0..size.height as i32).contains(&y) {
                let led_brightnesses = self.color_map.map(color);
                let leds = self.layout.map(coord);
                for (brightness, (sw, cs)) in led_brightnesses.into_iter().zip(leds) {
                    self.driver.set_led(sw, cs, brightness)?;
                }
            }
        }

        Ok(())
    }
}

#[maybe_async_cfg::maybe(sync(keep_self), async(feature = "async"))]
impl<
    I2C,
    const SW: usize,
    const CS: usize,
    const LEDS_PER_PIXEL: usize,
    C: PixelColor,
    M: ColorMap<C, LEDS_PER_PIXEL>,
    L: Layout<LEDS_PER_PIXEL>,
> OriginDimensions for Display<'_, I2C, SW, CS, LEDS_PER_PIXEL, C, M, L>
{
    fn size(&self) -> Size {
        self.layout.size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod interleaved {
        use super::*;

        #[test]
        fn size() {
            assert_eq!(Interleaved::<1, 3, 5>.size(), Size::new(3, 5));
            assert_eq!(Interleaved::<2, 3, 5>.size(), Size::new(3, 2));
            assert_eq!(Interleaved::<3, 3, 5>.size(), Size::new(3, 1));
            assert_eq!(Interleaved::<4, 3, 5>.size(), Size::new(3, 1));
            assert_eq!(Interleaved::<5, 3, 5>.size(), Size::new(3, 1));
        }

        #[test]
        fn map() {
            let layout = Interleaved::<2, 3, 5>;
            assert_eq!(layout.map(Point::new(0, 0)), [(1, 1), (1, 2)]);
            assert_eq!(layout.map(Point::new(1, 0)), [(2, 1), (2, 2)]);
            assert_eq!(layout.map(Point::new(2, 0)), [(3, 1), (3, 2)]);

            assert_eq!(layout.map(Point::new(0, 1)), [(1, 3), (1, 4)]);
            assert_eq!(layout.map(Point::new(1, 1)), [(2, 3), (2, 4)]);
            assert_eq!(layout.map(Point::new(2, 1)), [(3, 3), (3, 4)]);
        }
    }
}
