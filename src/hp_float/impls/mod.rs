use std::fmt::Display;

use std::fmt::Debug;

use crate::hp_float::{E, MAX, MIN, PI, TAU};

pub mod maths;
/// A number with arbitrary precision.
///
/// It trades off speed for precision, and is intended to be used as a drop in replacement for both `f64` and `f32`.
///
/// It follows my "no dependencies but the standard library and libc" philosophy.
///
/// ## Features
///
/// - Arbitrary precision
/// - Fast
/// - No dependencies
/// - Drop-in replacement for `f64` and `f32`
/// - Implements `Eq`, `Ord` and `Hash` in contrast to the float primitives
///
/// ## Usage
///
/// ### Importing
///
/// Add the following to your `Cargo.toml`:
///
/// ```toml
/// [dependencies]
/// aequa = { git = "https://github.com/xqhare/aequa" }
/// ```
///
/// ### In Your Code
///
/// Simply shadow the primitive type to use `Aequa` throughout your module with full precision.
///
/// ```rust
/// use aequa::hp_float::f64; // Shadows primitive f64 locally
///
/// let a: f64 = 0.1.into();
/// let b: f64 = 0.2.into();
///
/// // Standard operators work seamlessly
/// let sum = a + b;
///
/// // Even mixing with literals is supported
/// let result = sum + 0.4;
///
/// assert_eq!(result, 0.7.into());
/// ```
///
/// ## How It Works
///
/// The idea is really quite simple.
///
/// Let's take the infamous example of 0.1 + 0.2:
///
/// If done using IEEE floats: 0.1 + 0.2 = 0.30000000000000004
///
/// If done using Aequa: 0.1 + 0.2 = 0.3
///
/// ### Examples
///
/// 0.1 => (1 * 10^-1) => 1 | 1
/// 0.2 => (2 * 10^-1) => 2 | 1
/// 0.1 + 0.2 => 3(3 * 10^-1) => 3 | 1
///
/// 1.2 + 0.004 = 1.204
/// 1.2 => (12 * 10^-1) => 12 | 1
/// 0.004 => (4 * 10^-3) => 4 | 3
///
/// To add, you align the scales by multiplying the value of the smaller scale by `10^(scale_diff)`:
///
/// `scale_diff` = 3 - 1 = 2
/// 1.2 => (12 * 10^2) | 1 = 1200 | 1
///
/// Then add the values together:
/// 1200 | 1 + 4 | 3 = 1204 | 3
///
/// To go backwards:
///
/// 1. Take the value as a string: "1204"
/// 2. Insert the decimal point 3 places from the right: "1.204"
///
/// If the value is smaller than the scale (e.g., 3 | 1):
///
/// 1. Pad the string with leading zeros: "03"
/// 2. Insert the decimal point: "0.3"
#[derive(Debug, Clone, Copy)]
pub struct HpFloat {
    /// The integer representation of the number (e.g., 1204 for 1.204)
    value: i128,
    /// The power of 10 applied to the value (e.g., 3 for 10^-3)
    ///
    /// # Note
    /// Limited to a `u32` to avoid overflow when multiplying by `i128.pow(scale)`
    /// `10^±4_294_967_295` should really be enough for anyone
    scale: u32,
}
impl Ord for HpFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.scale == other.scale {
            self.value.cmp(&other.value)
        } else if self.scale > other.scale {
            let diff = self.scale - other.scale;
            let adjusted_rhs = other.value.saturating_mul(10i128.saturating_pow(diff));
            self.value.cmp(&adjusted_rhs)
        } else {
            let diff = other.scale - self.scale;
            let adjusted_lhs = self.value.saturating_mul(10i128.saturating_pow(diff));
            adjusted_lhs.cmp(&other.value)
        }
    }
}

impl PartialOrd for HpFloat {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for HpFloat {
    fn eq(&self, other: &Self) -> bool {
        // Fast path for canonicalized floats with matching scales
        if self.scale == other.scale {
            self.value == other.value
        } else {
            self.cmp(other).is_eq()
        }
    }
}

impl Eq for HpFloat {}

impl std::hash::Hash for HpFloat {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
        self.scale.hash(state);
    }
}

