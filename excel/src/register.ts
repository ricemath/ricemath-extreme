import { load } from "../../wasm/js/extreme.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as f from "./functions.ts";
// Ambient declarations for the few Office.js names used here (no typings package).
declare const CustomFunctions: {
  ErrorCode: Record<"invalidValue" | "notAvailable" | "invalidNumber", string>;
  Error: new (code: string, message?: string) => globalThis.Error;
  associate(id: string, fn: (...args: never[]) => unknown): void;
};
declare const Office: { onReady(): Promise<unknown> };
const WASM_NAME = "ricemath_extreme_wasm.wasm";
/** Every custom function id and its implementation. */
const FUNCTIONS: Readonly<Record<string, (...args: never[]) => unknown>> = {
  GEV_PDF: f.gev_pdf,
  GEV_LN_PDF: f.gev_ln_pdf,
  GEV_CDF: f.gev_cdf,
  GEV_SF: f.gev_sf,
  GEV_QUANTILE: f.gev_quantile,
  GPD_PDF: f.gpd_pdf,
  GPD_LN_PDF: f.gpd_ln_pdf,
  GPD_CDF: f.gpd_cdf,
  GPD_SF: f.gpd_sf,
  GPD_QUANTILE: f.gpd_quantile,
  GEV_LOG_LIKELIHOOD: f.gev_log_likelihood,
  GEV_SCORE: f.gev_score,
  GEV_OBSERVED_INFORMATION: f.gev_observed_information,
  GPD_LOG_LIKELIHOOD: f.gpd_log_likelihood,
  GPD_SCORE: f.gpd_score,
  GPD_OBSERVED_INFORMATION: f.gpd_observed_information,
  GEV_R_LARGEST_LOG_LIKELIHOOD: f.gev_r_largest_log_likelihood,
  POINT_PROCESS_LOG_LIKELIHOOD: f.point_process_log_likelihood,
  GPD_FIT_MLE: f.gpd_fit_mle,
  GPD_PROFILE_LOG_LIKELIHOOD: f.gpd_profile_log_likelihood,
  GPD_SHAPE_PROFILE_INTERVAL: f.gpd_shape_profile_interval,
  GEV_MEAN: f.gev_mean,
  GEV_VARIANCE: f.gev_variance,
  GEV_L_MOMENTS: f.gev_l_moments,
  GPD_MEAN: f.gpd_mean,
  GPD_VARIANCE: f.gpd_variance,
  GPD_L_MOMENTS: f.gpd_l_moments,
  GEV_L_KURTOSIS: f.gev_l_kurtosis,
  GPD_L_KURTOSIS: f.gpd_l_kurtosis,
  GEV_RETURN_LEVEL: f.gev_return_level,
  GEV_RETURN_LEVEL_GRADIENT: f.gev_return_level_gradient,
  GEV_RETURN_LEVEL_VARIANCE: f.gev_return_level_variance,
  GEV_RETURN_LEVEL_INTERVAL: f.gev_return_level_interval,
  GEV_RETURN_PERIOD: f.gev_return_period,
  GPD_RETURN_LEVEL: f.gpd_return_level,
  GPD_RETURN_LEVEL_GRADIENT: f.gpd_return_level_gradient,
  GPD_RETURN_LEVEL_VARIANCE: f.gpd_return_level_variance,
  GPD_RETURN_LEVEL_INTERVAL: f.gpd_return_level_interval,
  GPD_RETURN_PERIOD: f.gpd_return_period,
  SAMPLE_L_MOMENTS: f.sample_l_moments,
  GEV_FIT_PWM: f.gev_fit_pwm,
  GPD_FIT_PWM: f.gpd_fit_pwm,
  GEV_FIT_MLE: f.gev_fit_mle,
  RUNS_CLUSTER_COUNT: f.runs_cluster_count,
  RUNS_EXTREMAL_INDEX: f.runs_extremal_index,
  INTERVALS_EXTREMAL_INDEX: f.intervals_extremal_index,
  MEAN_EXCESS: f.mean_excess,
  HILL_ESTIMATOR: f.hill_estimator,
  MOMENT_ESTIMATOR: f.moment_estimator,
  PICKANDS_ESTIMATOR: f.pickands_estimator,
  GPD_MEAN_EXCESS: f.gpd_mean_excess,
  GEV_PDF_U: f.gev_pdf_u,
  GEV_LN_PDF_U: f.gev_ln_pdf_u,
  GEV_CDF_U: f.gev_cdf_u,
  GEV_SF_U: f.gev_sf_u,
  GEV_QUANTILE_U: f.gev_quantile_u,
  GPD_PDF_U: f.gpd_pdf_u,
  GPD_LN_PDF_U: f.gpd_ln_pdf_u,
  GPD_CDF_U: f.gpd_cdf_u,
  GPD_SF_U: f.gpd_sf_u,
  GPD_QUANTILE_U: f.gpd_quantile_u,
  GEV_MEAN_U: f.gev_mean_u,
  GEV_VARIANCE_U: f.gev_variance_u,
  GEV_L_MOMENTS_U: f.gev_l_moments_u,
  GPD_MEAN_U: f.gpd_mean_u,
  GPD_VARIANCE_U: f.gpd_variance_u,
  GPD_L_MOMENTS_U: f.gpd_l_moments_u,
  GEV_L_KURTOSIS_U: f.gev_l_kurtosis_u,
  GPD_L_KURTOSIS_U: f.gpd_l_kurtosis_u,
  GEV_RETURN_LEVEL_U: f.gev_return_level_u,
  GEV_RETURN_LEVEL_GRADIENT_U: f.gev_return_level_gradient_u,
  GEV_RETURN_PERIOD_U: f.gev_return_period_u,
  GPD_RETURN_LEVEL_U: f.gpd_return_level_u,
  GPD_RETURN_LEVEL_GRADIENT_U: f.gpd_return_level_gradient_u,
  GPD_RETURN_PERIOD_U: f.gpd_return_period_u,
  GPD_MEAN_EXCESS_U: f.gpd_mean_excess_u,
};

async function start(): Promise<void> {
  const response = await fetch(new URL(WASM_NAME, location.href));
  setEngine(await load(await response.arrayBuffer()));
  const codes: Record<ExcelErrorCode, string> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(FUNCTIONS)) CustomFunctions.associate(id, fn);
}

void Office.onReady().then(start);
