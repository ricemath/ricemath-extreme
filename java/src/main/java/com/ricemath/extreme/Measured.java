package com.ricemath.extreme;

/** A value with a standard deviation, the input of the uncertain overloads.
 * @param value the measured value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation.
     * @throws ExtremeException with kind INVALID_STD_DEV and field std_dev for a negative, infinite or NaN value
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new ExtremeException(new ExtremeException.Detail(ExtremeException.Kind.INVALID_STD_DEV.ordinal(),
                    16, 0, 0, 0, 0.0, stdDev, "std_dev", "std_dev must be finite and not negative"));
        }
    }

    /** An input with no uncertainty.
     * @param x the exact value
     * @return a measured value with zero standard deviation
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