impl Default for HpFloat {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl HpFloat {
    /// Cast any integer into an `HpFloat`.
    ///
    /// # Note
    ///
    /// `isize` & `usize` do not implement `Into::<i128>` and cannot be used.
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::cast(123u8);
    /// assert_eq!(float.to_string(), "123");
    /// let float = HpFloat::cast(123u64);
    /// assert_eq!(float.to_string(), "123");
    /// let float = HpFloat::cast(-123i8);
    /// assert_eq!(float.to_string(), "-123");
    /// let float = HpFloat::cast(-123i64);
    /// assert_eq!(float.to_string(), "-123");
    /// ```
    #[must_use]
    pub fn cast<N: Into<i128>>(number: N) -> Self {
        Self::new(number.into(), 0)
    }
    /// Create a new `HpFloat` from a `i128`.
    ///
    /// Convenience function for:
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let int: i128 = -2;
    /// let float = HpFloat::new(int, 0);
    /// let float2 = HpFloat::new_from_int(int);
    /// assert_eq!(float, float2);
    /// ```
    #[must_use]
    pub const fn new_from_int(int: i128) -> Self {
        Self::new(int, 0)
    }
    /// Creates a new `HpFloat` with the given value and scale
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(123, 2);
    /// assert_eq!(float.to_string(), "1.23");
    /// ```
    #[must_use]
    pub const fn new(value: i128, scale: u32) -> Self {
        let mut s = Self { value, scale };
        if s.value == 0 {
            s.scale = 0;
            return s;
        }
        while s.scale > 0 && s.value % 10 == 0 {
            s.value = s.value.saturating_div(10);
            s.scale = s.scale.saturating_sub(1);
        }
        s
    }

    /// Returns true if the value is positive
    #[must_use]
    pub fn is_positive(&self) -> bool {
        self.value > 0
    }

    /// Returns true if the value is negative
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.value < 0
    }

    /// Returns true if the value is zero
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.value == 0
    }

    /// Returns true if the value is one
    #[must_use]
    pub fn is_one(&self) -> bool {
        self.value == 1 && self.scale == 0
    }

    /// Returns true if the value is between two other values
    #[must_use]
    pub fn is_between(&self, min: &Self, max: &Self) -> bool {
        self >= min && self <= max
    }

    /// Creates a new `HpFloat` with a value of 0.0
    #[must_use]
    pub fn new_zero() -> Self {
        Self::new(0, 0)
    }

    /// Creates a new `HpFloat` with the minimum representable value
    #[must_use]
    pub fn new_min() -> Self {
        MIN
    }

    /// Creates a new `HpFloat` with the maximum representable value
    #[must_use]
    pub fn new_max() -> Self {
        MAX
    }

    /// Creates a new `HpFloat` with the value of pi; 32 digits of precision
    #[must_use]
    pub fn new_pi() -> Self {
        PI
    }

    /// Creates a new `HpFloat` with the value of Euler's number; 32 digits of precision
    #[must_use]
    pub fn new_e() -> Self {
        E
    }

    /// Creates a new `HpFloat` with the value of tau; 32 digits of precision
    #[must_use]
    pub fn new_tau() -> Self {
        TAU
    }

    /// Trims trailing zeros from the decimal part to simplify the scale.
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(100, 2);
    /// let trimmed = float.trim_scale();
    /// assert_eq!(trimmed.get_scale(), 0);
    /// ```
    #[must_use]
    pub fn trim_scale(mut self) -> Self {
        while self.scale > 0 && self.value % 10 == 0 {
            self.value = self.value.saturating_div(10);
            self.scale = self.scale.saturating_sub(1);
        }
        self
    }

    /// Returns the integer part of the number
    ///
    /// Use [`get_decimal_part()`](HpFloat::get_decimal_part) to get the decimal part
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(1234, 2);
    /// assert_eq!(float.get_integer_part(), 12);
    /// ```
    #[must_use]
    pub fn get_integer_part(&self) -> i128 {
        self.value / 10i128.saturating_pow(self.scale)
    }

    /// Returns the decimal part of the number
    ///
    /// Use [`get_integer_part()`](HpFloat::get_integer_part) to get the integer part
    ///
    /// # Note
    /// Trailing zeros are removed
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(1234, 2);
    /// assert_eq!(float.get_decimal_part(), 34);
    /// let float2 = HpFloat::new(1230, 2);
    /// assert_eq!(float2.get_decimal_part(), 3);
    /// ```
    #[must_use]
    pub fn get_decimal_part(&self) -> i128 {
        self.value % 10i128.saturating_pow(self.scale)
    }

    /// Returns the value of the number
    ///
    /// Useful for custom serialization
    /// Use `get_scale()` to get the scale
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(123, 2);
    /// assert_eq!(float.get_value(), 123);
    /// ```
    #[must_use]
    pub fn get_value(&self) -> i128 {
        self.value
    }

    /// Returns the scale of the number
    ///
    /// Useful for custom serialization
    /// Use `get_value()` to get the value
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::new(123, 2);
    /// assert_eq!(float.get_scale(), 2);
    /// ```
    #[must_use]
    pub fn get_scale(&self) -> u32 {
        self.scale
    }

    /// Creates a new `HpFloat` with the given value and scale
    ///
    /// Useful for custom deserialization.
    /// Use [`get_value()`](HpFloat::get_value) and [`get_scale()`](HpFloat::get_scale) to get the
    /// value and scale for serialization
    ///
    /// # Arguments
    /// * `value` - The value of the number
    /// * `scale` - The scale of the number
    ///
    /// # Example
    /// ```rust
    /// use aequa::hp_float::HpFloat;
    /// let float = HpFloat::from_value_scale(123, 2);
    /// assert_eq!(float.to_string(), "1.23");
    /// ```
    #[must_use]
    pub fn from_value_scale(value: i128, scale: u32) -> Self {
        Self::new(value, scale)
    }
}

