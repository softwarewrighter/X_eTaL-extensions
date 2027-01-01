//! image: PNG, JPEG and OpenEXR files as X_eTaL arrays and back,
//! through the `image` crate. A picture is a Float array: height by
//! width for gray, height by width by 3 for color (red, green, blue),
//! height by width by 4 with alpha (not premultiplied). PNG and JPEG
//! hold values from 0 to 1, at 8 bits a channel or (PNG) 16; OpenEXR
//! holds floats as they are, for scene-linear pictures. Files are named
//! by paths under the working directory (or `XETAL_IMAGE_ROOT`), as
//! sqlite's databases are.

mod pixels;

use std::path::{Component, Path, PathBuf};

use image::DynamicImage;
use image::imageops::FilterType;
use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value, float_vector, text};

pub use pixels::{Channels, Depth, from_array, layout, to_array};

/// The largest picture read or made: 64 megapixels.
pub const MAX_PIXELS: usize = 1 << 26;

fn failure(m: impl Into<String>) -> OwnedError {
    OwnedError::failure(m)
}

fn invalid(m: impl Into<String>) -> OwnedError {
    OwnedError::invalid_argument(m)
}

/// A path a program names, under the root: relative, with no `..`.
pub fn confine(path: &str) -> Result<PathBuf, OwnedError> {
    let p = Path::new(path);
    if path.is_empty()
        || p.is_absolute()
        || !p
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(invalid(format!(
            "{path:?}: give a path under the working directory (or XETAL_IMAGE_ROOT), no .."
        )));
    }
    let root = match std::env::var_os("XETAL_IMAGE_ROOT") {
        Some(r) => PathBuf::from(r),
        None => std::env::current_dir().map_err(|e| failure(e.to_string()))?,
    };
    Ok(root.join(p))
}

fn open(name: &str) -> Result<DynamicImage, OwnedError> {
    let img = image::ImageReader::open(confine(name)?)
        .map_err(|e| failure(format!("{name}: {e}")))?
        .with_guessed_format()
        .map_err(|e| failure(format!("{name}: {e}")))?
        .decode()
        .map_err(|e| failure(format!("{name}: {e}")))?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w * h > MAX_PIXELS {
        return Err(failure(format!("{name}: {w} by {h} is over 64 megapixels")));
    }
    Ok(img)
}

/// Whether a file's name ends in one of these extensions.
fn named(name: &str, extensions: &[&str]) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// read path: the picture as an array (gray h by w, color h by w by
/// 3), alpha dropped, each level at the file's own depth.
fn read(args: &[Value]) -> Result<Value, OwnedError> {
    let img = open(&text(&args[0])?)?;
    to_array(&img, Channels::plain(&img))
}

/// read_alpha path: the picture with its alpha, h by w by 4 (alpha 1
/// where the file has none).
fn read_alpha(args: &[Value]) -> Result<Value, OwnedError> {
    to_array(&open(&text(&args[0])?)?, Channels::Alpha)
}

/// gray path: the picture in gray, h by w (its luminance).
fn gray(args: &[Value]) -> Result<Value, OwnedError> {
    let img = open(&text(&args[0])?)?;
    let gray = match Depth::of(&img) {
        Depth::Eight => DynamicImage::ImageLuma8(img.to_luma8()),
        _ => DynamicImage::ImageLuma16(img.to_luma16()),
    };
    to_array(&gray, Channels::Gray)
}

/// size path: height and width, without reading the pixels.
fn size(args: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&args[0])?;
    let (w, h) =
        image::image_dimensions(confine(&name)?).map_err(|e| failure(format!("{name}: {e}")))?;
    Array::new(vec![2], ArrayData::Int(vec![i64::from(h), i64::from(w)]))
        .map(Value::Array)
        .map_err(|e| failure(e.to_string()))
}

/// depth path: bits a channel (8, 16, or 32 for floats), then the
/// channels (1 gray, 2 gray and alpha, 3 color, 4 color and alpha).
fn depth(args: &[Value]) -> Result<Value, OwnedError> {
    let img = open(&text(&args[0])?)?;
    let channels = i64::from(img.color().channel_count());
    Array::new(
        vec![2],
        ArrayData::Int(vec![Depth::of(&img).bits(), channels]),
    )
    .map(Value::Array)
    .map_err(|e| failure(e.to_string()))
}

/// Writes an array as a picture at a depth; how many pixels.
fn save(name: &str, array: &Value, depth: Depth) -> Result<Value, OwnedError> {
    let (shape, data) = float_vector(array)?;
    if shape.len() == 3 && shape[2] == 4 && named(name, &["jpg", "jpeg"]) {
        return Err(invalid(format!(
            "{name:?}: a JPEG has no alpha; write h by w by 3, or a PNG"
        )));
    }
    let img = from_array(&shape, &data, depth)?;
    let path = confine(name)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| failure(format!("{name}: {e}")))?;
    }
    img.save(&path)
        .map_err(|e| failure(format!("{name}: {e}")))?;
    Ok(Value::Int(i64::from(img.width()) * i64::from(img.height())))
}

/// path write array: the array as a PNG or JPEG at 8 bits a channel,
/// or as an OpenEXR of floats, by the name's extension; how many
/// pixels.
fn write(args: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&args[0])?;
    let depth = if named(&name, &["exr"]) {
        Depth::Float
    } else {
        Depth::Eight
    };
    save(&name, &args[1], depth)
}

/// path write16 array: the array as a PNG at 16 bits a channel; how
/// many pixels.
fn write16(args: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&args[0])?;
    if !named(&name, &["png"]) {
        return Err(invalid(format!(
            "{name:?}: 16 bits a channel is written as a PNG (.png)"
        )));
    }
    save(&name, &args[1], Depth::Sixteen)
}

/// height_width resize array: the picture resampled (Lanczos) to that
/// size; gray stays gray, color color, alpha alpha.
fn resize(args: &[Value]) -> Result<Value, OwnedError> {
    let (_, hw) = float_vector(&args[0])?;
    let [h, w] = hw[..] else {
        return Err(invalid("give the new size as height and width"));
    };
    if !(1.0..=65536.0).contains(&h) || !(1.0..=65536.0).contains(&w) {
        return Err(invalid(format!("{h} by {w} is not a size")));
    }
    let (shape, data) = float_vector(&args[1])?;
    let (channels, _, _) = layout(&shape)?;
    let img = from_array(&shape, &data, Depth::Eight)?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let out = img.resize_exact(w as u32, h as u32, FilterType::Lanczos3);
    to_array(&out, channels)
}

xetal_ext_sdk::xetal_extension! {
    name: "image",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        read: 1, "Char -> Float", "A PNG, JPEG or OpenEXR as an array: h by w (gray) or h by w by 3 (color), alpha dropped.";
        read_alpha: 1, "Char -> Float", "A picture with its alpha: h by w by 4 (alpha 1 where the file has none).";
        gray: 1, "Char -> Float", "A PNG or JPEG in gray: its luminance, h by w.";
        size: 1, "Char -> Int", "Height and width, without reading the pixels.";
        depth: 1, "Char -> Int", "Bits a channel (8, 16, 32 for floats) and the channels (1 to 4).";
        write: 2, "Num a => Char -> a -> Int", "path write array: a PNG or JPEG at 8 bits, or an OpenEXR of floats, by the name; its pixels.";
        write16: 2, "Num a => Char -> a -> Int", "path write16 array: a PNG at 16 bits a channel; its pixels.";
        resize: 2, "(Num a, Num b) => a -> b -> Float", "height_width resize array: resampled (Lanczos).";
    }
}
