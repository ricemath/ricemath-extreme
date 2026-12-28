// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run: python3 -I tools/gen_kotlin.py

package com.ricemath.extreme.kotlin

import com.ricemath.extreme.Extreme as JavaExtreme

/** Extreme value statistics through the Java package. Each function calls the Java
 * method of the same name; this layer adds names, default arguments and docs only.
 * Shape is xi: positive shapes have heavy upper tails. */
object Extreme {
    /**
     * Return the native library version.
     * @return semantic version
     */
    @JvmStatic
    fun version(): String = JavaExtreme.version()

    /**
     * Decode a C error code. Normal statistical calls throw instead of returning a status.
     * @param code a C error code
     * @return error kind
     */
    @JvmStatic
    fun errorKind(code: Int): ErrorKind = JavaExtreme.errorKind(code)

    /**
     * Return the native name of a C error kind.
     * @param code a C error code
     * @return static name copied into Java
     */
    @JvmStatic
    fun errorKindName(code: Int): String = JavaExtreme.errorKindName(code)

    /**
     * The sample L-moments in data units and unitless L-skewness.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun sampleLMoments(data: DoubleArray): LMoments = JavaExtreme.sampleLMoments(data)

    /**
     * The sample L-moments in data units and unitless L-skewness.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun sampleLMoments(data: FloatArray): LMomentsF32 = JavaExtreme.sampleLMoments(data)

    /**
     * The PWM GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevFitPwm(data: DoubleArray): Params = JavaExtreme.gevFitPwm(data)

    /**
     * The PWM GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevFitPwm(data: FloatArray): ParamsF32 = JavaExtreme.gevFitPwm(data)

    /**
     * The PWM GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdFitPwm(data: DoubleArray, threshold: Double): Params =
        JavaExtreme.gpdFitPwm(data, threshold)

    /**
     * The PWM GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdFitPwm(data: FloatArray, threshold: Float): ParamsF32 =
        JavaExtreme.gpdFitPwm(data, threshold)

    /**
     * The maximum likelihood GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevFitMle(data: DoubleArray): Params = JavaExtreme.gevFitMle(data)

    /**
     * The maximum likelihood GEV fit with location and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevFitMle(data: FloatArray): ParamsF32 = JavaExtreme.gevFitMle(data)

    /**
     * The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdFitMle(data: DoubleArray, threshold: Double): Params =
        JavaExtreme.gpdFitMle(data, threshold)

    /**
     * The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdFitMle(data: FloatArray, threshold: Float): ParamsF32 =
        JavaExtreme.gpdFitMle(data, threshold)

    /**
     * The GEV sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLogLikelihood(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevLogLikelihood(data, loc, scale, shape)

    /**
     * The GEV sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLogLikelihood(data: FloatArray, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevLogLikelihood(data, loc, scale, shape)

    /**
     * The GPD sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLogLikelihood(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdLogLikelihood(data, threshold, scale, shape)

    /**
     * The GPD sample log-likelihood in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLogLikelihood(data: FloatArray, threshold: Float, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdLogLikelihood(data, threshold, scale, shape)

    /**
     * The sample mean excess in data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun meanExcess(data: DoubleArray, threshold: Double): Double =
        JavaExtreme.meanExcess(data, threshold)

    /**
     * The sample mean excess in data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun meanExcess(data: FloatArray, threshold: Float): Float =
        JavaExtreme.meanExcess(data, threshold)

    /**
     * The GEV return level in data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevel(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevReturnLevel(period, loc, scale, shape)

    /**
     * The GEV return level in data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevel(period: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevReturnLevel(period, loc, scale, shape)

    /**
     * The GPD return level in data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevel(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdReturnLevel(period, rate, threshold, scale, shape)

    /**
     * The GPD return level in data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevel(period: Float, rate: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdReturnLevel(period, rate, threshold, scale, shape)

    /**
     * The GPD mean excess in data units.
     * @param level finite value in data units
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdMeanExcess(level: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdMeanExcess(level, threshold, scale, shape)

    /**
     * The GPD mean excess in data units.
     * @param level finite value in data units
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdMeanExcess(level: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdMeanExcess(level, threshold, scale, shape)

    /**
     * The GEV return level gradient in unitless, unitless and data units, respectively.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelGradient(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gevReturnLevelGradient(period, loc, scale, shape)

    /**
     * The GEV return level gradient in unitless, unitless and data units, respectively.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelGradient(period: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gevReturnLevelGradient(period, loc, scale, shape)

    /**
     * The GEV return level variance in squared data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelVariance(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray): Double =
        JavaExtreme.gevReturnLevelVariance(period, loc, scale, shape, cov)

    /**
     * The GEV return level variance in squared data units.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelVariance(period: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f, cov: FloatArray): Float =
        JavaExtreme.gevReturnLevelVariance(period, loc, scale, shape, cov)

    /**
     * The GPD return level gradient in data units, unitless and data units, respectively.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevelGradient(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gpdReturnLevelGradient(period, rate, threshold, scale, shape)

    /**
     * The GPD return level gradient in data units, unitless and data units, respectively.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevelGradient(period: Float, rate: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gpdReturnLevelGradient(period, rate, threshold, scale, shape)

    /**
     * The GPD return level variance in squared data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevelVariance(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray): Double =
        JavaExtreme.gpdReturnLevelVariance(period, rate, threshold, scale, shape, cov)

    /**
     * The GPD return level variance in squared data units.
     * @param period finite unitless value
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnLevelVariance(period: Float, rate: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f, cov: FloatArray): Float =
        JavaExtreme.gpdReturnLevelVariance(period, rate, threshold, scale, shape, cov)

    /**
     * The GEV pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevPdf(x, loc, scale, shape)

    /**
     * The GEV pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevPdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevPdf(x, loc, scale, shape)

    /**
     * The GEV log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLnPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevLnPdf(x, loc, scale, shape)

    /**
     * The GEV log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLnPdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevLnPdf(x, loc, scale, shape)

    /**
     * The GEV cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevCdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevCdf(x, loc, scale, shape)

    /**
     * The GEV cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevCdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevCdf(x, loc, scale, shape)

    /**
     * The GEV sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevSf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevSf(x, loc, scale, shape)

    /**
     * The GEV sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevSf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevSf(x, loc, scale, shape)

    /**
     * The GEV quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevQuantile(p: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevQuantile(p, loc, scale, shape)

    /**
     * The GEV quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevQuantile(p: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevQuantile(p, loc, scale, shape)

    /**
     * The GPD pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdPdf(x, loc, scale, shape)

    /**
     * The GPD pdf in inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdPdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdPdf(x, loc, scale, shape)

    /**
     * The GPD log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLnPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdLnPdf(x, loc, scale, shape)

    /**
     * The GPD log density in log inverse data units.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLnPdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdLnPdf(x, loc, scale, shape)

    /**
     * The GPD cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdCdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdCdf(x, loc, scale, shape)

    /**
     * The GPD cdf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdCdf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdCdf(x, loc, scale, shape)

    /**
     * The GPD sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdSf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdSf(x, loc, scale, shape)

    /**
     * The GPD sf in unitless probability.
     * @param x finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdSf(x: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdSf(x, loc, scale, shape)

    /**
     * The GPD quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdQuantile(p: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdQuantile(p, loc, scale, shape)

    /**
     * The GPD quantile in data units.
     * @param p finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdQuantile(p: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdQuantile(p, loc, scale, shape)

    /**
     * The GEV mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevMean(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevMean(loc, scale, shape)

    /**
     * The GEV mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevMean(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevMean(loc, scale, shape)

    /**
     * The GEV variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevVariance(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevVariance(loc, scale, shape)

    /**
     * The GEV variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevVariance(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevVariance(loc, scale, shape)

    /**
     * The GPD mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdMean(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdMean(loc, scale, shape)

    /**
     * The GPD mean in data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdMean(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdMean(loc, scale, shape)

    /**
     * The GPD variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdVariance(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdVariance(loc, scale, shape)

    /**
     * The GPD variance in squared data units.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdVariance(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdVariance(loc, scale, shape)

    /**
     * The GEV L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLMoments(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): LMoments =
        JavaExtreme.gevLMoments(loc, scale, shape)

    /**
     * The GEV L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLMoments(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): LMomentsF32 =
        JavaExtreme.gevLMoments(loc, scale, shape)

    /**
     * The GPD L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLMoments(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): LMoments =
        JavaExtreme.gpdLMoments(loc, scale, shape)

    /**
     * The GPD L-moments in data units and unitless L-skewness.
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLMoments(loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): LMomentsF32 =
        JavaExtreme.gpdLMoments(loc, scale, shape)

    /**
     * The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param r unitless count
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevRLargestLogLikelihood(data: DoubleArray, r: Long, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevRLargestLogLikelihood(data, r, loc, scale, shape)

    /**
     * The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param r unitless count
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevRLargestLogLikelihood(data: FloatArray, r: Long, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevRLargestLogLikelihood(data, r, loc, scale, shape)

    /**
     * The point process log-likelihood of exceedances in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param blocks finite exposure in blocks
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun pointProcessLogLikelihood(data: DoubleArray, threshold: Double, blocks: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.pointProcessLogLikelihood(data, threshold, blocks, loc, scale, shape)

    /**
     * The point process log-likelihood of exceedances in log inverse data units.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param blocks finite exposure in blocks
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun pointProcessLogLikelihood(data: FloatArray, threshold: Float, blocks: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.pointProcessLogLikelihood(data, threshold, blocks, loc, scale, shape)

    /**
     * The GEV score, 3 values in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevScore(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gevScore(data, loc, scale, shape)

    /**
     * The GEV score, 3 values in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevScore(data: FloatArray, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gevScore(data, loc, scale, shape)

    /**
     * The GEV observed information, 9 values row by row in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevObservedInformation(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gevObservedInformation(data, loc, scale, shape)

    /**
     * The GEV observed information, 9 values row by row in loc, scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevObservedInformation(data: FloatArray, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gevObservedInformation(data, loc, scale, shape)

    /**
     * The GPD score, 2 values in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdScore(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gpdScore(data, threshold, scale, shape)

    /**
     * The GPD score, 2 values in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdScore(data: FloatArray, threshold: Float, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gpdScore(data, threshold, scale, shape)

    /**
     * The GPD observed information, 4 values row by row in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdObservedInformation(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gpdObservedInformation(data, threshold, scale, shape)

    /**
     * The GPD observed information, 4 values row by row in scale, shape order.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdObservedInformation(data: FloatArray, threshold: Float, scale: Float = 1f, shape: Float = 0f): FloatArray =
        JavaExtreme.gpdObservedInformation(data, threshold, scale, shape)

    /**
     * The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdProfileLogLikelihood(data: DoubleArray, threshold: Double, shape: Double = 0.0): DoubleArray =
        JavaExtreme.gpdProfileLogLikelihood(data, threshold, shape)

    /**
     * The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param shape finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdProfileLogLikelihood(data: FloatArray, threshold: Float, shape: Float = 0f): FloatArray =
        JavaExtreme.gpdProfileLogLikelihood(data, threshold, shape)

    /**
     * The GPD shape profile interval, 2 values: lower and upper shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param critical finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdShapeProfileInterval(data: DoubleArray, threshold: Double, critical: Double): DoubleArray =
        JavaExtreme.gpdShapeProfileInterval(data, threshold, critical)

    /**
     * The GPD shape profile interval, 2 values: lower and upper shape.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param critical finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdShapeProfileInterval(data: FloatArray, threshold: Float, critical: Float): FloatArray =
        JavaExtreme.gpdShapeProfileInterval(data, threshold, critical)

    /**
     * The gev l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLKurtosis(shape: Double = 0.0): Double = JavaExtreme.gevLKurtosis(shape)

    /**
     * The gev l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevLKurtosis(shape: Float = 0f): Float = JavaExtreme.gevLKurtosis(shape)

    /**
     * The gpd l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLKurtosis(shape: Double = 0.0): Double = JavaExtreme.gpdLKurtosis(shape)

    /**
     * The gpd l kurtosis result.
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdLKurtosis(shape: Float = 0f): Float = JavaExtreme.gpdLKurtosis(shape)

    /**
     * The gev return period result.
     * @param level finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnPeriod(level: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gevReturnPeriod(level, loc, scale, shape)

    /**
     * The gev return period result.
     * @param level finite value in data units
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnPeriod(level: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gevReturnPeriod(level, loc, scale, shape)

    /**
     * The gpd return period result.
     * @param level finite value in data units
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnPeriod(level: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double =
        JavaExtreme.gpdReturnPeriod(level, rate, threshold, scale, shape)

    /**
     * The gpd return period result.
     * @param level finite value in data units
     * @param rate finite unitless value
     * @param threshold finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gpdReturnPeriod(level: Float, rate: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f): Float =
        JavaExtreme.gpdReturnPeriod(level, rate, threshold, scale, shape)

    /**
     * The gev return level interval result.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelInterval(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray, z: Double): DoubleArray =
        JavaExtreme.gevReturnLevelInterval(period, loc, scale, shape, cov, z)

    /**
     * The gev return level interval result.
     * @param period finite unitless value
     * @param loc finite value in data units
     * @param scale finite value in data units
     * @param shape finite unitless value
     * @param cov a row-major 3 by 3 covariance matrix
     * @param z finite unitless value
     * @return copied result components in C header order
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun gevReturnLevelInterval(period: Float, loc: Float = 0f, scale: Float = 1f, shape: Float = 0f, cov: FloatArray, z: Float): FloatArray =
        JavaExtreme.gevReturnLevelInterval(period, loc, scale, shape, cov, z)

    /**
     * The gpd return level interval result.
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
    @JvmStatic
    fun gpdReturnLevelInterval(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray, z: Double): DoubleArray =
        JavaExtreme.gpdReturnLevelInterval(period, rate, threshold, scale, shape, cov, z)

    /**
     * The gpd return level interval result.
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
    @JvmStatic
    fun gpdReturnLevelInterval(period: Float, rate: Float, threshold: Float, scale: Float = 1f, shape: Float = 0f, cov: FloatArray, z: Float): FloatArray =
        JavaExtreme.gpdReturnLevelInterval(period, rate, threshold, scale, shape, cov, z)

    /**
     * The runs cluster count result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun runsClusterCount(data: DoubleArray, threshold: Double, run: Long): Long =
        JavaExtreme.runsClusterCount(data, threshold, run)

    /**
     * The runs cluster count result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun runsClusterCount(data: FloatArray, threshold: Float, run: Long): Long =
        JavaExtreme.runsClusterCount(data, threshold, run)

    /**
     * The runs extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun runsExtremalIndex(data: DoubleArray, threshold: Double, run: Long): Double =
        JavaExtreme.runsExtremalIndex(data, threshold, run)

    /**
     * The runs extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @param run unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun runsExtremalIndex(data: FloatArray, threshold: Float, run: Long): Float =
        JavaExtreme.runsExtremalIndex(data, threshold, run)

    /**
     * The intervals extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun intervalsExtremalIndex(data: DoubleArray, threshold: Double): Double =
        JavaExtreme.intervalsExtremalIndex(data, threshold)

    /**
     * The intervals extremal index result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param threshold finite value in data units
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun intervalsExtremalIndex(data: FloatArray, threshold: Float): Float =
        JavaExtreme.intervalsExtremalIndex(data, threshold)

    /**
     * The hill estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun hillEstimator(data: DoubleArray, k: Long): Double = JavaExtreme.hillEstimator(data, k)

    /**
     * The hill estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun hillEstimator(data: FloatArray, k: Long): Float = JavaExtreme.hillEstimator(data, k)

    /**
     * The moment estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun momentEstimator(data: DoubleArray, k: Long): Double = JavaExtreme.momentEstimator(data, k)

    /**
     * The moment estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun momentEstimator(data: FloatArray, k: Long): Float = JavaExtreme.momentEstimator(data, k)

    /**
     * The pickands estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun pickandsEstimator(data: DoubleArray, k: Long): Double =
        JavaExtreme.pickandsEstimator(data, k)

    /**
     * The pickands estimator result.
     * @param data sample values in data units; ascending for PWM, L-moments and tail estimators
     * @param k unitless count
     * @return the computed value
     * @throws ExtremeException if the C library rejects the inputs or cannot produce a result
     */
    @JvmStatic
    fun pickandsEstimator(data: FloatArray, k: Long): Float = JavaExtreme.pickandsEstimator(data, k)

