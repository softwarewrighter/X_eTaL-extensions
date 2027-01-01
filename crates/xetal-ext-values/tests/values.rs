//! The crate against the real evaluator: values a program worked out,
//! across to ABI values and back, with no text in between.

use xetal_arith::Rng;
use xetal_ext_abi::{Array, ArrayData, Value as Abi};
use xetal_ext_values::{Base, Narrow, Published, boxed, f32s, from_abi, mesh, mesh_of, to_abi};
use xetal_value::Value;

/// Run `src` and give its top-level values to `then`.
fn run<R>(src: &str, then: impl FnOnce(&[Value<'_>], &Published<'_>) -> R) -> R {
    let program = xetal_core::lower(src).expect("the program lowers");
    go(&program, then)
}

fn go<'a, R>(
    program: &'a xetal_core::Program,
    then: impl FnOnce(&[Value<'a>], &Published<'a>) -> R,
) -> R {
    let published = Published::new();
    let mut seen: Vec<Value<'a>> = Vec::new();
    {
        let mut hook = published.hook();
        let mut keep = |v: &Value<'a>| {
            hook(v);
            seen.push(v.clone());
        };
        let mut out = Vec::new();
        let mut machine = xetal_step::Machine::new(program, &mut out, Rng::seeded(1)).hooks(
            Some(&mut keep),
            None,
            None,
        );
        machine.finish().expect("the program runs");
    }
    then(&seen, &published)
}

fn floats(shape: &[usize], data: &[f64]) -> Abi {
    Abi::Array(Array::new(shape.to_vec(), ArrayData::Float(data.to_vec())).unwrap())
}

fn ints(shape: &[usize], data: &[i64]) -> Abi {
    Abi::Array(Array::new(shape.to_vec(), ArrayData::Int(data.to_vec())).unwrap())
}

const SQUARE: &str =
    "4 3 r_eshape 0.0 0.0 0.0 1.0 0.0 0.0 1.0 0.0 1.0 0.0 0.0 1.0\n2 3 r_eshape 1 2 3 1 3 4\n";

#[test]
fn the_forks_workload_is_one_mesh() {
    run(SQUARE, |v, _| {
        let m = mesh_of("terrain", &v[0], &v[1], Base::One).unwrap();
        assert_eq!((m.vertices(), m.triangles()), (4, 2));
        assert_eq!(m.indices(), [0, 1, 2, 0, 2, 3]);
        assert_eq!(m.positions()[3..6], [1.0, 0.0, 0.0]);
        assert_eq!(m.positions_f32("terrain", Narrow::Exact).unwrap().len(), 12);
    });
}

#[test]
fn arrays_cross_typed_and_come_back_the_same() {
    run(SQUARE, |v, _| {
        let a = to_abi("t", &v[0]).unwrap();
        assert_eq!(
            a,
            floats(
                &[4, 3],
                &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0]
            )
        );
        let b = to_abi("t", &v[1]).unwrap();
        assert_eq!(b, ints(&[2, 3], &[1, 2, 3, 1, 3, 4]));
        for abi in [a, b] {
            let back: Value<'_> = from_abi("t", &abi).unwrap();
            assert_eq!(to_abi("t", &back).unwrap(), abi);
        }
    });
}

#[test]
fn ranges_cross_as_their_ints() {
    // A lazy range (`Value::Range`, what `r_ange` and `o_ffsets` make
    // inside the evaluator) crosses as the Int vector it stands for.
    let range = Value::Range(xetal_progression::Progression::new(1, 1, 4).unwrap());
    assert_eq!(to_abi("t", &range).unwrap(), ints(&[4], &[1, 2, 3, 4]));
    let empty = Value::Range(xetal_progression::Progression::new(0, 1, 0).unwrap());
    assert_eq!(to_abi("t", &empty).unwrap(), floats(&[0], &[]));
    // And as a program's value, however the evaluator holds it.
    run("r_ange 4\no_ffsets 3\n", |v, _| {
        assert_eq!(to_abi("t", &v[0]).unwrap(), ints(&[4], &[1, 2, 3, 4]));
        assert_eq!(to_abi("t", &v[1]).unwrap(), ints(&[3], &[0, 1, 2]));
    });
}

