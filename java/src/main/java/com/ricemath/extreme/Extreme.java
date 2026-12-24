package com.ricemath.extreme;

/** Extreme value statistics through the C library. All numeric inputs must be finite.
 * Shape is xi: positive shapes have heavy upper tails. Each call owns its native memory.
 */
public final class Extreme {
    private Extreme() {}
    /** A copied C result; location, scale and L-moments use data units; shape and t3 are unitless.
     * @param loc the loc component
     * @param scale the scale component
     * @param shape the shape component
     */
    public record Params(double loc, double scale, double shape) {}

    /** A copied C result; location, scale and L-moments use data units; shape and t3 are unitless.
     * @param loc the loc component
     * @param scale the scale component
     * @param shape the shape component
     */
    public record ParamsF32(float loc, float scale, float shape) {}

    /** A copied C result; location, scale and L-moments use data units; shape and t3 are unitless.
     * @param l1 the l1 component
     * @param l2 the l2 component
     * @param l3 the l3 component
     * @param t3 the t3 component
     */
    public record LMoments(double l1, double l2, double l3, double t3) {}

    /** A copied C result; location, scale and L-moments use data units; shape and t3 are unitless.
     * @param l1 the l1 component
     * @param l2 the l2 component
     * @param l3 the l3 component
     * @param t3 the t3 component
     */
    public record LMomentsF32(float l1, float l2, float l3, float t3) {}

    /** Return the native library version.
     * @return semantic version
     */
    public static String version() { return Native.string("rm_extreme_version"); }

    /** Decode a C error code. Normal statistical calls throw instead of returning a status.
     * @param code a C error code
     * @return error kind
     */
    public static ExtremeException.Kind errorKind(int code) {
        return ExtremeException.Kind.fromCode(Native.integer("rm_extreme_error_kind", code));
    }

    /** Return the native name of a C error kind.
     * @param code a C error code
     * @return static name copied into Java
     */
    public static String errorKindName(int code) {
        return Native.string("rm_extreme_error_kind_name", code);
    }