    /**
     * The measured overload of gevPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevPdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevPdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevPdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevLnPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLnPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLnPdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_ln_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLnPdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLnPdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevCdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevCdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevCdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_cdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevCdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevCdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevSf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevSf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevSf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_sf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevSfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevSfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevQuantile with a correlation matrix.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevQuantile(p: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevQuantile(p, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_quantile_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevQuantilePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevQuantilePropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevMean with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevMean(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevMean(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_mean_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevMeanPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevVariance with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevVariance(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevVariance(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_variance_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevVariancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevVariancePropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevLKurtosis with a correlation matrix.
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLKurtosis(shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLKurtosis(shape, correlation)

    /**
     * Lower-level call of the C gev_l_kurtosis_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLKurtosisPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLKurtosisPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevLMoments with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLMoments(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLMoments(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_l_moments_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevLMomentsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevLMomentsPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdPdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdPdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdPdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdLnPdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLnPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLnPdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_ln_pdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLnPdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLnPdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdCdf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdCdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdCdf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_cdf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdCdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdCdfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdSf with a correlation matrix.
     * @param x the measured input x, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdSf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdSf(x, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_sf_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the value of the function with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdSfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdSfPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdQuantile with a correlation matrix.
     * @param p the measured input p, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdQuantile(p: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdQuantile(p, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_quantile_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the quantile with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdQuantilePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdQuantilePropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdMean with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdMean(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdMean(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_mean_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdMeanPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdVariance with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdVariance(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdVariance(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_variance_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the variance with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdVariancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdVariancePropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdLKurtosis with a correlation matrix.
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLKurtosis(shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLKurtosis(shape, correlation)

    /**
     * Lower-level call of the C gpd_l_kurtosis_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the L-kurtosis with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLKurtosisPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLKurtosisPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdLMoments with a correlation matrix.
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLMoments(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLMoments(loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_l_moments_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs l1, l2 and l3 in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdLMomentsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdLMomentsPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevReturnLevel with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnLevel(period: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnLevel(period, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_return_level_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnLevelPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnLevelPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdReturnLevel with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnLevel(period: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnLevel(period, rate, threshold, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_return_level_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return level with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnLevelPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnLevelPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevReturnPeriod with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnPeriod(level: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnPeriod(level, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_return_period_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnPeriodPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnPeriodPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdReturnPeriod with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnPeriod(level: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnPeriod(level, rate, threshold, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_return_period_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the return period with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnPeriodPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnPeriodPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdMeanExcess with a correlation matrix.
     * @param level the measured input level, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean excess with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdMeanExcess(level: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdMeanExcess(level, threshold, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_mean_excess_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the mean excess with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdMeanExcessPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdMeanExcessPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gevReturnLevelGradient with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param loc the measured input loc, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/dloc, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnLevelGradient(period: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnLevelGradient(period, loc, scale, shape, correlation)

    /**
     * Lower-level call of the C gev_return_level_gradient_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/dloc, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gevReturnLevelGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gevReturnLevelGradientPropagate(values, stdDevs, correlation)

    /**
     * The measured overload of gpdReturnLevelGradient with a correlation matrix.
     * @param period the measured input period, in plain-function order
     * @param rate the measured input rate, in plain-function order
     * @param threshold the measured input threshold, in plain-function order
     * @param scale the measured input scale, in plain-function order
     * @param shape the measured input shape, in plain-function order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/drate, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnLevelGradient(period: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnLevelGradient(period, rate, threshold, scale, shape, correlation)

    /**
     * Lower-level call of the C gpd_return_level_gradient_propagate function.
     * @param values input values, in plain-function order
     * @param stdDevs input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @return the outputs d/drate, d/dscale and d/dshape in this order with standard deviation, gradients and warnings
     * @throws ExtremeException if the C library rejects an input or no output remains
     */
    @JvmStatic
    fun gpdReturnLevelGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagation =
        JavaExtreme.gpdReturnLevelGradientPropagate(values, stdDevs, correlation)
}
