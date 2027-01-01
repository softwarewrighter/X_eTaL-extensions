//! Evaluator values to ABI values and back.

use std::rc::Rc;

use xetal_array::Kind;
use xetal_ext_abi::{Array, ArrayData, Value as Abi};
use xetal_value::Value;

use crate::Error;

/// The evaluator's value as an ABI value.
///
/// Int, Float and Bool scalars cross as they are; a Char vector is
/// text; any other array is dense, its items all of one kind (Int,
/// Float, Bool or Char), row-major, its shape kept; a lazy range is the
/// Int vector it stands for, and a window on a vector (what `d_rop` and
/// `t_ake` give) the vector of its items. A Char scalar is a Char array of rank 0.
/// A Byte array (0 to 255 each) crosses as a Byte array, one byte an
/// item, its shape kept; a Byte scalar is a Byte array of rank 0.
/// An empty array of numbers is a Float array: the evaluator does not
/// say which number an empty array holds.
///
/// # Errors
///
/// When the value is not one the ABI carries (a function, a tuple, a
/// box, a tag, an event), when an array's items are not all of one
/// kind (the first that differs is named), or when it is above the
/// ABI's bounds.
pub fn to_abi(caller: &str, value: &Value<'_>) -> Result<Abi, Error> {
    match value {
        Value::Int(n) => Ok(Abi::Int(*n)),
        Value::Float(x) => Ok(Abi::Float(*x)),
        Value::Bool(b) => Ok(Abi::Bool(*b)),
        Value::Byte(b) => array(caller, Vec::new(), ArrayData::Byte(vec![*b])),
        Value::Char(c) => array(caller, Vec::new(), ArrayData::Char(vec![*c])),
        Value::Array(a) => stored(caller, a),
        // A window on a stored vector (`d_rop`, `t_ake`): its items, as
        // the vector it stands for (a Char window is text).
        Value::View(v) => stored(caller, &v.items()),
        // A lazy range (`r_ange n`, `o_ffsets n`): its Ints, as the array
        // it stands for.
        Value::Range(p) => {
            let a =
                xetal_value::range_array(p).map_err(|e| Error::new(caller, format!("{e:?}")))?;
            let data = dense(caller, a.data(), a.kind())?;
            array(caller, a.shape().to_vec(), data)
        }
        other => Err(Error::new(
            caller,
            format!("{} does not cross the extension boundary", name(other)),
        )),
    }
}

/// Each item of a vector of boxes as an ABI value: how a program gives
/// a host several arrays in one value (`(e_nclose a) c_at e_nclose b`),
/// each its own shape and kind. A vector of plain items is refused.
///
/// # Errors
///
/// When the value is not a vector of boxes, or a box holds a value
/// [`to_abi`] refuses (its error, naming the box by its number from 1).
pub fn boxed(caller: &str, value: &Value<'_>) -> Result<Vec<Abi>, Error> {
    let items = match value {
        Value::Array(a) if a.rank() == 1 => a.data().to_vec(),
        Value::View(v) => v.items().data().to_vec(),
        other => {
            return Err(Error::new(
                caller,
                format!("{} is not a vector of boxes", name(other)),
            ));
        }
    };
    items
        .iter()
        .enumerate()
        .map(|(i, item)| match item {
            Value::Boxed(inner) => to_abi(caller, inner)
                .map_err(|e| Error::new(caller, format!("box {}: {}", i + 1, e.message()))),
            other => Err(Error::new(
                caller,
                format!("item {} is {}, not a box", i + 1, name(other)),
            )),
        })
        .collect()
}

/// An ABI value as the evaluator's value: text is a Char vector, a
/// Byte array the evaluator's Bytes, an array of rank 0 its one item (the evaluator's scalars are never
/// arrays).
///
/// # Errors
///
/// When the evaluator refuses the array's shape.
pub fn from_abi<'a>(caller: &str, value: &Abi) -> Result<Value<'a>, Error> {
    Ok(match value {
        Abi::Int(n) => Value::Int(*n),
        Abi::Float(x) => Value::Float(*x),
        Abi::Bool(b) => Value::Bool(*b),
        Abi::Text(t) => {
            let chars: Vec<Value<'a>> = t.chars().map(Value::Char).collect();
            Value::Array(Rc::new(
                xetal_array::Array::vector(chars).with_kind(Kind::Char),
            ))
        }
        Abi::Array(a) => {
            let (items, kind): (Vec<Value<'a>>, Kind) = match a.data() {
                ArrayData::Int(v) => (v.iter().map(|n| Value::Int(*n)).collect(), Kind::Number),
                ArrayData::Float(v) => (v.iter().map(|x| Value::Float(*x)).collect(), Kind::Number),
                ArrayData::Bool(v) => (v.iter().map(|b| Value::Bool(*b)).collect(), Kind::Number),
                ArrayData::Char(v) => (v.iter().map(|c| Value::Char(*c)).collect(), Kind::Char),
                ArrayData::Byte(v) => (v.iter().map(|b| Value::Byte(*b)).collect(), Kind::Byte),
            };
            if a.rank() == 0 {
                return items
                    .into_iter()
                    .next()
                    .ok_or_else(|| Error::new(caller, "a scalar array with no item"));
            }
            let made = xetal_array::Array::new(a.shape().to_vec(), items)
                .map_err(|e| Error::new(caller, format!("{e:?}")))?;
            Value::Array(Rc::new(made.with_kind(kind)))
        }
    })
}

