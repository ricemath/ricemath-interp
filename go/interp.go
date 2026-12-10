package interp

// Version is the version of the Rust crate being ported.
const Version = "0.1.1"

// Float accepts floating-point types and types with the same underlying type.
type Float interface{ ~float32 | ~float64 }
