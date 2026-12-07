use crate::hp_float::HpFloat;

#[derive(Debug, Clone, PartialEq, Copy, PartialOrd)]
/// A numeric value.
///
/// Can be created with `Number::from()`.
///
/// `Number` can represent unsigned integers, signed integers, or floating point numbers.
///
/// Most functionality needed for interacting with the underlying number is provided trough the struct itself.
///
/// `Number` implements `From` for all primitive numeric types.
///
/// # Examples
/// ```rust
/// use aequa::Number;
///
/// let num_float = Number::from(42.69);
/// let num_unsigned = Number::from(u8::from(42));
/// let num_integer = Number::from(-42);
///
/// assert!(num_float.is_float());
/// assert!(num_unsigned.is_unsigned());
/// assert!(num_integer.is_integer());
///
/// assert_eq!(num_float.into_usize(), None);
/// assert_eq!(num_unsigned.into_usize(), Some(42));
///
/// assert_eq!(num_integer.as_string(), "-42".to_string());
/// ```
pub enum Number {
    /// An unsigned integer
    Unsigned(usize),
    /// An integer
    Integer(isize),
    /// A float
    Float(f64),
}

// -----------------------------------------------------------
//                     General implementations
// -----------------------------------------------------------

impl Number {
    /// Returns the value as a `HpFloat`
    ///
    /// # Panics
    /// `HpFloat`'s value is an `i128`, `Number::Integer`'s value is an `isize` and `Number::Unsigned`'s value is an `usize`.
    /// These two types are not guaranteed to fit in an `i128`.
    ///
    /// `HpFloat` cannot represent `NaN` or `Infinity`.
    ///
    /// # Note
    /// Casting a `Number::Float` to a `HpFloat` is lossless.
    /// However, any inaccuracies because of IEEE-754 will also be kept.
    #[must_use]
    pub fn into_hp_float(self) -> HpFloat {
        match self {
            Number::Float(f) => f.into(),
            Number::Integer(i) => HpFloat::new(i.try_into().expect("integer overflow"), 0),
            Number::Unsigned(u) => HpFloat::new(u.try_into().expect("integer overflow"), 0),
        }
    }
    /// Returns the value as a `HpFloat`
    ///
    /// # Panics
    /// `HpFloat`'s value is an `i128`, `Number::Integer`'s value is an `isize` and `Number::Unsigned`'s value is an `usize`.
    /// These two types are not guaranteed to fit in an `i128`.
    ///
    /// `HpFloat` cannot represent `NaN` or `Infinity`.
    ///
    /// # Note
    /// Casting a `Number::Float` to a `HpFloat` is lossless.
    /// However, any inaccuracies because of IEEE-754 will also be kept.
    ///
    /// # Returns
    /// The value as a `HpFloat`.
    ///
    /// It is owned, in contrast to all other 'as_' functions because of the need to cast the
    /// values into an `HpFloat`.
    #[must_use]
    pub fn as_hp_float(&self) -> HpFloat {
        self.into_hp_float()
    }
    /// Returns the value as an unsigned integer if it is a `Number::Unsigned`
    /// Returns `None` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_u = Number::from(u8::from(42));
    /// let num_f = Number::from(42.69);
    ///
    /// assert_eq!(num_u.into_usize(), Some(42));
    /// assert_eq!(num_f.into_usize(), None);
    /// ```
    #[must_use]
    pub fn into_usize(self) -> Option<usize> {
        match self {
            Number::Unsigned(u) => Some(u),
            _ => None,
        }
    }

    /// Returns the value as an integer if it is a `Number::Integer`
    /// Returns `None` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_i = Number::from(-42);
    /// let num_f = Number::from(42.69);
    ///
    /// assert_eq!(num_i.into_isize(), Some(-42));
    /// assert_eq!(num_f.into_isize(), None);
    /// ```
    #[must_use]
    pub fn into_isize(self) -> Option<isize> {
        match self {
            Number::Integer(i) => Some(i),
            _ => None,
        }
    }

    /// Returns the value as a float if it is a `Number::Float`
    /// Returns `None` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_f = Number::from(42.69);
    /// let num_i = Number::from(-42);
    ///
    /// assert_eq!(num_f.into_f64(), Some(42.69));
    /// assert_eq!(num_i.into_f64(), None);
    /// ```
    #[must_use]
    pub fn into_f64(self) -> Option<f64> {
        match self {
            Number::Float(f) => Some(f),
            _ => None,
        }
    }