#[test]
fn windows_cross_as_their_items() {
    // `d_rop` and `t_ake` give a window on the stored vector
    // (`Value::View`) inside the evaluator; it crosses as the vector of
    // its items, a Char window as text, and comes back a plain array.
    let vector = |items: Vec<Value<'static>>| std::rc::Rc::new(xetal_array::Array::vector(items));
    let window = |base, start, len| {
        Value::View(xetal_progression::View::of(&base, start, len).expect("a window"))
    };
    let ints_base = vector([10, 20, 30, 40].map(Value::Int).to_vec());
    let v = window(ints_base, 1, 3);
    assert_eq!(to_abi("t", &v).unwrap(), ints(&[3], &[20, 30, 40]));
    let back: Value<'_> = from_abi("t", &to_abi("t", &v).unwrap()).unwrap();
    assert!(matches!(back, Value::Array(_)));
    let floats_base = vector([1.5, 2.5, 3.5, 4.5].map(Value::Float).to_vec());
    assert_eq!(
        to_abi("t", &window(floats_base, 0, 3)).unwrap(),
        floats(&[3], &[1.5, 2.5, 3.5])
    );
    let chars = std::rc::Rc::new(
        xetal_array::Array::vector("abcd".chars().map(Value::Char).collect())
            .with_kind(xetal_array::Kind::Char),
    );
    assert_eq!(
        to_abi("t", &window(chars, 0, 3)).unwrap(),
        Abi::Text("abc".into())
    );
}

#[test]
fn bytes_cross_as_bytes() {
    // a Byte array is a Byte array both ways, its shape kept, one byte
    // an item; a Byte scalar a Byte array of rank 0, and back a Byte
    let scalar = to_abi("t", &Value::Byte(200)).unwrap();
    assert_eq!(
        scalar,
        Abi::Array(Array::new(vec![], ArrayData::Byte(vec![200])).unwrap())
    );
    let back: Value<'_> = from_abi("t", &scalar).unwrap();
    assert!(matches!(back, Value::Byte(200)));
    let bytes = |items: Vec<u8>| {
        Value::Array(std::rc::Rc::new(
            xetal_array::Array::new(
                vec![2, items.len() / 2],
                items.into_iter().map(Value::Byte).collect(),
            )
            .expect("a matrix")
            .with_kind(xetal_array::Kind::Byte),
        ))
    };
    let crossed = to_abi("t", &bytes(vec![0, 1, 254, 255])).unwrap();
    assert_eq!(
        crossed,
        Abi::Array(Array::new(vec![2, 2], ArrayData::Byte(vec![0, 1, 254, 255])).unwrap())
    );
    let back: Value<'_> = from_abi("t", &crossed).unwrap();
    let Value::Array(a) = &back else {
        panic!("not an array")
    };
    assert_eq!(a.shape(), &[2, 2]);
    assert_eq!(a.kind(), xetal_array::Kind::Byte);
    assert!(matches!(a.data()[3], Value::Byte(255)));
    assert_eq!(to_abi("t", &back).unwrap(), crossed);
    // an empty Byte array stays one
    assert_eq!(
        to_abi("t", &bytes(Vec::new())).unwrap(),
        Abi::Array(Array::new(vec![2, 0], ArrayData::Byte(vec![])).unwrap())
    );
    let mixed = Value::Array(std::rc::Rc::new(xetal_array::Array::vector(vec![
        Value::Byte(1),
        Value::Int(2),
    ])));
    let err = to_abi("t", &mixed).unwrap_err();
    assert!(
        err.message()
            .contains("item 2 is an Int in an array of Byte"),
        "{}",
        err.message()
    );
}