    /** The sample L-moments in data units and unitless L-skewness.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMoments sampleLMoments(double[] data) {
        Number[] result = Native.call("sample_l_moments", "p", 4, false, false, data);
        return new LMoments(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue(), result[3].doubleValue());
    }

    /** The sample L-moments in data units and unitless L-skewness.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMomentsF32 sampleLMoments(float[] data) {
        Number[] result = Native.call("sample_l_moments_f32", "p", 4, true, false, data);
        return new LMomentsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue(), result[3].floatValue());
    }

    /** The PWM GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static Params gevFitPwm(double[] data) {
        Number[] result = Native.call("gev_fit_pwm", "p", 3, false, false, data);
        return new Params(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue());
    }

    /** The PWM GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static ParamsF32 gevFitPwm(float[] data) {
        Number[] result = Native.call("gev_fit_pwm_f32", "p", 3, true, false, data);
        return new ParamsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue());
    }

    /** The PWM GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static Params gpdFitPwm(double[] data, double threshold) {
        Number[] result = Native.call("gpd_fit_pwm", "pd", 3, false, false, data, threshold);
        return new Params(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue());
    }

    /** The PWM GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static ParamsF32 gpdFitPwm(float[] data, float threshold) {
        Number[] result = Native.call("gpd_fit_pwm_f32", "pf", 3, true, false, data, threshold);
        return new ParamsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue());
    }

    /** The maximum likelihood GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static Params gevFitMle(double[] data) {
        Number[] result = Native.call("gev_fit_mle", "p", 3, false, false, data);
        return new Params(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue());
    }

    /** The maximum likelihood GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static ParamsF32 gevFitMle(float[] data) {
        Number[] result = Native.call("gev_fit_mle_f32", "p", 3, true, false, data);
        return new ParamsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue());
    }

    /** The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static Params gpdFitMle(double[] data, double threshold) {
        Number[] result = Native.call("gpd_fit_mle", "pd", 3, false, false, data, threshold);
        return new Params(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue());
    }

    /** The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static ParamsF32 gpdFitMle(float[] data, float threshold) {
        Number[] result = Native.call("gpd_fit_mle_f32", "pf", 3, true, false, data, threshold);
        return new ParamsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue());
    }

    /** The GEV sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevLogLikelihood(double[] data, double loc, double scale, double shape) {
        return Native.call("gev_log_likelihood", "pddd", 1, false, false, data, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevLogLikelihood(float[] data, float loc, float scale, float shape) {
        return Native.call("gev_log_likelihood_f32", "pfff", 1, true, false, data, loc, scale, shape)[0].floatValue();
    }

    /** The GPD sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdLogLikelihood(double[] data, double threshold, double scale, double shape) {
        return Native.call("gpd_log_likelihood", "pddd", 1, false, false, data, threshold, scale, shape)[0].doubleValue();
    }

    /** The GPD sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdLogLikelihood(float[] data, float threshold, float scale, float shape) {
        return Native.call("gpd_log_likelihood_f32", "pfff", 1, true, false, data, threshold, scale, shape)[0].floatValue();
    }

    /** The sample mean excess in data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double meanExcess(double[] data, double threshold) {
        return Native.call("mean_excess", "pd", 1, false, false, data, threshold)[0].doubleValue();
    }

    /** The sample mean excess in data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float meanExcess(float[] data, float threshold) {
        return Native.call("mean_excess_f32", "pf", 1, true, false, data, threshold)[0].floatValue();
    }

    /** The GEV return level in data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevReturnLevel(double period, double loc, double scale, double shape) {
        return Native.call("gev_return_level", "dddd", 1, false, false, period, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV return level in data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevReturnLevel(float period, float loc, float scale, float shape) {
        return Native.call("gev_return_level_f32", "ffff", 1, true, false, period, loc, scale, shape)[0].floatValue();
    }

    /** The GPD return level in data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdReturnLevel(double period, double rate, double threshold, double scale, double shape) {
        return Native.call("gpd_return_level", "ddddd", 1, false, false, period, rate, threshold, scale, shape)[0].doubleValue();
    }

    /** The GPD return level in data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdReturnLevel(float period, float rate, float threshold, float scale, float shape) {
        return Native.call("gpd_return_level_f32", "fffff", 1, true, false, period, rate, threshold, scale, shape)[0].floatValue();
    }

    /** The GPD mean excess in data units.
     * @param level finite value in data units
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdMeanExcess(double level, double threshold, double scale, double shape) {
        return Native.call("gpd_mean_excess", "dddd", 1, false, false, level, threshold, scale, shape)[0].doubleValue();
    }

    /** The GPD mean excess in data units.
     * @param level finite value in data units
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdMeanExcess(float level, float threshold, float scale, float shape) {
        return Native.call("gpd_mean_excess_f32", "ffff", 1, true, false, level, threshold, scale, shape)[0].floatValue();
    }

    /** The GEV return level gradient in unitless, unitless and data units, respectively.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gevReturnLevelGradient(double period, double loc, double scale, double shape) {
        Number[] result = Native.call("gev_return_level_gradient", "dddd", 3, false, false, period, loc, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue()};
    }

    /** The GEV return level gradient in unitless, unitless and data units, respectively.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gevReturnLevelGradient(float period, float loc, float scale, float shape) {
        Number[] result = Native.call("gev_return_level_gradient_f32", "ffff", 3, true, false, period, loc, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue(), result[2].floatValue()};
    }

    /** The GEV return level variance in squared data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevReturnLevelVariance(double period, double loc, double scale, double shape, double[] cov) {
        Native.checkCov(cov);
        return Native.call("gev_return_level_variance", "ddddp", 1, false, false, period, loc, scale, shape, cov)[0].doubleValue();
    }

    /** The GEV return level variance in squared data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevReturnLevelVariance(float period, float loc, float scale, float shape, float[] cov) {
        Native.checkCov(cov);
        return Native.call("gev_return_level_variance_f32", "ffffp", 1, true, false, period, loc, scale, shape, cov)[0].floatValue();
    }

    /** The GPD return level gradient in data units, unitless and data units, respectively.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdReturnLevelGradient(double period, double rate, double threshold, double scale, double shape) {
        Number[] result = Native.call("gpd_return_level_gradient", "ddddd", 3, false, false, period, rate, threshold, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue()};
    }

    /** The GPD return level gradient in data units, unitless and data units, respectively.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdReturnLevelGradient(float period, float rate, float threshold, float scale, float shape) {
        Number[] result = Native.call("gpd_return_level_gradient_f32", "fffff", 3, true, false, period, rate, threshold, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue(), result[2].floatValue()};
    }

    /** The GPD return level variance in squared data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdReturnLevelVariance(double period, double rate, double threshold, double scale, double shape, double[] cov) {
        Native.checkCov(cov);
        return Native.call("gpd_return_level_variance", "dddddp", 1, false, false, period, rate, threshold, scale, shape, cov)[0].doubleValue();
    }

    /** The GPD return level variance in squared data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdReturnLevelVariance(float period, float rate, float threshold, float scale, float shape, float[] cov) {
        Native.checkCov(cov);
        return Native.call("gpd_return_level_variance_f32", "fffffp", 1, true, false, period, rate, threshold, scale, shape, cov)[0].floatValue();
    }

    /** The GEV pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevPdf(double x, double loc, double scale, double shape) {
        return Native.call("gev_pdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevPdf(float x, float loc, float scale, float shape) {
        return Native.call("gev_pdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GEV log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevLnPdf(double x, double loc, double scale, double shape) {
        return Native.call("gev_ln_pdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevLnPdf(float x, float loc, float scale, float shape) {
        return Native.call("gev_ln_pdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GEV cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevCdf(double x, double loc, double scale, double shape) {
        return Native.call("gev_cdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevCdf(float x, float loc, float scale, float shape) {
        return Native.call("gev_cdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GEV sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevSf(double x, double loc, double scale, double shape) {
        return Native.call("gev_sf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevSf(float x, float loc, float scale, float shape) {
        return Native.call("gev_sf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GEV quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevQuantile(double p, double loc, double scale, double shape) {
        return Native.call("gev_quantile", "dddd", 1, false, false, p, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevQuantile(float p, float loc, float scale, float shape) {
        return Native.call("gev_quantile_f32", "ffff", 1, true, false, p, loc, scale, shape)[0].floatValue();
    }

    /** The GPD pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdPdf(double x, double loc, double scale, double shape) {
        return Native.call("gpd_pdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdPdf(float x, float loc, float scale, float shape) {
        return Native.call("gpd_pdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GPD log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdLnPdf(double x, double loc, double scale, double shape) {
        return Native.call("gpd_ln_pdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdLnPdf(float x, float loc, float scale, float shape) {
        return Native.call("gpd_ln_pdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GPD cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdCdf(double x, double loc, double scale, double shape) {
        return Native.call("gpd_cdf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdCdf(float x, float loc, float scale, float shape) {
        return Native.call("gpd_cdf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GPD sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdSf(double x, double loc, double scale, double shape) {
        return Native.call("gpd_sf", "dddd", 1, false, false, x, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdSf(float x, float loc, float scale, float shape) {
        return Native.call("gpd_sf_f32", "ffff", 1, true, false, x, loc, scale, shape)[0].floatValue();
    }

    /** The GPD quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdQuantile(double p, double loc, double scale, double shape) {
        return Native.call("gpd_quantile", "dddd", 1, false, false, p, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdQuantile(float p, float loc, float scale, float shape) {
        return Native.call("gpd_quantile_f32", "ffff", 1, true, false, p, loc, scale, shape)[0].floatValue();
    }

    /** The GEV mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevMean(double loc, double scale, double shape) {
        return Native.call("gev_mean", "ddd", 1, false, false, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevMean(float loc, float scale, float shape) {
        return Native.call("gev_mean_f32", "fff", 1, true, false, loc, scale, shape)[0].floatValue();
    }

    /** The GEV variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevVariance(double loc, double scale, double shape) {
        return Native.call("gev_variance", "ddd", 1, false, false, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevVariance(float loc, float scale, float shape) {
        return Native.call("gev_variance_f32", "fff", 1, true, false, loc, scale, shape)[0].floatValue();
    }

    /** The GPD mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdMean(double loc, double scale, double shape) {
        return Native.call("gpd_mean", "ddd", 1, false, false, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdMean(float loc, float scale, float shape) {
        return Native.call("gpd_mean_f32", "fff", 1, true, false, loc, scale, shape)[0].floatValue();
    }

    /** The GPD variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdVariance(double loc, double scale, double shape) {
        return Native.call("gpd_variance", "ddd", 1, false, false, loc, scale, shape)[0].doubleValue();
    }

    /** The GPD variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdVariance(float loc, float scale, float shape) {
        return Native.call("gpd_variance_f32", "fff", 1, true, false, loc, scale, shape)[0].floatValue();
    }

    /** The GEV L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMoments gevLMoments(double loc, double scale, double shape) {
        Number[] result = Native.call("gev_l_moments", "ddd", 4, false, false, loc, scale, shape);
        return new LMoments(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue(), result[3].doubleValue());
    }

    /** The GEV L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMomentsF32 gevLMoments(float loc, float scale, float shape) {
        Number[] result = Native.call("gev_l_moments_f32", "fff", 4, true, false, loc, scale, shape);
        return new LMomentsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue(), result[3].floatValue());
    }

    /** The GPD L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMoments gpdLMoments(double loc, double scale, double shape) {
        Number[] result = Native.call("gpd_l_moments", "ddd", 4, false, false, loc, scale, shape);
        return new LMoments(result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue(), result[3].doubleValue());
    }

    /** The GPD L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static LMomentsF32 gpdLMoments(float loc, float scale, float shape) {
        Number[] result = Native.call("gpd_l_moments_f32", "fff", 4, true, false, loc, scale, shape);
        return new LMomentsF32(result[0].floatValue(), result[1].floatValue(), result[2].floatValue(), result[3].floatValue());
    }

    /** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param r unitless count
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevRLargestLogLikelihood(double[] data, long r, double loc, double scale, double shape) {
        return Native.call("gev_r_largest_log_likelihood", "psddd", 1, false, false, data, r, loc, scale, shape)[0].doubleValue();
    }

    /** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param r unitless count
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevRLargestLogLikelihood(float[] data, long r, float loc, float scale, float shape) {
        return Native.call("gev_r_largest_log_likelihood_f32", "psfff", 1, true, false, data, r, loc, scale, shape)[0].floatValue();
    }

    /** The point process log-likelihood of exceedances in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param blocks finite exposure in blocks
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double pointProcessLogLikelihood(double[] data, double threshold, double blocks, double loc, double scale, double shape) {
        return Native.call("point_process_log_likelihood", "pddddd", 1, false, false, data, threshold, blocks, loc, scale, shape)[0].doubleValue();
    }

    /** The point process log-likelihood of exceedances in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param blocks finite exposure in blocks
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float pointProcessLogLikelihood(float[] data, float threshold, float blocks, float loc, float scale, float shape) {
        return Native.call("point_process_log_likelihood_f32", "pfffff", 1, true, false, data, threshold, blocks, loc, scale, shape)[0].floatValue();
    }

    /** The GEV score, 3 values in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gevScore(double[] data, double loc, double scale, double shape) {
        Number[] result = Native.call("gev_score", "pddd", 3, false, false, data, loc, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue()};
    }

    /** The GEV score, 3 values in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gevScore(float[] data, float loc, float scale, float shape) {
        Number[] result = Native.call("gev_score_f32", "pfff", 3, true, false, data, loc, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue(), result[2].floatValue()};
    }

    /** The GEV observed information, 9 values row by row in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gevObservedInformation(double[] data, double loc, double scale, double shape) {
        Number[] result = Native.call("gev_observed_information", "pddd", 9, false, false, data, loc, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue(), result[3].doubleValue(), result[4].doubleValue(), result[5].doubleValue(), result[6].doubleValue(), result[7].doubleValue(), result[8].doubleValue()};
    }

    /** The GEV observed information, 9 values row by row in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gevObservedInformation(float[] data, float loc, float scale, float shape) {
        Number[] result = Native.call("gev_observed_information_f32", "pfff", 9, true, false, data, loc, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue(), result[2].floatValue(), result[3].floatValue(), result[4].floatValue(), result[5].floatValue(), result[6].floatValue(), result[7].floatValue(), result[8].floatValue()};
    }

    /** The GPD score, 2 values in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdScore(double[] data, double threshold, double scale, double shape) {
        Number[] result = Native.call("gpd_score", "pddd", 2, false, false, data, threshold, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue()};
    }

    /** The GPD score, 2 values in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdScore(float[] data, float threshold, float scale, float shape) {
        Number[] result = Native.call("gpd_score_f32", "pfff", 2, true, false, data, threshold, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue()};
    }

    /** The GPD observed information, 4 values row by row in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdObservedInformation(double[] data, double threshold, double scale, double shape) {
        Number[] result = Native.call("gpd_observed_information", "pddd", 4, false, false, data, threshold, scale, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue(), result[2].doubleValue(), result[3].doubleValue()};
    }

    /** The GPD observed information, 4 values row by row in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdObservedInformation(float[] data, float threshold, float scale, float shape) {
        Number[] result = Native.call("gpd_observed_information_f32", "pfff", 4, true, false, data, threshold, scale, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue(), result[2].floatValue(), result[3].floatValue()};
    }

    /** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdProfileLogLikelihood(double[] data, double threshold, double shape) {
        Number[] result = Native.call("gpd_profile_log_likelihood", "pdd", 2, false, false, data, threshold, shape);
        return new double[] {result[0].doubleValue(), result[1].doubleValue()};
    }

    /** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdProfileLogLikelihood(float[] data, float threshold, float shape) {
        Number[] result = Native.call("gpd_profile_log_likelihood_f32", "pff", 2, true, false, data, threshold, shape);
        return new float[] {result[0].floatValue(), result[1].floatValue()};
    }

    /** The GPD shape profile interval, 2 values: lower and upper shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param critical finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdShapeProfileInterval(double[] data, double threshold, double critical) {
        Number[] result = Native.call("gpd_shape_profile_interval", "pdd", 2, false, false, data, threshold, critical);
        return new double[] {result[0].doubleValue(), result[1].doubleValue()};
    }

    /** The GPD shape profile interval, 2 values: lower and upper shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param critical finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdShapeProfileInterval(float[] data, float threshold, float critical) {
        Number[] result = Native.call("gpd_shape_profile_interval_f32", "pff", 2, true, false, data, threshold, critical);
        return new float[] {result[0].floatValue(), result[1].floatValue()};
    }

    /** The gev l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevLKurtosis(double shape) {
        return Native.call("gev_l_kurtosis", "d", 1, false, false, shape)[0].doubleValue();
    }

    /** The gev l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevLKurtosis(float shape) {
        return Native.call("gev_l_kurtosis_f32", "f", 1, true, false, shape)[0].floatValue();
    }

    /** The gpd l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdLKurtosis(double shape) {
        return Native.call("gpd_l_kurtosis", "d", 1, false, false, shape)[0].doubleValue();
    }

    /** The gpd l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdLKurtosis(float shape) {
        return Native.call("gpd_l_kurtosis_f32", "f", 1, true, false, shape)[0].floatValue();
    }

    /** The gev return period result.
     * @param level finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gevReturnPeriod(double level, double loc, double scale, double shape) {
        return Native.call("gev_return_period", "dddd", 1, false, false, level, loc, scale, shape)[0].doubleValue();
    }

    /** The gev return period result.
     * @param level finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gevReturnPeriod(float level, float loc, float scale, float shape) {
        return Native.call("gev_return_period_f32", "ffff", 1, true, false, level, loc, scale, shape)[0].floatValue();
    }

    /** The gpd return period result.
     * @param level finite value in data units
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double gpdReturnPeriod(double level, double rate, double threshold, double scale, double shape) {
        return Native.call("gpd_return_period", "ddddd", 1, false, false, level, rate, threshold, scale, shape)[0].doubleValue();
    }

    /** The gpd return period result.
     * @param level finite value in data units
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float gpdReturnPeriod(float level, float rate, float threshold, float scale, float shape) {
        return Native.call("gpd_return_period_f32", "fffff", 1, true, false, level, rate, threshold, scale, shape)[0].floatValue();
    }

    /** The gev return level interval result.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gevReturnLevelInterval(double period, double loc, double scale, double shape, double[] cov, double z) {
        Native.checkCov(cov);
        Number[] result = Native.call("gev_return_level_interval", "ddddpd", 2, false, false, period, loc, scale, shape, cov, z);
        return new double[] {result[0].doubleValue(), result[1].doubleValue()};
    }

    /** The gev return level interval result.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gevReturnLevelInterval(float period, float loc, float scale, float shape, float[] cov, float z) {
        Native.checkCov(cov);
        Number[] result = Native.call("gev_return_level_interval_f32", "ffffpf", 2, true, false, period, loc, scale, shape, cov, z);
        return new float[] {result[0].floatValue(), result[1].floatValue()};
    }

    /** The gpd return level interval result.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double[] gpdReturnLevelInterval(double period, double rate, double threshold, double scale, double shape, double[] cov, double z) {
        Native.checkCov(cov);
        Number[] result = Native.call("gpd_return_level_interval", "dddddpd", 2, false, false, period, rate, threshold, scale, shape, cov, z);
        return new double[] {result[0].doubleValue(), result[1].doubleValue()};
    }

    /** The gpd return level interval result.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float[] gpdReturnLevelInterval(float period, float rate, float threshold, float scale, float shape, float[] cov, float z) {
        Native.checkCov(cov);
        Number[] result = Native.call("gpd_return_level_interval_f32", "fffffpf", 2, true, false, period, rate, threshold, scale, shape, cov, z);
        return new float[] {result[0].floatValue(), result[1].floatValue()};
    }

    /** The runs cluster count result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static long runsClusterCount(double[] data, double threshold, long run) {
        return Native.call("runs_cluster_count", "pds", 1, false, true, data, threshold, run)[0].longValue();
    }

    /** The runs cluster count result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static long runsClusterCount(float[] data, float threshold, long run) {
        return Native.call("runs_cluster_count_f32", "pfs", 1, true, true, data, threshold, run)[0].longValue();
    }

    /** The runs extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double runsExtremalIndex(double[] data, double threshold, long run) {
        return Native.call("runs_extremal_index", "pds", 1, false, false, data, threshold, run)[0].doubleValue();
    }

    /** The runs extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float runsExtremalIndex(float[] data, float threshold, long run) {
        return Native.call("runs_extremal_index_f32", "pfs", 1, true, false, data, threshold, run)[0].floatValue();
    }

    /** The intervals extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double intervalsExtremalIndex(double[] data, double threshold) {
        return Native.call("intervals_extremal_index", "pd", 1, false, false, data, threshold)[0].doubleValue();
    }

    /** The intervals extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float intervalsExtremalIndex(float[] data, float threshold) {
        return Native.call("intervals_extremal_index_f32", "pf", 1, true, false, data, threshold)[0].floatValue();
    }

    /** The hill estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double hillEstimator(double[] data, long k) {
        return Native.call("hill_estimator", "ps", 1, false, false, data, k)[0].doubleValue();
    }

    /** The hill estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float hillEstimator(float[] data, long k) {
        return Native.call("hill_estimator_f32", "ps", 1, true, false, data, k)[0].floatValue();
    }

    /** The moment estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double momentEstimator(double[] data, long k) {
        return Native.call("moment_estimator", "ps", 1, false, false, data, k)[0].doubleValue();
    }

    /** The moment estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float momentEstimator(float[] data, long k) {
        return Native.call("moment_estimator_f32", "ps", 1, true, false, data, k)[0].floatValue();
    }

    /** The pickands estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static double pickandsEstimator(double[] data, long k) {
        return Native.call("pickands_estimator", "ps", 1, false, false, data, k)[0].doubleValue();
    }

    /** The pickands estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    public static float pickandsEstimator(float[] data, long k) {
        return Native.call("pickands_estimator_f32", "ps", 1, true, false, data, k)[0].floatValue();
    }

    // Measured overloads and lower-level Propagate methods (uncertainty).

    private static final String[] GEV_PDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gevPdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevPdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gevPdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gevPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevPdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevPdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevPdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_pdf", 1, values, stdDevs, correlation, GEV_PDF_NAMES);
    }

    private static final String[] GEV_LN_PDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gevLnPdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLnPdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gevLnPdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gevLnPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLnPdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevLnPdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_ln_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLnPdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_ln_pdf", 1, values, stdDevs, correlation, GEV_LN_PDF_NAMES);
    }

    private static final String[] GEV_CDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gevCdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevCdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gevCdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gevCdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevCdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevCdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_cdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevCdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_cdf", 1, values, stdDevs, correlation, GEV_CDF_NAMES);
    }

    private static final String[] GEV_SF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gevSf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevSf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gevSf(x, loc, scale, shape, null);
    }

    /** The measured overload of gevSf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevSf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevSfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_sf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevSfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_sf", 1, values, stdDevs, correlation, GEV_SF_NAMES);
    }

    private static final String[] GEV_QUANTILE_NAMES = {"p", "loc", "scale", "shape"};

    /** The measured overload of gevQuantile: propagates input uncertainty (quantile) with independent inputs.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevQuantile(Measured p, Measured loc, Measured scale, Measured shape) {
        return gevQuantile(p, loc, scale, shape, null);
    }

    /** The measured overload of gevQuantile with a correlation matrix.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevQuantile(Measured p, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevQuantilePropagate(new double[] {p.value(), loc.value(), scale.value(), shape.value()},
                new double[] {p.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_quantile_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevQuantilePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_quantile", 1, values, stdDevs, correlation, GEV_QUANTILE_NAMES);
    }

    private static final String[] GEV_MEAN_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gevMean: propagates input uncertainty (mean) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevMean(Measured loc, Measured scale, Measured shape) {
        return gevMean(loc, scale, shape, null);
    }

    /** The measured overload of gevMean with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevMean(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevMeanPropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_mean_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_mean", 1, values, stdDevs, correlation, GEV_MEAN_NAMES);
    }

    private static final String[] GEV_VARIANCE_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gevVariance: propagates input uncertainty (variance) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevVariance(Measured loc, Measured scale, Measured shape) {
        return gevVariance(loc, scale, shape, null);
    }

    /** The measured overload of gevVariance with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevVariance(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevVariancePropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_variance_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevVariancePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_variance", 1, values, stdDevs, correlation, GEV_VARIANCE_NAMES);
    }

    private static final String[] GEV_L_KURTOSIS_NAMES = {"shape"};

    /** The measured overload of gevLKurtosis: propagates input uncertainty (L-kurtosis) with independent inputs.
     * @param shape the measured input shape, in plain-function order
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLKurtosis(Measured shape) {
        return gevLKurtosis(shape, null);
    }

    /** The measured overload of gevLKurtosis with a correlation matrix.
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLKurtosis(Measured shape, double[][] correlation) {
        return gevLKurtosisPropagate(new double[] {shape.value()},
                new double[] {shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_l_kurtosis_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLKurtosisPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_l_kurtosis", 1, values, stdDevs, correlation, GEV_L_KURTOSIS_NAMES);
    }

    private static final String[] GEV_L_MOMENTS_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gevLMoments: propagates input uncertainty (outputs l1, l2 and l3 in this order) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLMoments(Measured loc, Measured scale, Measured shape) {
        return gevLMoments(loc, scale, shape, null);
    }

    /** The measured overload of gevLMoments with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLMoments(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevLMomentsPropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_l_moments_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevLMomentsPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_l_moments", 3, values, stdDevs, correlation, GEV_L_MOMENTS_NAMES);
    }

    private static final String[] GPD_PDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gpdPdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdPdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gpdPdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gpdPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdPdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdPdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdPdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_pdf", 1, values, stdDevs, correlation, GPD_PDF_NAMES);
    }

    private static final String[] GPD_LN_PDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gpdLnPdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLnPdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gpdLnPdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gpdLnPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLnPdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdLnPdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_ln_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLnPdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_ln_pdf", 1, values, stdDevs, correlation, GPD_LN_PDF_NAMES);
    }

    private static final String[] GPD_CDF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gpdCdf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdCdf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gpdCdf(x, loc, scale, shape, null);
    }

    /** The measured overload of gpdCdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdCdf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdCdfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_cdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdCdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_cdf", 1, values, stdDevs, correlation, GPD_CDF_NAMES);
    }

    private static final String[] GPD_SF_NAMES = {"x", "loc", "scale", "shape"};

    /** The measured overload of gpdSf: propagates input uncertainty (value of the function) with independent inputs.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdSf(Measured x, Measured loc, Measured scale, Measured shape) {
        return gpdSf(x, loc, scale, shape, null);
    }

    /** The measured overload of gpdSf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdSf(Measured x, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdSfPropagate(new double[] {x.value(), loc.value(), scale.value(), shape.value()},
                new double[] {x.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_sf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdSfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_sf", 1, values, stdDevs, correlation, GPD_SF_NAMES);
    }

    private static final String[] GPD_QUANTILE_NAMES = {"p", "loc", "scale", "shape"};

    /** The measured overload of gpdQuantile: propagates input uncertainty (quantile) with independent inputs.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdQuantile(Measured p, Measured loc, Measured scale, Measured shape) {
        return gpdQuantile(p, loc, scale, shape, null);
    }

    /** The measured overload of gpdQuantile with a correlation matrix.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdQuantile(Measured p, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdQuantilePropagate(new double[] {p.value(), loc.value(), scale.value(), shape.value()},
                new double[] {p.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_quantile_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdQuantilePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_quantile", 1, values, stdDevs, correlation, GPD_QUANTILE_NAMES);
    }

    private static final String[] GPD_MEAN_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gpdMean: propagates input uncertainty (mean) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMean(Measured loc, Measured scale, Measured shape) {
        return gpdMean(loc, scale, shape, null);
    }

    /** The measured overload of gpdMean with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMean(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdMeanPropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_mean_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_mean", 1, values, stdDevs, correlation, GPD_MEAN_NAMES);
    }

    private static final String[] GPD_VARIANCE_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gpdVariance: propagates input uncertainty (variance) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdVariance(Measured loc, Measured scale, Measured shape) {
        return gpdVariance(loc, scale, shape, null);
    }

    /** The measured overload of gpdVariance with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdVariance(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdVariancePropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_variance_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdVariancePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_variance", 1, values, stdDevs, correlation, GPD_VARIANCE_NAMES);
    }

    private static final String[] GPD_L_KURTOSIS_NAMES = {"shape"};

    /** The measured overload of gpdLKurtosis: propagates input uncertainty (L-kurtosis) with independent inputs.
     * @param shape the measured input shape, in plain-function order
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLKurtosis(Measured shape) {
        return gpdLKurtosis(shape, null);
    }

    /** The measured overload of gpdLKurtosis with a correlation matrix.
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLKurtosis(Measured shape, double[][] correlation) {
        return gpdLKurtosisPropagate(new double[] {shape.value()},
                new double[] {shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_l_kurtosis_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLKurtosisPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_l_kurtosis", 1, values, stdDevs, correlation, GPD_L_KURTOSIS_NAMES);
    }

    private static final String[] GPD_L_MOMENTS_NAMES = {"loc", "scale", "shape"};

    /** The measured overload of gpdLMoments: propagates input uncertainty (outputs l1, l2 and l3 in this order) with independent inputs.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLMoments(Measured loc, Measured scale, Measured shape) {
        return gpdLMoments(loc, scale, shape, null);
    }

    /** The measured overload of gpdLMoments with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLMoments(Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gpdLMomentsPropagate(new double[] {loc.value(), scale.value(), shape.value()},
                new double[] {loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_l_moments_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdLMomentsPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_l_moments", 3, values, stdDevs, correlation, GPD_L_MOMENTS_NAMES);
    }

    private static final String[] GEV_RETURN_LEVEL_NAMES = {"period", "loc", "scale", "shape"};

    /** The measured overload of gevReturnLevel: propagates input uncertainty (return level) with independent inputs.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevel(Measured period, Measured loc, Measured scale, Measured shape) {
        return gevReturnLevel(period, loc, scale, shape, null);
    }

    /** The measured overload of gevReturnLevel with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevel(Measured period, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevReturnLevelPropagate(new double[] {period.value(), loc.value(), scale.value(), shape.value()},
                new double[] {period.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_return_level_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_return_level", 1, values, stdDevs, correlation, GEV_RETURN_LEVEL_NAMES);
    }

    private static final String[] GPD_RETURN_LEVEL_NAMES = {"period", "rate", "threshold", "scale", "shape"};

    /** The measured overload of gpdReturnLevel: propagates input uncertainty (return level) with independent inputs.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevel(Measured period, Measured rate, Measured threshold, Measured scale, Measured shape) {
        return gpdReturnLevel(period, rate, threshold, scale, shape, null);
    }

    /** The measured overload of gpdReturnLevel with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevel(Measured period, Measured rate, Measured threshold, Measured scale, Measured shape, double[][] correlation) {
        return gpdReturnLevelPropagate(new double[] {period.value(), rate.value(), threshold.value(), scale.value(), shape.value()},
                new double[] {period.stdDev(), rate.stdDev(), threshold.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_return_level_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_return_level", 1, values, stdDevs, correlation, GPD_RETURN_LEVEL_NAMES);
    }

    private static final String[] GEV_RETURN_PERIOD_NAMES = {"level", "loc", "scale", "shape"};

    /** The measured overload of gevReturnPeriod: propagates input uncertainty (return period) with independent inputs.
     * @param level the measured input level, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnPeriod(Measured level, Measured loc, Measured scale, Measured shape) {
        return gevReturnPeriod(level, loc, scale, shape, null);
    }

    /** The measured overload of gevReturnPeriod with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnPeriod(Measured level, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevReturnPeriodPropagate(new double[] {level.value(), loc.value(), scale.value(), shape.value()},
                new double[] {level.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_return_period_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnPeriodPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_return_period", 1, values, stdDevs, correlation, GEV_RETURN_PERIOD_NAMES);
    }

    private static final String[] GPD_RETURN_PERIOD_NAMES = {"level", "rate", "threshold", "scale", "shape"};

    /** The measured overload of gpdReturnPeriod: propagates input uncertainty (return period) with independent inputs.
     * @param level the measured input level, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnPeriod(Measured level, Measured rate, Measured threshold, Measured scale, Measured shape) {
        return gpdReturnPeriod(level, rate, threshold, scale, shape, null);
    }

    /** The measured overload of gpdReturnPeriod with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnPeriod(Measured level, Measured rate, Measured threshold, Measured scale, Measured shape, double[][] correlation) {
        return gpdReturnPeriodPropagate(new double[] {level.value(), rate.value(), threshold.value(), scale.value(), shape.value()},
                new double[] {level.stdDev(), rate.stdDev(), threshold.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_return_period_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnPeriodPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_return_period", 1, values, stdDevs, correlation, GPD_RETURN_PERIOD_NAMES);
    }

    private static final String[] GPD_MEAN_EXCESS_NAMES = {"level", "threshold", "scale", "shape"};

    /** The measured overload of gpdMeanExcess: propagates input uncertainty (mean excess) with independent inputs.
     * @param level the measured input level, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the mean excess with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMeanExcess(Measured level, Measured threshold, Measured scale, Measured shape) {
        return gpdMeanExcess(level, threshold, scale, shape, null);
    }

    /** The measured overload of gpdMeanExcess with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean excess with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMeanExcess(Measured level, Measured threshold, Measured scale, Measured shape, double[][] correlation) {
        return gpdMeanExcessPropagate(new double[] {level.value(), threshold.value(), scale.value(), shape.value()},
                new double[] {level.stdDev(), threshold.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_mean_excess_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean excess with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdMeanExcessPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_mean_excess", 1, values, stdDevs, correlation, GPD_MEAN_EXCESS_NAMES);
    }

    private static final String[] GEV_RETURN_LEVEL_GRADIENT_NAMES = {"period", "loc", "scale", "shape"};

    /** The measured overload of gevReturnLevelGradient: propagates input uncertainty (outputs d/dloc, d/dscale and d/dshape in this order) with independent inputs.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the outputs d/dloc, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevelGradient(Measured period, Measured loc, Measured scale, Measured shape) {
        return gevReturnLevelGradient(period, loc, scale, shape, null);
    }

    /** The measured overload of gevReturnLevelGradient with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/dloc, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevelGradient(Measured period, Measured loc, Measured scale, Measured shape, double[][] correlation) {
        return gevReturnLevelGradientPropagate(new double[] {period.value(), loc.value(), scale.value(), shape.value()},
                new double[] {period.stdDev(), loc.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gev_return_level_gradient_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/dloc, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gevReturnLevelGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gev_return_level_gradient", 3, values, stdDevs, correlation, GEV_RETURN_LEVEL_GRADIENT_NAMES);
    }

    private static final String[] GPD_RETURN_LEVEL_GRADIENT_NAMES = {"period", "rate", "threshold", "scale", "shape"};

    /** The measured overload of gpdReturnLevelGradient: propagates input uncertainty (outputs d/drate, d/dscale and d/dshape in this order) with independent inputs.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @return the outputs d/drate, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevelGradient(Measured period, Measured rate, Measured threshold, Measured scale, Measured shape) {
        return gpdReturnLevelGradient(period, rate, threshold, scale, shape, null);
    }

    /** The measured overload of gpdReturnLevelGradient with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/drate, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevelGradient(Measured period, Measured rate, Measured threshold, Measured scale, Measured shape, double[][] correlation) {
        return gpdReturnLevelGradientPropagate(new double[] {period.value(), rate.value(), threshold.value(), scale.value(), shape.value()},
                new double[] {period.stdDev(), rate.stdDev(), threshold.stdDev(), scale.stdDev(), shape.stdDev()}, correlation);
    }

    /** Lower-level call of the C gpd_return_level_gradient_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/drate, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    public static Propagation gpdReturnLevelGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gpd_return_level_gradient", 3, values, stdDevs, correlation, GPD_RETURN_LEVEL_GRADIENT_NAMES);
    }
}