    /// Returns `true` if the number is an unsigned integer
    /// Returns `false` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_u = Number::from(u8::from(42));
    /// assert!(num_u.is_unsigned());
    /// ```
    #[must_use]
    pub fn is_unsigned(&self) -> bool {
        matches!(self, Number::Unsigned(_))
    }

    /// Returns `true` if the number is an integer
    /// Returns `false` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_i = Number::from(-42);
    /// assert!(num_i.is_integer());
    /// ```
    #[must_use]
    pub fn is_integer(&self) -> bool {
        matches!(self, Number::Integer(_))
    }

    /// Returns `true` if the number is a float
    /// Returns `false` for all other variants
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_f = Number::from(42.69);
    /// assert!(num_f.is_float());
    /// ```
    #[must_use]
    pub fn is_float(&self) -> bool {
        matches!(self, Number::Float(_))
    }

    /// Returns the number formatted as an ASCII string
    ///
    /// # Example
    /// ```rust
    /// use aequa::Number;
    ///
    /// let num_u = Number::from(42);
    /// assert_eq!(num_u.as_string(), "42".to_string());
    ///
    /// let num_i = Number::from(-42);
    /// assert_eq!(num_i.as_string(), "-42".to_string());
    ///
    /// let num_f = Number::from(42.69);
    /// assert_eq!(num_f.as_string(), "42.69".to_string());
    /// ```
    #[must_use]
    pub fn as_string(&self) -> String {
        match self {
            Number::Unsigned(u) => format!("{u}"),
            Number::Integer(i) => format!("{i}"),
            Number::Float(f) => format!("{f}"),
        }
    }
}

// -----------------------------------------------------------
//                     From implementations
// -----------------------------------------------------------

impl TryFrom<&str> for Number {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Ok(i) = value.parse::<usize>() {
            return Ok(Number::Unsigned(i));
        } else if let Ok(i) = value.parse::<isize>() {
            return Ok(Number::Integer(i));
        } else if let Ok(f) = value.parse::<f64>() {
            return Ok(Number::Float(f));
        }

        Err(())
    }
}

impl TryFrom<String> for Number {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
}

impl From<usize> for Number {
    fn from(c: usize) -> Self {
        Number::Unsigned(c)
    }
}

impl From<&usize> for Number {
    fn from(c: &usize) -> Self {
        Number::Unsigned(*c)
    }
}

impl From<u64> for Number {
    fn from(c: u64) -> Self {
        Number::Unsigned(c as usize)
    }
}

impl From<u32> for Number {
    fn from(c: u32) -> Self {
        Number::Unsigned(c as usize)
    }
}

impl From<u16> for Number {
    fn from(c: u16) -> Self {
        Number::Unsigned(c as usize)
    }
}

impl From<u8> for Number {
    fn from(c: u8) -> Self {
        Number::Unsigned(c as usize)
    }
}

impl From<isize> for Number {
    fn from(c: isize) -> Self {
        Number::Integer(c)
    }
}

impl From<&isize> for Number {
    fn from(c: &isize) -> Self {
        Number::Integer(*c)
    }
}

impl From<i64> for Number {
    fn from(c: i64) -> Self {
        Number::Integer(c as isize)
    }
}

impl From<i32> for Number {
    fn from(c: i32) -> Self {
        Number::Integer(c as isize)
    }
}

impl From<i16> for Number {
    fn from(c: i16) -> Self {
        Number::Integer(c as isize)
    }
}

impl From<i8> for Number {
    fn from(c: i8) -> Self {
        Number::Integer(c as isize)
    }
}

impl From<f64> for Number {
    fn from(c: f64) -> Self {
        Number::Float(c)
    }
}

impl From<&f64> for Number {
    fn from(c: &f64) -> Self {
        Number::from(*c)
    }
}

impl From<f32> for Number {
    fn from(c: f32) -> Self {
        Number::Float(f64::from(c))
    }
}

// -----------------------------------------------------------
//                     Display implementation
// -----------------------------------------------------------

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Number::Unsigned(u) => write!(f, "{u}"),
            Number::Integer(i) => write!(f, "{i}"),
            Number::Float(fl) => write!(f, "{fl}"),
        }
    }
}
