//! Pictures made here (never downloaded), written, read back, resized,
//! through the loader as a host calls them.
#![allow(unsafe_code)]

use std::sync::OnceLock;

use xetal_ext_loader::{Array, ArrayData, Registry, Value};

/// One temporary root for the whole binary, set before any call.
fn im() -> Registry {
    static ROOT: OnceLock<tempfile::TempDir> = OnceLock::new();
    let dir = ROOT.get_or_init(|| tempfile::tempdir().unwrap());
    // SAFETY: set once, to the same value, before any call reads it.
    unsafe { std::env::set_var("XETAL_IMAGE_ROOT", dir.path()) };
    let mut r = Registry::new();
    r.load_static(xetal_ext_image::__xetal_extension::descriptor)
        .unwrap();
    r
}

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

fn floats(shape: Vec<usize>, data: Vec<f64>) -> Value {
    Value::Array(Array::new(shape, ArrayData::Float(data)).unwrap())
}

fn unpack(v: &Value) -> (Vec<usize>, Vec<f64>) {
    match v {
        Value::Array(a) => match a.data() {
            ArrayData::Float(x) => (a.shape().to_vec(), x.clone()),
            ArrayData::Int(i) => (a.shape().to_vec(), i.iter().map(|&i| i as f64).collect()),
            d => panic!("{d:?}"),
        },
        v => panic!("{v:?}"),
    }
}

/// A 3 by 4 gray ramp and a 2 by 2 color picture, in steps of 1/255.
fn ramp() -> Value {
    floats(
        vec![3, 4],
        (0..12).map(|i| f64::from(i * 20) / 255.0).collect(),
    )
}

fn color() -> Value {
    #[rustfmt::skip]
    let px = [255.0, 0.0, 0.0,   0.0, 255.0, 0.0,
              0.0, 0.0, 255.0,   255.0, 255.0, 255.0];
    floats(vec![2, 2, 3], px.iter().map(|v| v / 255.0).collect())
}

#[test]
fn gray_and_color_round_trip_exactly() {
    let r = im();
    let call = |f: &str, a: &[Value]| r.call("image", f, a);
    assert_eq!(
        call("write", &[t("out/ramp.png"), ramp()]).unwrap(),
        Value::Int(12)
    );
    assert_eq!(
        unpack(&call("read", &[t("out/ramp.png")]).unwrap()),
        unpack(&ramp())
    );
    assert_eq!(
        unpack(&call("size", &[t("out/ramp.png")]).unwrap()),
        (vec![2], vec![3.0, 4.0])
    );

    assert_eq!(
        call("write", &[t("out/c.png"), color()]).unwrap(),
        Value::Int(4)
    );
    let (shape, px) = unpack(&call("read", &[t("out/c.png")]).unwrap());
    assert_eq!(shape, [2, 2, 3]);
    assert_eq!(px, unpack(&color()).1);

    // gray: the luminance; red is darker than green, white is 1
    let (shape, g) = unpack(&call("gray", &[t("out/c.png")]).unwrap());
    assert_eq!(shape, [2, 2]);
    assert!(g[0] < g[1] && g[2] < g[0], "{g:?}");
    assert!((g[3] - 1.0).abs() < 1e-6);

    // values outside 0..1 are clamped, NaN is black
    let wild = floats(vec![1, 3], vec![-2.0, 7.0, f64::NAN]);
    call("write", &[t("out/w.png"), wild]).unwrap();
    assert_eq!(
        unpack(&call("read", &[t("out/w.png")]).unwrap()).1,
        [0.0, 1.0, 0.0]
    );

    // JPEG by the name: close, not exact
    call("write", &[t("out/c.jpg"), color()]).unwrap();
    assert_eq!(
        unpack(&call("size", &[t("out/c.jpg")]).unwrap()).1,
        [2.0, 2.0]
    );
}

