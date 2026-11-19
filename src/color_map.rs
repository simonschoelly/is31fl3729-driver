//! A few predefined color maps that implement [`embedded_graphics::ColorMap`](crate::embedded_graphics::ColorMap) and [`smart_leds::ColorMap`](crate::smart_leds::ColorMap).

/// Only keep the red component.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Red;

/// Only keep the green component.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Green;

/// Only keep the blue component.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Blue;

/// Convert to yellow: (r + g) / 2.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Yellow;

/// Keep the red and green components.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RedGreen;

/// Keep the red, green and blue components.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RedGreenBlue;

/// Convert to the brightness of the color.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Luma;

#[cfg(feature = "smart-leds")]
mod smart_leds_impls {
    use super::*;
    use crate::smart_leds::ColorMap;
    use smart_leds_trait::RGB8;

    impl ColorMap<1> for Red {
        fn map(&self, color: RGB8) -> [u8; 1] {
            [color.r]
        }
    }

    impl ColorMap<1> for Green {
        fn map(&self, color: RGB8) -> [u8; 1] {
            [color.g]
        }
    }

    impl ColorMap<1> for Blue {
        fn map(&self, color: RGB8) -> [u8; 1] {
            [color.b]
        }
    }

    impl ColorMap<1> for Yellow {
        fn map(&self, color: RGB8) -> [u8; 1] {
            [((color.r as u16 + color.g as u16) / 2) as u8]
        }
    }

    impl ColorMap<2> for RedGreen {
        fn map(&self, color: RGB8) -> [u8; 2] {
            [color.r, color.g]
        }
    }

    impl ColorMap<3> for RedGreenBlue {
        fn map(&self, color: RGB8) -> [u8; 3] {
            [color.r, color.g, color.b]
        }
    }

    impl ColorMap<1> for Luma {
        fn map(&self, color: RGB8) -> [u8; 1] {
            let (r, g, b) = (color.r as u32, color.g as u32, color.b as u32);
            [((r * 77 + g * 150 + b * 29 + 128) / 256) as u8]
        }
    }
}

#[cfg(feature = "embedded-graphics")]
mod embedded_graphics_impls {
    use super::*;
    use crate::embedded_graphics::ColorMap;
    use embedded_graphics_core::pixelcolor::{Gray8, GrayColor, Rgb888, RgbColor};

    impl<C: Into<Rgb888>> ColorMap<C, 1> for Red {
        fn map(&self, color: C) -> [u8; 1] {
            let c: Rgb888 = color.into();
            [c.r()]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 1> for Green {
        fn map(&self, color: C) -> [u8; 1] {
            let c: Rgb888 = color.into();
            [c.g()]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 1> for Blue {
        fn map(&self, color: C) -> [u8; 1] {
            let c: Rgb888 = color.into();
            [c.b()]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 1> for Yellow {
        fn map(&self, color: C) -> [u8; 1] {
            let c: Rgb888 = color.into();
            [((c.r() as u16 + c.g() as u16) / 2) as u8]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 2> for RedGreen {
        fn map(&self, color: C) -> [u8; 2] {
            let c: Rgb888 = color.into();
            [c.r(), c.g()]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 3> for RedGreenBlue {
        fn map(&self, color: C) -> [u8; 3] {
            let c: Rgb888 = color.into();
            [c.r(), c.g(), c.b()]
        }
    }

    impl<C: Into<Rgb888>> ColorMap<C, 1> for Luma {
        fn map(&self, color: C) -> [u8; 1] {
            let c: Rgb888 = color.into();
            [Gray8::from(c).luma()]
        }
    }
}
