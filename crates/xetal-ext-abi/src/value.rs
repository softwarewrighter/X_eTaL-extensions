//! Owned values: what hosts and extension authors work with.

use crate::error::{ErrorCode, ValueError};
use crate::model::{MAX_ELEMENTS, MAX_RANK};

/// An X_eTaL value as it crosses the boundary: a scalar, text (a Char
/// vector), or a dense array of any rank.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Array(Array),
}

/// The elements of an array, row-major.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayData {
    Bool(Vec<bool>),
    Int(Vec<i64>),
    Float(Vec<f64>),
    Char(Vec<char>),
    /// Bytes, 0 to 255 each (X_eTaL's Byte).
    Byte(Vec<u8>),
}

impl ArrayData {
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Bool(v) => v.len(),
            Self::Int(v) => v.len(),
            Self::Float(v) => v.len(),
            Self::Char(v) => v.len(),
            Self::Byte(v) => v.len(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A dense array: a shape and as many elements as its product.
#[derive(Clone, Debug, PartialEq)]
pub struct Array {
    shape: Vec<usize>,
    data: ArrayData,
}

impl Array {
    /// An array of the given shape.
    ///
    /// # Errors
    ///
    /// When the rank is above 9, the element count is above the V1
    /// bound, or the data does not have the shape's element count.
    pub fn new(shape: Vec<usize>, data: ArrayData) -> Result<Self, ValueError> {
        if shape.len() > MAX_RANK {
            return Err(ValueError::RankTooHigh(shape.len()));
        }
        let expected = element_count(&shape)?;
        if expected != data.len() {
            return Err(ValueError::LengthMismatch {
                expected,
                got: data.len(),
            });
        }
        Ok(Self { shape, data })
    }

    /// A Byte vector: a file's bytes, an encoded picture.
    ///
    /// # Errors
    ///
    /// When there are more bytes than the V1 bound.
    pub fn bytes(bytes: Vec<u8>) -> Result<Self, ValueError> {
        Self::vector(ArrayData::Byte(bytes))
    }

    /// A vector (rank 1) of the data.
    ///
    /// # Errors
    ///
    /// When there are more elements than the V1 bound.
    pub fn vector(data: ArrayData) -> Result<Self, ValueError> {
        Self::new(vec![data.len()], data)
    }

    #[must_use]
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    #[must_use]
    pub fn rank(&self) -> usize {
        self.shape.len()
    }

    #[must_use]
    pub fn data(&self) -> &ArrayData {
        &self.data
    }

    #[must_use]
    pub fn into_data(self) -> ArrayData {
        self.data
    }
}

/// The product of a shape, bounded by [`MAX_ELEMENTS`].
pub(crate) fn element_count(shape: &[usize]) -> Result<usize, ValueError> {
    let mut n: usize = 1;
    for &axis in shape {
        n = n.checked_mul(axis).ok_or(ValueError::TooManyElements)?;
    }
    if n > MAX_ELEMENTS {
        return Err(ValueError::TooManyElements);
    }
    Ok(n)
}

/// An error a function returns: the kind of failure (its status
/// code), a message, and, when the extension chose one, a code of its
/// own that a host gives the program as the error's code.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnedError {
    code: ErrorCode,
    message: String,
    chosen: Option<String>,
}

impl OwnedError {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            chosen: None,
        }
    }

    /// The same error under a code the extension chooses (`no-program`,
    /// `bad-timeout`): lowercase letters, digits and hyphens, beginning
    /// with a letter ([`valid_error_code`]). A program traps it by that
    /// code. One that is not a code is refused by the host when the
    /// error crosses.
    ///
    /// [`valid_error_code`]: crate::valid_error_code
    #[must_use]
    pub fn coded(mut self, code: impl Into<String>) -> Self {
        self.chosen = Some(code.into());
        self
    }

    /// The code the extension chose, if it chose one.
    #[must_use]
    pub fn chosen_code(&self) -> Option<&str> {
        self.chosen.as_deref()
    }

    /// The arguments were the wrong kind or shape.
    #[must_use]
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidArgument, message)
    }

    /// The function ran and failed.
    #[must_use]
    pub fn failure(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::ExtensionFailure, message)
    }

    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}
