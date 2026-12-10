package extreme

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.1"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
