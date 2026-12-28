<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Extreme;

/** Static methods for every function of the C library. */
final class Extreme
{
    private function __construct()
    {
    }

    /** The version of the C library. */
    public static function version(): string
    {
        return Support::ffi()->rm_extreme_version();
    }

    /** The kind of a status code that a C call returned. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::fromCode(Support::ffi()->rm_extreme_error_kind($code));
    }

    /** The static name of the kind of a status code. */
    public static function errorKindName(int $code): string
    {
        return Support::ffi()->rm_extreme_error_kind_name($code);
    }

    /** The static text of a note code of a measured result. */
    public static function noteText(int $note): string
    {
        return Support::ffi()->rm_extreme_note_text($note);
    }

    /** The sample L-moments in data units and unitless L-skewness. */
    public static function sampleLMoments(array $data): LMoments
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('rm_extreme_l_moments[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_sample_l_moments($dataC, $dataLen, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The sample L-moments in data units and unitless L-skewness. Float form. */
    public static function sampleLMomentsF32(array $data): LMoments
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('rm_extreme_l_moments_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_sample_l_moments_f32($dataC, $dataLen, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The PWM GEV fit with location and scale in data units and unitless shape. */
    public static function gevFitPwm(array $data): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_fit_pwm($dataC, $dataLen, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The PWM GEV fit with location and scale in data units and unitless shape. Float form. */
    public static function gevFitPwmF32(array $data): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_fit_pwm_f32($dataC, $dataLen, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The PWM GPD fit with threshold and scale in data units and unitless shape. */
    public static function gpdFitPwm(array $data, float $threshold): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_fit_pwm($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The PWM GPD fit with threshold and scale in data units and unitless shape. Float form. */
    public static function gpdFitPwmF32(array $data, float $threshold): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_fit_pwm_f32($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The maximum likelihood GEV fit with location and scale in data units and unitless shape. */
    public static function gevFitMle(array $data): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_fit_mle($dataC, $dataLen, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The maximum likelihood GEV fit with location and scale in data units and unitless shape. Float form. */
    public static function gevFitMleF32(array $data): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_fit_mle_f32($dataC, $dataLen, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The maximum likelihood GPD fit with threshold and scale in data units and unitless shape. */
    public static function gpdFitMle(array $data, float $threshold): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_fit_mle($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The maximum likelihood GPD fit with threshold and scale in data units and unitless shape. Float form. */
    public static function gpdFitMleF32(array $data, float $threshold): Params
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('rm_extreme_params_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_fit_mle_f32($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return Support::params($out[0]);
    }

    /** The GEV sample log-likelihood in log inverse data units. */
    public static function gevLogLikelihood(array $data, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_log_likelihood($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV sample log-likelihood in log inverse data units. Float form. */
    public static function gevLogLikelihoodF32(array $data, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_log_likelihood_f32($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD sample log-likelihood in log inverse data units. */
    public static function gpdLogLikelihood(array $data, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_log_likelihood($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD sample log-likelihood in log inverse data units. Float form. */
    public static function gpdLogLikelihoodF32(array $data, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_log_likelihood_f32($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The sample mean excess in data units. */
    public static function meanExcess(array $data, float $threshold): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_mean_excess($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return $out[0];
    }

    /** The sample mean excess in data units. Float form. */
    public static function meanExcessF32(array $data, float $threshold): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_mean_excess_f32($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV return level in data units. */
    public static function gevReturnLevel(float $period, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level($period, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV return level in data units. Float form. */
    public static function gevReturnLevelF32(float $period, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_f32($period, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD return level in data units. */
    public static function gpdReturnLevel(float $period, float $rate, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level($period, $rate, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD return level in data units. Float form. */
    public static function gpdReturnLevelF32(float $period, float $rate, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_f32($period, $rate, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD mean excess in data units. */
    public static function gpdMeanExcess(float $level, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess($level, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD mean excess in data units. Float form. */
    public static function gpdMeanExcessF32(float $level, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess_f32($level, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV return level gradient in unitless, unitless and data units, respectively. */
    public static function gevReturnLevelGradient(float $period, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $outLoc = $ffi->new('double[1]');
        $outScale = $ffi->new('double[1]');
        $outShape = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient($period, $loc, $scale, $shape, $outLoc, $outScale, $outShape, $detail), $detail);
        return ['loc' => $outLoc[0], 'scale' => $outScale[0], 'shape' => $outShape[0]];
    }

    /** The GEV return level gradient in unitless, unitless and data units, respectively. Float form. */
    public static function gevReturnLevelGradientF32(float $period, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $outLoc = $ffi->new('float[1]');
        $outScale = $ffi->new('float[1]');
        $outShape = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient_f32($period, $loc, $scale, $shape, $outLoc, $outScale, $outShape, $detail), $detail);
        return ['loc' => $outLoc[0], 'scale' => $outScale[0], 'shape' => $outShape[0]];
    }

    /** The GEV return level variance in squared data units. */
    public static function gevReturnLevelVariance(float $period, float $loc, float $scale, float $shape, array $cov): float
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'double', $cov, 'cov', 9);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_variance($period, $loc, $scale, $shape, $covC, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV return level variance in squared data units. Float form. */
    public static function gevReturnLevelVarianceF32(float $period, float $loc, float $scale, float $shape, array $cov): float
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'float', $cov, 'cov', 9);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_variance_f32($period, $loc, $scale, $shape, $covC, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD return level gradient in data units, unitless and data units, respectively. */
    public static function gpdReturnLevelGradient(float $period, float $rate, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $outRate = $ffi->new('double[1]');
        $outScale = $ffi->new('double[1]');
        $outShape = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient($period, $rate, $threshold, $scale, $shape, $outRate, $outScale, $outShape, $detail), $detail);
        return ['rate' => $outRate[0], 'scale' => $outScale[0], 'shape' => $outShape[0]];
    }

    /** The GPD return level gradient in data units, unitless and data units, respectively. Float form. */
    public static function gpdReturnLevelGradientF32(float $period, float $rate, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $outRate = $ffi->new('float[1]');
        $outScale = $ffi->new('float[1]');
        $outShape = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient_f32($period, $rate, $threshold, $scale, $shape, $outRate, $outScale, $outShape, $detail), $detail);
        return ['rate' => $outRate[0], 'scale' => $outScale[0], 'shape' => $outShape[0]];
    }

    /** The GPD return level variance in squared data units. */
    public static function gpdReturnLevelVariance(float $period, float $rate, float $threshold, float $scale, float $shape, array $cov): float
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'double', $cov, 'cov', 9);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_variance($period, $rate, $threshold, $scale, $shape, $covC, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD return level variance in squared data units. Float form. */
    public static function gpdReturnLevelVarianceF32(float $period, float $rate, float $threshold, float $scale, float $shape, array $cov): float
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'float', $cov, 'cov', 9);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_variance_f32($period, $rate, $threshold, $scale, $shape, $covC, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV pdf in inverse data units. */
    public static function gevPdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV pdf in inverse data units. Float form. */
    public static function gevPdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV log density in log inverse data units. */
    public static function gevLnPdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV log density in log inverse data units. Float form. */
    public static function gevLnPdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV cdf in unitless probability. */
    public static function gevCdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV cdf in unitless probability. Float form. */
    public static function gevCdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV sf in unitless probability. */
    public static function gevSf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV sf in unitless probability. Float form. */
    public static function gevSfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV quantile in data units. */
    public static function gevQuantile(float $p, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile($p, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV quantile in data units. Float form. */
    public static function gevQuantileF32(float $p, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile_f32($p, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD pdf in inverse data units. */
    public static function gpdPdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD pdf in inverse data units. Float form. */
    public static function gpdPdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD log density in log inverse data units. */
    public static function gpdLnPdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD log density in log inverse data units. Float form. */
    public static function gpdLnPdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD cdf in unitless probability. */
    public static function gpdCdf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD cdf in unitless probability. Float form. */
    public static function gpdCdfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD sf in unitless probability. */
    public static function gpdSf(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD sf in unitless probability. Float form. */
    public static function gpdSfF32(float $x, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf_f32($x, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD quantile in data units. */
    public static function gpdQuantile(float $p, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile($p, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD quantile in data units. Float form. */
    public static function gpdQuantileF32(float $p, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile_f32($p, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV mean in data units. */
    public static function gevMean(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV mean in data units. Float form. */
    public static function gevMeanF32(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean_f32($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV variance in squared data units. */
    public static function gevVariance(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV variance in squared data units. Float form. */
    public static function gevVarianceF32(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance_f32($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD mean in data units. */
    public static function gpdMean(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD mean in data units. Float form. */
    public static function gpdMeanF32(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_f32($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD variance in squared data units. */
    public static function gpdVariance(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GPD variance in squared data units. Float form. */
    public static function gpdVarianceF32(float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance_f32($loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV L-moments in data units and unitless L-skewness. */
    public static function gevLMoments(float $loc, float $scale, float $shape): LMoments
    {
        $ffi = Support::ffi();
        $out = $ffi->new('rm_extreme_l_moments[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments($loc, $scale, $shape, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The GEV L-moments in data units and unitless L-skewness. Float form. */
    public static function gevLMomentsF32(float $loc, float $scale, float $shape): LMoments
    {
        $ffi = Support::ffi();
        $out = $ffi->new('rm_extreme_l_moments_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments_f32($loc, $scale, $shape, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The GPD L-moments in data units and unitless L-skewness. */
    public static function gpdLMoments(float $loc, float $scale, float $shape): LMoments
    {
        $ffi = Support::ffi();
        $out = $ffi->new('rm_extreme_l_moments[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments($loc, $scale, $shape, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The GPD L-moments in data units and unitless L-skewness. Float form. */
    public static function gpdLMomentsF32(float $loc, float $scale, float $shape): LMoments
    {
        $ffi = Support::ffi();
        $out = $ffi->new('rm_extreme_l_moments_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments_f32($loc, $scale, $shape, $out, $detail), $detail);
        return Support::lMoments($out[0]);
    }

    /** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values. */
    public static function gevRLargestLogLikelihood(array $data, int $r, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($r, 'r');
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_r_largest_log_likelihood($dataC, $dataLen, $r, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values. Float form. */
    public static function gevRLargestLogLikelihoodF32(array $data, int $r, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($r, 'r');
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_r_largest_log_likelihood_f32($dataC, $dataLen, $r, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The point process log-likelihood of exceedances in log inverse data units. */
    public static function pointProcessLogLikelihood(array $data, float $threshold, float $blocks, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_point_process_log_likelihood($dataC, $dataLen, $threshold, $blocks, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The point process log-likelihood of exceedances in log inverse data units. Float form. */
    public static function pointProcessLogLikelihoodF32(array $data, float $threshold, float $blocks, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_point_process_log_likelihood_f32($dataC, $dataLen, $threshold, $blocks, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The GEV score, 3 values in loc, scale, shape order. */
    public static function gevScore(array $data, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_score($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 3);
    }

    /** The GEV score, 3 values in loc, scale, shape order. Float form. */
    public static function gevScoreF32(array $data, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_score_f32($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 3);
    }

    /** The GEV observed information, 9 values row by row in loc, scale, shape order. */
    public static function gevObservedInformation(array $data, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_observed_information($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 9);
    }

    /** The GEV observed information, 9 values row by row in loc, scale, shape order. Float form. */
    public static function gevObservedInformationF32(array $data, float $loc, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_observed_information_f32($dataC, $dataLen, $loc, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 9);
    }

    /** The GPD score, 2 values in scale, shape order. */
    public static function gpdScore(array $data, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_score($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The GPD score, 2 values in scale, shape order. Float form. */
    public static function gpdScoreF32(array $data, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_score_f32($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The GPD observed information, 4 values row by row in scale, shape order. */
    public static function gpdObservedInformation(array $data, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_observed_information($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 4);
    }

    /** The GPD observed information, 4 values row by row in scale, shape order. Float form. */
    public static function gpdObservedInformationF32(array $data, float $threshold, float $scale, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_observed_information_f32($dataC, $dataLen, $threshold, $scale, $shape, $out, $detail), $detail);
        return Support::list($out, 4);
    }

    /** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood. */
    public static function gpdProfileLogLikelihood(array $data, float $threshold, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_profile_log_likelihood($dataC, $dataLen, $threshold, $shape, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood. Float form. */
    public static function gpdProfileLogLikelihoodF32(array $data, float $threshold, float $shape): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_profile_log_likelihood_f32($dataC, $dataLen, $threshold, $shape, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The GPD shape profile interval, 2 values: lower and upper shape. */
    public static function gpdShapeProfileInterval(array $data, float $threshold, float $critical): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_shape_profile_interval($dataC, $dataLen, $threshold, $critical, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The GPD shape profile interval, 2 values: lower and upper shape. Float form. */
    public static function gpdShapeProfileIntervalF32(array $data, float $threshold, float $critical): array
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_shape_profile_interval_f32($dataC, $dataLen, $threshold, $critical, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The gev l kurtosis result. */
    public static function gevLKurtosis(float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis($shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gev l kurtosis result. Float form. */
    public static function gevLKurtosisF32(float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis_f32($shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gpd l kurtosis result. */
    public static function gpdLKurtosis(float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis($shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gpd l kurtosis result. Float form. */
    public static function gpdLKurtosisF32(float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis_f32($shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gev return period result. */
    public static function gevReturnPeriod(float $level, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period($level, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gev return period result. Float form. */
    public static function gevReturnPeriodF32(float $level, float $loc, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period_f32($level, $loc, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gpd return period result. */
    public static function gpdReturnPeriod(float $level, float $rate, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period($level, $rate, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gpd return period result. Float form. */
    public static function gpdReturnPeriodF32(float $level, float $rate, float $threshold, float $scale, float $shape): float
    {
        $ffi = Support::ffi();
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period_f32($level, $rate, $threshold, $scale, $shape, $out, $detail), $detail);
        return $out[0];
    }

    /** The gev return level interval result. */
    public static function gevReturnLevelInterval(float $period, float $loc, float $scale, float $shape, array $cov, float $z): array
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'double', $cov, 'cov', 9);
        $out = $ffi->new('double[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_interval($period, $loc, $scale, $shape, $covC, $z, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The gev return level interval result. Float form. */
    public static function gevReturnLevelIntervalF32(float $period, float $loc, float $scale, float $shape, array $cov, float $z): array
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'float', $cov, 'cov', 9);
        $out = $ffi->new('float[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_interval_f32($period, $loc, $scale, $shape, $covC, $z, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The gpd return level interval result. */
    public static function gpdReturnLevelInterval(float $period, float $rate, float $threshold, float $scale, float $shape, array $cov, float $z): array
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'double', $cov, 'cov', 9);
        $out = $ffi->new('double[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_interval($period, $rate, $threshold, $scale, $shape, $covC, $z, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The gpd return level interval result. Float form. */
    public static function gpdReturnLevelIntervalF32(float $period, float $rate, float $threshold, float $scale, float $shape, array $cov, float $z): array
    {
        $ffi = Support::ffi();
        $covC = Support::array($ffi, 'float', $cov, 'cov', 9);
        $out = $ffi->new('float[2]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_interval_f32($period, $rate, $threshold, $scale, $shape, $covC, $z, $out, $detail), $detail);
        return Support::list($out, 2);
    }

    /** The runs cluster count result. */
    public static function runsClusterCount(array $data, float $threshold, int $run): int
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($run, 'run');
        $out = $ffi->new('size_t[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_runs_cluster_count($dataC, $dataLen, $threshold, $run, $out, $detail), $detail);
        return $out[0];
    }

    /** The runs cluster count result. Float form. */
    public static function runsClusterCountF32(array $data, float $threshold, int $run): int
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($run, 'run');
        $out = $ffi->new('size_t[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_runs_cluster_count_f32($dataC, $dataLen, $threshold, $run, $out, $detail), $detail);
        return $out[0];
    }

    /** The runs extremal index result. */
    public static function runsExtremalIndex(array $data, float $threshold, int $run): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($run, 'run');
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_runs_extremal_index($dataC, $dataLen, $threshold, $run, $out, $detail), $detail);
        return $out[0];
    }

    /** The runs extremal index result. Float form. */
    public static function runsExtremalIndexF32(array $data, float $threshold, int $run): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($run, 'run');
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_runs_extremal_index_f32($dataC, $dataLen, $threshold, $run, $out, $detail), $detail);
        return $out[0];
    }

    /** The intervals extremal index result. */
    public static function intervalsExtremalIndex(array $data, float $threshold): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_intervals_extremal_index($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return $out[0];
    }

    /** The intervals extremal index result. Float form. */
    public static function intervalsExtremalIndexF32(array $data, float $threshold): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_intervals_extremal_index_f32($dataC, $dataLen, $threshold, $out, $detail), $detail);
        return $out[0];
    }

    /** The hill estimator result. */
    public static function hillEstimator(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_hill_estimator($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** The hill estimator result. Float form. */
    public static function hillEstimatorF32(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_hill_estimator_f32($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** The moment estimator result. */
    public static function momentEstimator(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_moment_estimator($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** The moment estimator result. Float form. */
    public static function momentEstimatorF32(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_moment_estimator_f32($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** The pickands estimator result. */
    public static function pickandsEstimator(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'double', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_pickands_estimator($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** The pickands estimator result. Float form. */
    public static function pickandsEstimatorF32(array $data, int $k): float
    {
        $ffi = Support::ffi();
        $dataLen = count($data);
        $dataC = Support::array($ffi, 'float', $data, 'data', null);
        Support::count($k, 'k');
        $out = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_pickands_estimator_f32($dataC, $dataLen, $k, $out, $detail), $detail);
        return $out[0];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevPdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevPdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevPdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevPdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_pdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevLnPdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevLnPdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevLnPdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevLnPdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_ln_pdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevCdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevCdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevCdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevCdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_cdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevSfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevSfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevSfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevSfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_sf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevQuantileU(Measured $p, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $pC = Support::measured($ffi, 'rm_measured', $p);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile_u($pC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevQuantilePropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevQuantileF32U(Measured $p, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $pC = Support::measured($ffi, 'rm_measured_f32', $p);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile_f32_u($pC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevQuantileF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_quantile_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdPdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdPdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdPdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdPdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_pdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdLnPdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdLnPdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdLnPdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdLnPdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_ln_pdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdCdfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdCdfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdCdfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdCdfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_cdf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdSfU(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured', $x);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdSfPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdSfF32U(Measured $x, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $xC = Support::measured($ffi, 'rm_measured_f32', $x);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf_f32_u($xC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdSfF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_sf_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdQuantileU(Measured $p, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $pC = Support::measured($ffi, 'rm_measured', $p);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile_u($pC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdQuantilePropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdQuantileF32U(Measured $p, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $pC = Support::measured($ffi, 'rm_measured_f32', $p);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile_f32_u($pC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdQuantileF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_quantile_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevMeanU(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevMeanPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevMeanF32U(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean_f32_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevMeanF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_mean_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevVarianceU(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevVariancePropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevVarianceF32U(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance_f32_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevVarianceF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_variance_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdMeanU(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdMeanPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdMeanF32U(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_f32_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdMeanF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdVarianceU(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdVariancePropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdVarianceF32U(Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance_f32_u($locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdVarianceF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[3]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_variance_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevLKurtosisU(Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis_u($shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevLKurtosisPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 1);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 1);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 1));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevLKurtosisF32U(Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis_f32_u($shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevLKurtosisF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 1);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 1);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_kurtosis_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 1));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdLKurtosisU(Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis_u($shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdLKurtosisPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 1);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 1);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 1));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdLKurtosisF32U(Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis_f32_u($shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdLKurtosisF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 1);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 1);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_kurtosis_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 1));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevReturnLevelU(Measured $period, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured', $period);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_u($periodC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevReturnLevelPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevReturnLevelF32U(Measured $period, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured_f32', $period);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_f32_u($periodC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevReturnLevelF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdReturnLevelU(Measured $period, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured', $period);
        $rateC = Support::measured($ffi, 'rm_measured', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_u($periodC, $rateC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdReturnLevelPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[5]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 5));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdReturnLevelF32U(Measured $period, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured_f32', $period);
        $rateC = Support::measured($ffi, 'rm_measured_f32', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured_f32', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_f32_u($periodC, $rateC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdReturnLevelF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[5]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 5));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevReturnPeriodU(Measured $level, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured', $level);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period_u($levelC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevReturnPeriodPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevReturnPeriodF32U(Measured $level, Measured $loc, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured_f32', $level);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period_f32_u($levelC, $locC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevReturnPeriodF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_period_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdReturnPeriodU(Measured $level, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured', $level);
        $rateC = Support::measured($ffi, 'rm_measured', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period_u($levelC, $rateC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdReturnPeriodPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[5]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 5));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdReturnPeriodF32U(Measured $level, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured_f32', $level);
        $rateC = Support::measured($ffi, 'rm_measured_f32', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured_f32', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period_f32_u($levelC, $rateC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdReturnPeriodF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[5]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_period_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 5));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdMeanExcessU(Measured $level, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured', $level);
        $thresholdC = Support::measured($ffi, 'rm_measured', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess_u($levelC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdMeanExcessPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdMeanExcessF32U(Measured $level, Measured $threshold, Measured $scale, Measured $shape): MeasuredOut
    {
        $ffi = Support::ffi();
        $levelC = Support::measured($ffi, 'rm_measured_f32', $level);
        $thresholdC = Support::measured($ffi, 'rm_measured_f32', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess_f32_u($levelC, $thresholdC, $scaleC, $shapeC, $out, $detail), $detail);
        return Support::measuredOut($out[0]);
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdMeanExcessF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[4]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_mean_excess_f32_propagate($valueC, $stdDevC, $correlationC, $out, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($out[0])], Support::list($outGrad, 1 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevLMomentsU(Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $outL1 = $ffi->new('rm_measured_out[1]');
        $outL2 = $ffi->new('rm_measured_out[1]');
        $outL3 = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments_u($locC, $scaleC, $shapeC, $outL1, $outL2, $outL3, $detail), $detail);
        return ['l1' => Support::measuredOut($outL1[0]), 'l2' => Support::measuredOut($outL2[0]), 'l3' => Support::measuredOut($outL3[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevLMomentsPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $outL1 = $ffi->new('rm_measured_out[1]');
        $outL2 = $ffi->new('rm_measured_out[1]');
        $outL3 = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments_propagate($valueC, $stdDevC, $correlationC, $outL1, $outL2, $outL3, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outL1[0]), Support::measuredOut($outL2[0]), Support::measuredOut($outL3[0])], Support::list($outGrad, 3 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevLMomentsF32U(Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $outL1 = $ffi->new('rm_measured_out_f32[1]');
        $outL2 = $ffi->new('rm_measured_out_f32[1]');
        $outL3 = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments_f32_u($locC, $scaleC, $shapeC, $outL1, $outL2, $outL3, $detail), $detail);
        return ['l1' => Support::measuredOut($outL1[0]), 'l2' => Support::measuredOut($outL2[0]), 'l3' => Support::measuredOut($outL3[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevLMomentsF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $outL1 = $ffi->new('rm_measured_out_f32[1]');
        $outL2 = $ffi->new('rm_measured_out_f32[1]');
        $outL3 = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_l_moments_f32_propagate($valueC, $stdDevC, $correlationC, $outL1, $outL2, $outL3, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outL1[0]), Support::measuredOut($outL2[0]), Support::measuredOut($outL3[0])], Support::list($outGrad, 3 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdLMomentsU(Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $outL1 = $ffi->new('rm_measured_out[1]');
        $outL2 = $ffi->new('rm_measured_out[1]');
        $outL3 = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments_u($locC, $scaleC, $shapeC, $outL1, $outL2, $outL3, $detail), $detail);
        return ['l1' => Support::measuredOut($outL1[0]), 'l2' => Support::measuredOut($outL2[0]), 'l3' => Support::measuredOut($outL3[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdLMomentsPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $outL1 = $ffi->new('rm_measured_out[1]');
        $outL2 = $ffi->new('rm_measured_out[1]');
        $outL3 = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments_propagate($valueC, $stdDevC, $correlationC, $outL1, $outL2, $outL3, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outL1[0]), Support::measuredOut($outL2[0]), Support::measuredOut($outL3[0])], Support::list($outGrad, 3 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdLMomentsF32U(Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $outL1 = $ffi->new('rm_measured_out_f32[1]');
        $outL2 = $ffi->new('rm_measured_out_f32[1]');
        $outL3 = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments_f32_u($locC, $scaleC, $shapeC, $outL1, $outL2, $outL3, $detail), $detail);
        return ['l1' => Support::measuredOut($outL1[0]), 'l2' => Support::measuredOut($outL2[0]), 'l3' => Support::measuredOut($outL3[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdLMomentsF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 3);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 3);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 3);
        $outL1 = $ffi->new('rm_measured_out_f32[1]');
        $outL2 = $ffi->new('rm_measured_out_f32[1]');
        $outL3 = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[9]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_l_moments_f32_propagate($valueC, $stdDevC, $correlationC, $outL1, $outL2, $outL3, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outL1[0]), Support::measuredOut($outL2[0]), Support::measuredOut($outL3[0])], Support::list($outGrad, 3 * 3));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gevReturnLevelGradientU(Measured $period, Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured', $period);
        $locC = Support::measured($ffi, 'rm_measured', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $outLoc = $ffi->new('rm_measured_out[1]');
        $outScale = $ffi->new('rm_measured_out[1]');
        $outShape = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient_u($periodC, $locC, $scaleC, $shapeC, $outLoc, $outScale, $outShape, $detail), $detail);
        return ['loc' => Support::measuredOut($outLoc[0]), 'scale' => Support::measuredOut($outScale[0]), 'shape' => Support::measuredOut($outShape[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gevReturnLevelGradientPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $outLoc = $ffi->new('rm_measured_out[1]');
        $outScale = $ffi->new('rm_measured_out[1]');
        $outShape = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[12]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient_propagate($valueC, $stdDevC, $correlationC, $outLoc, $outScale, $outShape, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outLoc[0]), Support::measuredOut($outScale[0]), Support::measuredOut($outShape[0])], Support::list($outGrad, 3 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gevReturnLevelGradientF32U(Measured $period, Measured $loc, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured_f32', $period);
        $locC = Support::measured($ffi, 'rm_measured_f32', $loc);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $outLoc = $ffi->new('rm_measured_out_f32[1]');
        $outScale = $ffi->new('rm_measured_out_f32[1]');
        $outShape = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient_f32_u($periodC, $locC, $scaleC, $shapeC, $outLoc, $outScale, $outShape, $detail), $detail);
        return ['loc' => Support::measuredOut($outLoc[0]), 'scale' => Support::measuredOut($outScale[0]), 'shape' => Support::measuredOut($outShape[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gevReturnLevelGradientF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 4);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 4);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 4);
        $outLoc = $ffi->new('rm_measured_out_f32[1]');
        $outScale = $ffi->new('rm_measured_out_f32[1]');
        $outShape = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[12]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gev_return_level_gradient_f32_propagate($valueC, $stdDevC, $correlationC, $outLoc, $outScale, $outShape, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outLoc[0]), Support::measuredOut($outScale[0]), Support::measuredOut($outShape[0])], Support::list($outGrad, 3 * 4));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. */
    public static function gpdReturnLevelGradientU(Measured $period, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured', $period);
        $rateC = Support::measured($ffi, 'rm_measured', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured', $shape);
        $outRate = $ffi->new('rm_measured_out[1]');
        $outScale = $ffi->new('rm_measured_out[1]');
        $outShape = $ffi->new('rm_measured_out[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient_u($periodC, $rateC, $thresholdC, $scaleC, $shapeC, $outRate, $outScale, $outShape, $detail), $detail);
        return ['rate' => Support::measuredOut($outRate[0]), 'scale' => Support::measuredOut($outScale[0]), 'shape' => Support::measuredOut($outShape[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. */
    public static function gpdReturnLevelGradientPropagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'double', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'double', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $outRate = $ffi->new('rm_measured_out[1]');
        $outScale = $ffi->new('rm_measured_out[1]');
        $outShape = $ffi->new('rm_measured_out[1]');
        $outGrad = $ffi->new('double[15]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient_propagate($valueC, $stdDevC, $correlationC, $outRate, $outScale, $outShape, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outRate[0]), Support::measuredOut($outScale[0]), Support::measuredOut($outShape[0])], Support::list($outGrad, 3 * 5));
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Measured inputs: value and std_dev for each input. Float form. */
    public static function gpdReturnLevelGradientF32U(Measured $period, Measured $rate, Measured $threshold, Measured $scale, Measured $shape): array
    {
        $ffi = Support::ffi();
        $periodC = Support::measured($ffi, 'rm_measured_f32', $period);
        $rateC = Support::measured($ffi, 'rm_measured_f32', $rate);
        $thresholdC = Support::measured($ffi, 'rm_measured_f32', $threshold);
        $scaleC = Support::measured($ffi, 'rm_measured_f32', $scale);
        $shapeC = Support::measured($ffi, 'rm_measured_f32', $shape);
        $outRate = $ffi->new('rm_measured_out_f32[1]');
        $outScale = $ffi->new('rm_measured_out_f32[1]');
        $outShape = $ffi->new('rm_measured_out_f32[1]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient_f32_u($periodC, $rateC, $thresholdC, $scaleC, $shapeC, $outRate, $outScale, $outShape, $detail), $detail);
        return ['rate' => Support::measuredOut($outRate[0]), 'scale' => Support::measuredOut($outScale[0]), 'shape' => Support::measuredOut($outShape[0])];
    }

    /** Optional measured types and shared support for the uncertain calls. Hand written. Arrays of values and std_dev; the gradient is a flat list. Float form. */
    public static function gpdReturnLevelGradientF32Propagate(array $value, array $stdDev, ?array $correlation = null): Propagation
    {
        $ffi = Support::ffi();
        $valueC = Support::array($ffi, 'float', $value, 'value', 5);
        $stdDevC = Support::array($ffi, 'float', $stdDev, 'stdDev', 5);
        $correlationC = Support::matrix($ffi, 'double', $correlation, 5);
        $outRate = $ffi->new('rm_measured_out_f32[1]');
        $outScale = $ffi->new('rm_measured_out_f32[1]');
        $outShape = $ffi->new('rm_measured_out_f32[1]');
        $outGrad = $ffi->new('float[15]');
        $detail = Support::detail($ffi);
        Support::check($ffi->rm_extreme_gpd_return_level_gradient_f32_propagate($valueC, $stdDevC, $correlationC, $outRate, $outScale, $outShape, $outGrad, $detail), $detail);
        return new Propagation([Support::measuredOut($outRate[0]), Support::measuredOut($outScale[0]), Support::measuredOut($outShape[0])], Support::list($outGrad, 3 * 5));
    }
}
