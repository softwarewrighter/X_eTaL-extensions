//! Helpers for reading arguments in handlers.

use xetal_ext_abi::{ArrayData, OwnedError, Value};

/// Checks the argument count (the trampoline already does; this is for
/// handlers shared by several arities).
///
/// # Errors
///
/// InvalidArgument when the count differs.
pub fn expect_count(args: &[Value], n: usize) -> Result<(), OwnedError> {
    if args.len() == n {
        Ok(())
    } else {
        Err(OwnedError::invalid_argument(format!(
            "takes {n} arguments, given {}",
            args.len()
        )))
    }
}

/// The text of a Text value or a Char array of any rank (row-major).
///
/// # Errors
///
/// InvalidArgument for anything else.
pub fn text(v: &Value) -> Result<String, OwnedError> {
    match v {
        Value::Text(t) => Ok(t.clone()),
        Value::Array(a) => match a.data() {
            ArrayData::Char(c) => Ok(c.iter().collect()),
            _ => Err(OwnedError::invalid_argument("expected text (Char)")),
        },
        _ => Err(OwnedError::invalid_argument("expected text (Char)")),
    }
}

/// A numeric scalar (Int, Float, or a one-element Int, Float or Byte
/// array) as a Float.
///
/// # Errors
///
/// InvalidArgument for anything else.
#[allow(clippy::cast_precision_loss)] // Int to Float, as X_eTaL widens
pub fn number(v: &Value) -> Result<f64, OwnedError> {
    match v {
        Value::Int(i) => Ok(*i as f64),
        Value::Float(x) => Ok(*x),
        Value::Array(a) => match a.data() {
            ArrayData::Int(i) if i.len() == 1 => Ok(i[0] as f64),
            ArrayData::Float(x) if x.len() == 1 => Ok(x[0]),
            ArrayData::Byte(b) if b.len() == 1 => Ok(f64::from(b[0])),
            _ => Err(OwnedError::invalid_argument("expected a number")),
        },
        _ => Err(OwnedError::invalid_argument("expected a number")),
    }
}

/// The elements of a numeric value of any rank (row-major) as Floats,
/// with its shape (empty for a scalar). Bytes are numbers, 0 to 255.
///
/// # Errors
///
/// InvalidArgument for Bool, Char or text.
#[allow(clippy::cast_precision_loss)]
pub fn float_vector(v: &Value) -> Result<(Vec<usize>, Vec<f64>), OwnedError> {
    match v {
        Value::Int(i) => Ok((vec![], vec![*i as f64])),
        Value::Float(x) => Ok((vec![], vec![*x])),
        Value::Array(a) => match a.data() {
            ArrayData::Int(i) => Ok((a.shape().to_vec(), i.iter().map(|&i| i as f64).collect())),
            ArrayData::Float(x) => Ok((a.shape().to_vec(), x.clone())),
            ArrayData::Byte(b) => Ok((
                a.shape().to_vec(),
                b.iter().map(|&b| f64::from(b)).collect(),
            )),
            _ => Err(OwnedError::invalid_argument("expected numbers")),
        },
        _ => Err(OwnedError::invalid_argument("expected numbers")),
    }
}

/// The bytes of a Byte array of any rank (row-major), with its shape:
/// a file's contents, an encoded picture, a frame for a program's
/// standard input. Ints from 0 to 255 are taken as bytes too, as a
/// program that has no Byte array at hand gives them.
///
/// # Errors
///
/// InvalidArgument for anything else, and for an Int outside 0 to 255
/// (named by its place, from 1).
pub fn bytes(v: &Value) -> Result<(Vec<usize>, Vec<u8>), OwnedError> {
    let narrow = |ints: &[i64]| {
        ints.iter()
            .enumerate()
            .map(|(i, &n)| {
                u8::try_from(n).map_err(|_| {
                    OwnedError::invalid_argument(format!(
                        "expected bytes: item {} is {n}, not 0 to 255",
                        i + 1
                    ))
                })
            })
            .collect::<Result<Vec<u8>, _>>()
    };
    match v {
        Value::Int(n) => Ok((vec![], narrow(&[*n])?)),
        Value::Array(a) => match a.data() {
            ArrayData::Byte(b) => Ok((a.shape().to_vec(), b.clone())),
            ArrayData::Int(i) => Ok((a.shape().to_vec(), narrow(i)?)),
            _ => Err(OwnedError::invalid_argument("expected bytes (Byte)")),
        },
        _ => Err(OwnedError::invalid_argument("expected bytes (Byte)")),
    }
}

/// A Byte vector as a result.
///
/// # Errors
///
/// ExtensionFailure when there are more bytes than ABI V1 carries in
/// one value (64 Mi).
pub fn byte_vector(bytes: Vec<u8>) -> Result<Value, OwnedError> {
    xetal_ext_abi::Array::bytes(bytes)
        .map(Value::Array)
        .map_err(|e| OwnedError::failure(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use xetal_ext_abi::Array;

    #[test]
    fn bytes_are_read_with_their_shape() {
        let m = Value::Array(Array::new(vec![1, 3], ArrayData::Byte(vec![0, 128, 255])).unwrap());
        assert_eq!(bytes(&m), Ok((vec![1, 3], vec![0, 128, 255])));
        let ints = Value::Array(Array::vector(ArrayData::Int(vec![0, 255])).unwrap());
        assert_eq!(bytes(&ints), Ok((vec![2], vec![0, 255])));
        assert_eq!(bytes(&Value::Int(7)), Ok((vec![], vec![7])));
        let wide = Value::Array(Array::vector(ArrayData::Int(vec![1, 256])).unwrap());
        assert_eq!(
            bytes(&wide).unwrap_err().message(),
            "expected bytes: item 2 is 256, not 0 to 255"
        );
        assert!(bytes(&Value::Int(-1)).is_err());
        assert!(bytes(&Value::Text("x".into())).is_err());
        assert!(bytes(&Value::Float(1.0)).is_err());
        // bytes are numbers to a function that takes numbers
        assert_eq!(float_vector(&m), Ok((vec![1, 3], vec![0.0, 128.0, 255.0])));
        let one = Value::Array(Array::new(vec![], ArrayData::Byte(vec![200])).unwrap());
        assert_eq!(number(&one), Ok(200.0));
        assert_eq!(
            byte_vector(vec![1, 2]),
            Ok(Value::Array(Array::bytes(vec![1, 2]).unwrap()))
        );
    }
}
