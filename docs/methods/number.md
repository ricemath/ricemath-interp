# Methods of src/number.rs

## ExactNumber

`ExactNumber` is a sealed input type for exact integer and ratio values. Its implementations are `i32`, `u32`, `i64`, `u64`, `Fraction`, and `(i64, i64)`. `to_fraction` returns the exact value, or `None` for a zero denominator. `to_f64` refuses integers that binary64 cannot represent exactly and converts a ratio with one rounding. A definition.