#[test]
fn boxes_cross_one_by_one() {
    // several tables in one value, each its own shape, an empty one too
    run(
        "(e_nclose 2 3 r_eshape 1.5) c_at (e_nclose 0 7 r_eshape 0.0) c_at e_nclose 1 2 r_eshape 4 5\n1 2 3\n(e_nclose 1 2) c_at e_nclose \"ab\"\n",
        |v, _| {
            let t = boxed("city", &v[0]).unwrap();
            assert_eq!(t.len(), 3);
            assert_eq!(t[0], floats(&[2, 3], &[1.5; 6]));
            assert_eq!(t[1], floats(&[0, 7], &[]));
            assert_eq!(t[2], ints(&[1, 2], &[4, 5]));
            assert_eq!(
                boxed("city", &v[1]).unwrap_err().to_string(),
                "city: item 1 is an Int, not a box"
            );
            assert_eq!(
                boxed("city", &Value::Int(3)).unwrap_err().to_string(),
                "city: an Int is not a vector of boxes"
            );
            let mixed = boxed("city", &v[2]).unwrap();
            assert_eq!(mixed[1], Abi::Text("ab".into()));
        },
    );
}

#[test]
fn scalars_text_bools_and_empties_cross() {
    run(
        "7\n2.5\n\"abc\"\n1 2 3 = 1 5 3\n0 3 r_eshape 0.0\n\"\"\n2 2 r_eshape \"abcd\"\n",
        |v, _| {
            assert_eq!(to_abi("t", &v[0]).unwrap(), Abi::Int(7));
            assert_eq!(to_abi("t", &v[1]).unwrap(), Abi::Float(2.5));
            assert_eq!(to_abi("t", &v[2]).unwrap(), Abi::Text("abc".into()));
            assert_eq!(
                to_abi("t", &v[3]).unwrap(),
                Abi::Array(Array::vector(ArrayData::Bool(vec![true, false, true])).unwrap())
            );
            assert_eq!(to_abi("t", &v[4]).unwrap(), floats(&[0, 3], &[]));
            assert_eq!(to_abi("t", &v[5]).unwrap(), Abi::Text(String::new()));
            let grid = to_abi("t", &v[6]).unwrap();
            assert_eq!(
                grid,
                Abi::Array(
                    Array::new(vec![2, 2], ArrayData::Char("abcd".chars().collect())).unwrap()
                )
            );
            for (i, value) in v.iter().enumerate() {
                let abi = to_abi("t", value).unwrap();
                let back: Value<'_> = from_abi("t", &abi).unwrap();
                assert_eq!(to_abi("t", &back).unwrap(), abi, "value {i}");
            }
        },
    );
}

#[test]
fn what_the_abi_does_not_carry_is_refused_by_name() {
    run("{ x -> x }\n(1 2 3 , \"a\")\n", |v, _| {
        let e = to_abi("Game.xtl draw", &v[0]).unwrap_err();
        assert_eq!(
            e.to_string(),
            "Game.xtl draw: a function does not cross the extension boundary"
        );
        assert_eq!(e.caller(), "Game.xtl draw");
        let e = to_abi("Game.xtl draw", &v[1]).unwrap_err();
        assert!(e.message().contains("does not cross"), "{e}");
    });
}

