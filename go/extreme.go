// Package extreme provides extreme value statistics for float32 and float64.
// It ports the Rust crate ricemath-extreme in this repository.
// The API is unit-neutral: data, locations, scales, thresholds, levels, and return
// levels share the data unit. Probabilities, shapes, return periods (in blocks or
// observations), and exceedance rates have no unit.
package extreme

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