#[test]
fn resize_keeps_gray_or_color() {
    let r = im();
    let call = |f: &str, a: &[Value]| r.call("image", f, a);
    let flat = floats(vec![4, 4], vec![0.5; 16]);
    let (shape, px) = unpack(&call("resize", &[floats(vec![2], vec![2.0, 8.0]), flat]).unwrap());
    assert_eq!(shape, [2, 8]);
    assert!(
        px.iter().all(|v| (v - 128.0 / 255.0).abs() < 0.01),
        "{px:?}"
    );
    let (shape, _) = unpack(&call("resize", &[floats(vec![2], vec![4.0, 4.0]), color()]).unwrap());
    assert_eq!(shape, [4, 4, 3]);
}

#[test]
fn errors_name_the_problem() {
    let r = im();
    let msg = |f: &str, a: &[Value]| r.call("image", f, a).unwrap_err().to_string();
    assert!(msg("read", &[t("../x.png")]).contains("no .."));
    assert!(msg("read", &[t("/etc/hosts")]).contains("no .."));
    assert!(msg("read", &[t("missing.png")]).contains("missing.png"));
    let bad = floats(vec![2, 2, 2], vec![0.0; 8]);
    assert!(msg("write", &[t("x.png"), bad]).contains("h by w by 3"));
    let v = floats(vec![3], vec![0.0; 3]);
    assert!(msg("write", &[t("x.png"), v]).contains("h by w"));
    assert!(msg("resize", &[floats(vec![1], vec![2.0]), ramp()]).contains("height and width"));
    assert!(msg("resize", &[floats(vec![2], vec![0.0, 2.0]), ramp()]).contains("not a size"));
}

/// A 2 by 2 picture with alpha, in steps of 1/255: a half-clear red, a
/// clear green, a solid blue, a quarter-clear white.
fn clear() -> Value {
    let k = |n: u8| f64::from(n) / 255.0;
    floats(
        vec![2, 2, 4],
        vec![
            1.0,
            0.0,
            0.0,
            k(128),
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            1.0,
            1.0,
            1.0,
            1.0,
            k(64),
        ],
    )
}

