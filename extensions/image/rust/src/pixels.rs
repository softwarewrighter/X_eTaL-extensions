//! Pictures as arrays and back, at 8 bits a channel, 16, or as floats.

use image::{DynamicImage, ImageBuffer, Luma, Rgb, Rgba};
use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value};

use crate::{MAX_PIXELS, failure, invalid};

/// How a channel is stored in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// 8 bits: level k is k / 255.
    Eight,
    /// 16 bits: level k is k / 65535.
    Sixteen,
    /// A 32-bit float, as it is: scene-linear values, not clamped.
    Float,
}

impl Depth {
    /// The depth of a decoded picture's channels.
    pub fn of(img: &DynamicImage) -> Self {
        let color = img.color();
        match color.bits_per_pixel() / u16::from(color.channel_count()) {
            8 => Self::Eight,
            16 => Self::Sixteen,
            _ => Self::Float,
        }
    }

    /// Bits a channel.
    pub fn bits(self) -> i64 {
        match self {
            Self::Eight => 8,
            Self::Sixteen => 16,
            Self::Float => 32,
        }
    }
}

fn floats(shape: Vec<usize>, data: Vec<f64>) -> Result<Value, OwnedError> {
    Array::new(shape, ArrayData::Float(data))
        .map(Value::Array)
        .map_err(|e| failure(e.to_string()))
}

/// Which channels an array of a picture has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels {
    /// h by w.
    Gray,
    /// h by w by 3: red, green, blue.
    Color,
    /// h by w by 4: red, green, blue, alpha (not premultiplied).
    Alpha,
}

impl Channels {
    fn count(self) -> usize {
        match self {
            Self::Gray => 1,
            Self::Color => 3,
            Self::Alpha => 4,
        }
    }

    fn shape(self, h: usize, w: usize) -> Vec<usize> {
        match self {
            Self::Gray => vec![h, w],
            c => vec![h, w, c.count()],
        }
    }

    /// The channels a picture is read with: its own, without alpha.
    pub fn plain(img: &DynamicImage) -> Self {
        if img.color().has_color() {
            Self::Color
        } else {
            Self::Gray
        }
    }
}

/// The pixels as a Float array with these channels, each level at the
/// file's own depth (k / 255, k / 65535, or the float as it is), so a
/// picture written and read back is the same array.
pub fn to_array(img: &DynamicImage, channels: Channels) -> Result<Value, OwnedError> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let data: Vec<f64> = match (Depth::of(img), channels) {
        (Depth::Eight, Channels::Gray) => levels(img.to_luma8().into_raw(), 255.0),
        (Depth::Eight, Channels::Color) => levels(img.to_rgb8().into_raw(), 255.0),
        (Depth::Eight, Channels::Alpha) => levels(img.to_rgba8().into_raw(), 255.0),
        (Depth::Sixteen, Channels::Gray) => levels(img.to_luma16().into_raw(), 65535.0),
        (Depth::Sixteen, Channels::Color) => levels(img.to_rgb16().into_raw(), 65535.0),
        (Depth::Sixteen, Channels::Alpha) => levels(img.to_rgba16().into_raw(), 65535.0),
        (Depth::Float, Channels::Alpha) => levels(img.to_rgba32f().into_raw(), 1.0),
        (Depth::Float, _) => levels(img.to_rgb32f().into_raw(), 1.0),
    };
    // a float picture has no gray form: it is read in color
    let channels = match (Depth::of(img), channels) {
        (Depth::Float, Channels::Gray) => Channels::Color,
        (_, c) => c,
    };
    floats(channels.shape(h, w), data)
}

fn levels<T: Into<f64>>(raw: Vec<T>, top: f64) -> Vec<f64> {
    raw.into_iter().map(|k| k.into() / top).collect()
}

/// The channels and size an array's shape says.
pub fn layout(shape: &[usize]) -> Result<(Channels, u32, u32), OwnedError> {
    let (channels, h, w) = match shape {
        [h, w] => (Channels::Gray, *h, *w),
        [h, w, 3] => (Channels::Color, *h, *w),
        [h, w, 4] => (Channels::Alpha, *h, *w),
        s => {
            return Err(invalid(format!(
                "a picture is h by w (gray), h by w by 3 (color) or h by w by 4 (color and alpha), not shape {s:?}"
            )));
        }
    };
    if h == 0 || w == 0 || h * w > MAX_PIXELS {
        return Err(invalid(format!("a {h} by {w} picture cannot be made")));
    }
    Ok((
        channels,
        u32::try_from(w).map_err(|_| invalid("too wide"))?,
        u32::try_from(h).map_err(|_| invalid("too tall"))?,
    ))
}

/// A value from 0 to 1 as a level from 0 to `top`: clamped, rounded to
/// the nearest; not a number is 0.
fn level(v: f64, top: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else {
        (v.clamp(0.0, 1.0) * top).round()
    }
}

/// An array as a picture at a depth. At 8 and 16 bits the values are
/// clamped to 0..1; as floats they are kept as they are (a gray array
/// is written in color, its value in each channel).
pub fn from_array(shape: &[usize], data: &[f64], depth: Depth) -> Result<DynamicImage, OwnedError> {
    let (channels, w, h) = layout(shape)?;
    let bad = || invalid("bad size");
    Ok(match (depth, channels) {
        (Depth::Eight, c) => {
            let px: Vec<u8> = data.iter().map(|&v| level(v, 255.0) as u8).collect();
            match c {
                Channels::Gray => DynamicImage::ImageLuma8(
                    ImageBuffer::<Luma<u8>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
                Channels::Color => DynamicImage::ImageRgb8(
                    ImageBuffer::<Rgb<u8>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
                Channels::Alpha => DynamicImage::ImageRgba8(
                    ImageBuffer::<Rgba<u8>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
            }
        }
        (Depth::Sixteen, c) => {
            let px: Vec<u16> = data.iter().map(|&v| level(v, 65535.0) as u16).collect();
            match c {
                Channels::Gray => DynamicImage::ImageLuma16(
                    ImageBuffer::<Luma<u16>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
                Channels::Color => DynamicImage::ImageRgb16(
                    ImageBuffer::<Rgb<u16>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
                Channels::Alpha => DynamicImage::ImageRgba16(
                    ImageBuffer::<Rgba<u16>, _>::from_raw(w, h, px).ok_or_else(bad)?,
                ),
            }
        }
        (Depth::Float, Channels::Alpha) => {
            let px: Vec<f32> = data.iter().map(|&v| v as f32).collect();
            DynamicImage::ImageRgba32F(
                ImageBuffer::<Rgba<f32>, _>::from_raw(w, h, px).ok_or_else(bad)?,
            )
        }
        (Depth::Float, c) => {
            let each = if c == Channels::Gray { 3 } else { 1 };
            let px: Vec<f32> = data
                .iter()
                .flat_map(|&v| std::iter::repeat_n(v as f32, each))
                .collect();
            DynamicImage::ImageRgb32F(
                ImageBuffer::<Rgb<f32>, _>::from_raw(w, h, px).ok_or_else(bad)?,
            )
        }
    })
}