impl From<std::primitive::f64> for HpFloat {
    fn from(f: std::primitive::f64) -> Self {
        // Rust's to_string() uses the Ryu algorithm to find the shortest
        // decimal representation that rounds back to the same float.
        // This is ideal for converting 0.1 back to "0.1" exactly.
        f.to_string().parse().unwrap_or(Self::new(0, 0))
    }
}

impl From<HpFloat> for std::primitive::f64 {
    fn from(val: HpFloat) -> Self {
        val.value as f64 * 10f64.powi(-(val.scale as i32))
    }
}

impl From<std::primitive::f32> for HpFloat {
    fn from(f: std::primitive::f32) -> Self {
        f.to_string().parse().unwrap_or(Self::new(0, 0))
    }
}

impl From<HpFloat> for std::primitive::f32 {
    fn from(val: HpFloat) -> Self {
        val.value as f32 * 10f32.powi(-(val.scale as i32))
    }
}

impl std::str::FromStr for HpFloat {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        // Handle scientific notation if present (e.g., "1e-10")
        if s.contains('e') || s.contains('E') {
            // For now, let's fall back to f64 for scientific notation parsing
            // or we could implement a custom parser later.
            return Ok(std::primitive::f64::from_str(s).map_or(Self::new(0, 0), HpFloat::from));
        }

        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() == 1 {
            return Ok(Self::new(parts[0].parse()?, 0));
        }

        let decimal = parts[1];
        let scale = decimal.len() as u32;
        let combined = format!("{}{}", parts[0], decimal);
        let value = combined.parse()?;

        Ok(Self::new(value, scale))
    }
}

impl Display for HpFloat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let trimmed = self.trim_scale();
        let s = trimmed.value.abs().to_string();
        let sign = if trimmed.value < 0 { "-" } else { "" };

        if trimmed.scale == 0 {
            write!(f, "{sign}{s}")
        } else if trimmed.scale < s.len() as u32 {
            let dot_pos = s.len() - trimmed.scale as usize;
            write!(f, "{}{}.{}", sign, &s[..dot_pos], &s[dot_pos..])
        } else {
            let padding = trimmed.scale as usize - s.len();
            write!(f, "{}0.{}{}", sign, "0".repeat(padding), s)
        }
    }
}

#[test]
fn simple_casting() {
    let f = HpFloat::new(123, 2);
    assert_eq!(Into::<f64>::into(f), 1.23);
    let f2 = HpFloat::from(1.23);
    assert_eq!(Into::<f64>::into(f2), 1.23);
    let f3: HpFloat = 3.14.into();
    assert_eq!(Into::<f64>::into(f3), 3.14);
    let f4 = HpFloat::from(42.000014);
    assert_eq!(Into::<f32>::into(f4), 42.000014);
}

#[test]
fn get_parts() {
    use std::str::FromStr;
    for n in 1..=50_000 {
        let num = format!("{}.{}", n, n);
        let float = HpFloat::from_str(&num).unwrap();
        let int = float.get_integer_part();
        let dec = float.get_decimal_part();
        assert_eq!(int, n);
        assert_eq!(dec.to_string(), format!("{}", n).trim_end_matches('0'));
    }
}