#[test]
fn alpha_is_kept() {
    let r = im();
    let call = |f: &str, a: &[Value]| r.call("image", f, a);
    assert_eq!(
        call("write", &[t("out/a.png"), clear()]).unwrap(),
        Value::Int(4)
    );
    // with its alpha: the same array
    assert_eq!(
        unpack(&call("read_alpha", &[t("out/a.png")]).unwrap()),
        unpack(&clear())
    );
    // read drops the alpha, as it always did; depth tells it is there
    let (shape, px) = unpack(&call("read", &[t("out/a.png")]).unwrap());
    assert_eq!(shape, [2, 2, 3]);
    assert_eq!(px[..6], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    assert_eq!(
        unpack(&call("depth", &[t("out/a.png")]).unwrap()).1,
        [8.0, 4.0]
    );
    // a picture with no alpha reads with alpha 1
    call("write", &[t("out/a-none.png"), color()]).unwrap();
    let (shape, px) = unpack(&call("read_alpha", &[t("out/a-none.png")]).unwrap());
    assert_eq!(shape, [2, 2, 4]);
    assert!(px.chunks(4).all(|p| p[3] == 1.0), "{px:?}");
    // resized, alpha stays
    let (shape, _) = unpack(&call("resize", &[floats(vec![2], vec![4.0, 6.0]), clear()]).unwrap());
    assert_eq!(shape, [4, 6, 4]);
}

#[test]
fn sixteen_bits_a_channel() {
    let r = im();
    let call = |f: &str, a: &[Value]| r.call("image", f, a);
    // levels 8 bits cannot hold: k / 65535
    let k = |n: u16| f64::from(n) / 65535.0;
    let fine = floats(
        vec![1, 2, 4],
        vec![k(1), k(257), k(32768), k(65534), k(40000), k(3), 0.0, 1.0],
    );
    assert_eq!(
        call("write16", &[t("out/f.png"), fine.clone()]).unwrap(),
        Value::Int(2)
    );
    assert_eq!(
        unpack(&call("read_alpha", &[t("out/f.png")]).unwrap()),
        unpack(&fine)
    );
    assert_eq!(
        unpack(&call("depth", &[t("out/f.png")]).unwrap()).1,
        [16.0, 4.0]
    );
    // gray and color at 16 bits, read back exactly
    let gray = floats(vec![1, 3], vec![k(1), k(2), k(65535)]);
    call("write16", &[t("out/g16.png"), gray.clone()]).unwrap();
    assert_eq!(
        unpack(&call("read", &[t("out/g16.png")]).unwrap()),
        unpack(&gray)
    );
    assert_eq!(
        unpack(&call("depth", &[t("out/g16.png")]).unwrap()).1,
        [16.0, 1.0]
    );
    // the same values at 8 bits are rounded: 1 / 65535 is black
    call("write", &[t("out/g8.png"), gray]).unwrap();
    assert_eq!(
        unpack(&call("read", &[t("out/g8.png")]).unwrap()).1,
        [0.0, 0.0, 1.0]
    );
    // only a PNG holds 16 bits here
    let e = call("write16", &[t("out/f.jpg"), fine]).unwrap_err();
    assert!(e.to_string().contains("16 bits a channel"), "{e}");
}

#[test]
fn floats_as_they_are() {
    let r = im();
    let call = |f: &str, a: &[Value]| r.call("image", f, a);
    // scene-linear values: above 1, below 0, tiny; each one an f32
    let linear = floats(
        vec![1, 2, 4],
        vec![0.0, 0.25, 16.5, 1.0, -0.5, 1.0e-6_f32.into(), 1024.0, 0.5],
    );
    assert_eq!(
        call("write", &[t("out/l.exr"), linear.clone()]).unwrap(),
        Value::Int(2)
    );
    assert_eq!(
        unpack(&call("read_alpha", &[t("out/l.exr")]).unwrap()),
        unpack(&linear)
    );
    assert_eq!(
        unpack(&call("depth", &[t("out/l.exr")]).unwrap()).1,
        [32.0, 4.0]
    );
    // without alpha; read drops it
    let rgb = floats(vec![1, 1, 3], vec![2.0, 3.0, 4.0]);
    call("write", &[t("out/rgb.exr"), rgb.clone()]).unwrap();
    assert_eq!(
        unpack(&call("read", &[t("out/rgb.exr")]).unwrap()),
        unpack(&rgb)
    );
    assert_eq!(
        unpack(&call("read", &[t("out/l.exr")]).unwrap()).1,
        [0.0, 0.25, 16.5, -0.5, f64::from(1.0e-6_f32), 1024.0]
    );
    // a gray array is written in color, its value in each channel
    call(
        "write",
        &[t("out/gray.exr"), floats(vec![1, 2], vec![1.5, 2.5])],
    )
    .unwrap();
    assert_eq!(
        unpack(&call("read", &[t("out/gray.exr")]).unwrap()),
        (vec![1, 2, 3], vec![1.5, 1.5, 1.5, 2.5, 2.5, 2.5])
    );
}

#[test]
fn alpha_errors_name_the_problem() {
    let r = im();
    let msg = |f: &str, a: &[Value]| r.call("image", f, a).unwrap_err().to_string();
    let five = floats(vec![1, 1, 5], vec![0.0; 5]);
    assert!(msg("write", &[t("x.png"), five]).contains("h by w by 4"));
    // a JPEG has no alpha: refused, not dropped without a word
    assert!(msg("write", &[t("out/a.jpg"), clear()]).contains("a JPEG has no alpha"));
    assert!(msg("read_alpha", &[t("missing.png")]).contains("missing.png"));
    assert!(msg("depth", &[t("../x.png")]).contains("no .."));
}