/// A stored array: a Char vector is text, any other array dense.
fn stored(caller: &str, a: &xetal_array::Array<Value<'_>>) -> Result<Abi, Error> {
    match dense(caller, a.data(), a.kind())? {
        ArrayData::Char(chars) if a.rank() == 1 => Ok(Abi::Text(chars.into_iter().collect())),
        data => array(caller, a.shape().to_vec(), data),
    }
}

fn array(caller: &str, shape: Vec<usize>, data: ArrayData) -> Result<Abi, Error> {
    Array::new(shape, data)
        .map(Abi::Array)
        .map_err(|e| Error::new(caller, e.to_string()))
}

/// The items as one dense kind, decided by the first.
fn dense(caller: &str, items: &[Value<'_>], kind: Kind) -> Result<ArrayData, Error> {
    let mixed = |i: usize, want: &str| {
        Error::new(
            caller,
            format!(
                "item {} is {} in an array of {want}",
                i + 1,
                name(&items[i])
            ),
        )
    };
    match items.first() {
        None => match kind {
            Kind::Char => Ok(ArrayData::Char(Vec::new())),
            Kind::Number => Ok(ArrayData::Float(Vec::new())),
            Kind::Byte => Ok(ArrayData::Byte(Vec::new())),
            Kind::Box => Err(Error::new(
                caller,
                "an array of boxes does not cross the extension boundary",
            )),
        },
        Some(Value::Int(_)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Int(n) => Ok(*n),
                _ => Err(mixed(i, "Int")),
            })
            .collect::<Result<_, _>>()
            .map(ArrayData::Int),
        Some(Value::Byte(_)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Byte(b) => Ok(*b),
                _ => Err(mixed(i, "Byte")),
            })
            .collect::<Result<_, _>>()
            .map(ArrayData::Byte),
        Some(Value::Float(_)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Float(x) => Ok(*x),
                _ => Err(mixed(i, "Float")),
            })
            .collect::<Result<_, _>>()
            .map(ArrayData::Float),
        Some(Value::Bool(_)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Bool(b) => Ok(*b),
                _ => Err(mixed(i, "Bool")),
            })
            .collect::<Result<_, _>>()
            .map(ArrayData::Bool),
        Some(Value::Char(_)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Char(c) => Ok(*c),
                _ => Err(mixed(i, "Char")),
            })
            .collect::<Result<_, _>>()
            .map(ArrayData::Char),
        Some(other) => Err(Error::new(
            caller,
            format!(
                "an array of {} does not cross the extension boundary",
                plural(other)
            ),
        )),
    }
}

/// A value's kind, as a message says it.
fn name(value: &Value<'_>) -> &'static str {
    match value {
        Value::Int(_) => "an Int",
        Value::Float(_) => "a Float",
        Value::Bool(_) => "a Bool",
        Value::Char(_) => "a Char",
        Value::Byte(_) => "a Byte",
        Value::Tag(..) => "a tag",
        Value::Unit => "the unit value",
        Value::Array(_) => "an array",
        Value::Range(_) => "a range",
        Value::View(_) => "an array",
        Value::Boxed(_) => "a box",
        Value::Closure(_) | Value::Prim(_) => "a function",
        Value::Error(_) => "an error",
        Value::Outcome(_) => "a handler's outcome",
        Value::Event(_) => "an event",
        Value::Tuple(_) => "a tuple",
    }
}

fn plural(value: &Value<'_>) -> &'static str {
    match value {
        Value::Boxed(_) | Value::Array(_) => "boxes",
        Value::Tuple(_) => "tuples",
        Value::Closure(_) | Value::Prim(_) => "functions",
        Value::Tag(..) => "tags",
        _ => "values the ABI does not carry",
    }
}