#[test]
fn malformed_meshes_name_the_caller_and_the_place() {
    let good = floats(&[2, 3], &[0.0; 6]);
    let tri = ints(&[1, 3], &[1, 2, 2]);
    let says = |p: &Abi, t: &Abi, base| mesh("snow/chunk", p, t, base).unwrap_err().to_string();
    assert_eq!(
        says(&floats(&[3, 2], &[0.0; 6]), &tri, Base::One),
        "snow/chunk: positions have shape 3 2, not rows of 3"
    );
    assert_eq!(
        says(&floats(&[6], &[0.0; 6]), &tri, Base::One),
        "snow/chunk: positions have shape 6, not rows of 3"
    );
    assert_eq!(
        says(&Abi::Float(1.0), &tri, Base::One),
        "snow/chunk: positions are not an array of rows of 3"
    );
    assert_eq!(
        says(&ints(&[2, 3], &[0; 6]), &tri, Base::One),
        "snow/chunk: positions are Ints, not Floats"
    );
    assert_eq!(
        says(&good, &floats(&[1, 3], &[1.0, 2.0, 2.0]), Base::One),
        "snow/chunk: triangles are Floats, not Ints"
    );
    assert_eq!(
        says(&good, &ints(&[3], &[1, 2, 2]), Base::One),
        "snow/chunk: triangles have shape 3, not rows of 3"
    );
    assert_eq!(
        says(
            &floats(&[2, 3], &[0.0, 0.0, 0.0, 0.0, f64::NAN, 0.0]),
            &tri,
            Base::One
        ),
        "snow/chunk: positions: corner 2 has a coordinate that is not finite (NaN)"
    );
    assert_eq!(
        says(
            &floats(&[2, 3], &[f64::INFINITY, 0.0, 0.0, 0.0, 0.0, 0.0]),
            &tri,
            Base::One
        ),
        "snow/chunk: positions: corner 1 has a coordinate that is not finite (inf)"
    );
    assert_eq!(
        says(&good, &ints(&[2, 3], &[1, 2, 2, 1, 3, 2]), Base::One),
        "snow/chunk: triangles: triangle 2 names corner 3; the corners are 1 to 2"
    );
    assert_eq!(
        says(&good, &ints(&[1, 3], &[0, 1, 2]), Base::One),
        "snow/chunk: triangles: triangle 1 names corner 0; the corners are 1 to 2"
    );
    assert_eq!(
        says(&good, &ints(&[1, 3], &[0, 1, 2]), Base::Zero),
        "snow/chunk: triangles: triangle 1 names corner 2; the corners are 0 to 1"
    );
    assert_eq!(
        says(&good, &ints(&[1, 3], &[-1, 1, 1]), Base::Zero),
        "snow/chunk: triangles: triangle 1 names corner -1; the corners are 0 to 1"
    );
    assert_eq!(
        says(&good, &ints(&[1, 3], &[i64::MIN, 1, 1]), Base::One),
        format!(
            "snow/chunk: triangles: triangle 1 names corner {}; the corners are 1 to 2",
            i64::MIN
        )
    );
    assert_eq!(
        says(&floats(&[0, 3], &[]), &tri, Base::One),
        "snow/chunk: triangles: triangle 1 names corner 1; there are no corners"
    );
    let empty = mesh(
        "snow/chunk",
        &floats(&[0, 3], &[]),
        &ints(&[0, 3], &[]),
        Base::One,
    )
    .unwrap();
    assert_eq!((empty.vertices(), empty.triangles()), (0, 0));
}

#[test]
fn narrowing_is_asked_for_and_checked() {
    assert_eq!(
        f32s("t", &[0.0, 1.5, -2.25], Narrow::Exact).unwrap(),
        [0.0, 1.5, -2.25]
    );
    assert_eq!(f32s("t", &[0.1], Narrow::Rounded).unwrap(), [0.1_f32]);
    let says = |x: f64, policy| f32s("upload", &[1.0, x], policy).unwrap_err().to_string();
    assert_eq!(
        says(0.1, Narrow::Exact),
        "upload: number 2 (0.1) is not exactly an f32"
    );
    assert_eq!(
        says(1e39, Narrow::Rounded),
        "upload: number 2 (1000000000000000000000000000000000000000) is beyond f32's range"
    );
    assert_eq!(
        says(1e-60, Narrow::Rounded),
        "upload: number 2 (0.000000000000000000000000000000000000000000000000000000000001) would round to zero as an f32"
    );
    assert_eq!(
        says(f64::NAN, Narrow::Rounded),
        "upload: number 2 (NaN) is not finite"
    );
    // an f32's own small numbers (subnormals) are kept
    assert_eq!(f32s("t", &[1e-40], Narrow::Rounded).unwrap().len(), 1);
}

#[test]
fn a_host_reads_what_a_program_published() {
    // A function changes a global only by a prefixed name (X_eTaL's M6).
    let src = "h:frame! := 2 3 r_eshape 1.5\nu:s_tep := { k -> h:frame! := h:frame! * k }\nq := u:s_tep 2.0\nu:s_tep\n";
    run(src, |_, published| {
        let frame = published.named("host", "h:frame!").unwrap();
        assert_eq!(to_abi("host", &frame).unwrap(), floats(&[2, 3], &[3.0; 6]));
        assert!(matches!(published.last(), Some(Value::Closure(_))));
        assert_eq!(
            published.named("host", "missing").unwrap_err().to_string(),
            "host: missing is not a variable the program published"
        );
    });
    run("1 + 1\n", |_, published| {
        assert_eq!(
            published.named("host", "frame!").unwrap_err().to_string(),
            "host: the program has published no function yet"
        );
        assert!(matches!(published.last(), Some(Value::Int(2))));
    });
}
