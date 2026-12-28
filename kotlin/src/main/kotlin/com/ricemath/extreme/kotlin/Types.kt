// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run: python3 -I tools/gen_kotlin.py

package com.ricemath.extreme.kotlin

/** Location, scale and shape of a fitted curve. */
typealias Params = com.ricemath.extreme.Extreme.Params

/** Location, scale and shape of a float fit. */
typealias ParamsF32 = com.ricemath.extreme.Extreme.ParamsF32

/** The four L-moment fields `l1`, `l2`, `l3` and `t3`. */
typealias LMoments = com.ricemath.extreme.Extreme.LMoments

/** The four L-moment fields in float precision. */
typealias LMomentsF32 = com.ricemath.extreme.Extreme.LMomentsF32

/** A value with a standard deviation. */
typealias Measured = com.ricemath.extreme.Measured

/** A result with a standard deviation, gradients and notes. */
typealias Propagation = com.ricemath.extreme.Propagation

/** The error of a rejected call. */
typealias ExtremeException = com.ricemath.extreme.ExtremeException

/** The kind of an error. */
typealias ErrorKind = com.ricemath.extreme.ExtremeException.Kind
