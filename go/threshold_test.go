// Threshold references and parity with the Rust public API.
package extreme

import (
	"math"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func replayExcess[T Float](t *testing.T) {
	t.Helper()
	a := replayData1[T, T](t, "mean_excess", MeanExcess[T])
	b := replay4[T, T](t, "gpd_mean_excess", GpdMeanExcess[T])
	t.Logf("mean_excess: %+v; gpd_mean_excess: %+v", a, b)
	require(t, a.rows == 39 && a.errorRows == 12 && b.rows == 82 && b.errorRows == 16, a, b)
}

// replayIndices adapts the compact references to the shared O/error checker.
func replayIndices[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func([]T, []string) (T, error){
		"hill_estimator":     func(d []T, b []string) (T, error) { return HillEstimator(d, int(num(b[0]))) },
		"moment_estimator":   func(d []T, b []string) (T, error) { return MomentEstimator(d, int(num(b[0]))) },
		"pickands_estimator": func(d []T, b []string) (T, error) { return PickandsEstimator(d, int(num(b[0]))) },
		"runs_cluster_count": func(d []T, b []string) (T, error) {
			n, e := RunsClusterCount(d, T(num(b[0])), int(num(b[1])))
			return T(n), e
		},
		"runs_extremal_index":      func(d []T, b []string) (T, error) { return RunsExtremalIndex(d, T(num(b[0])), int(num(b[1]))) },
		"intervals_extremal_index": func(d []T, b []string) (T, error) { return IntervalsExtremalIndex(d, T(num(b[0]))) },
	}
	for _, stem := range []string{"extremal_index", "tail_index"} {
		file := stem + choose(is32[T](), "_f32.tsv", ".tsv")
		text, e := repoFile(t, "tests/data/"+file), error(nil)
		require(t, e == nil, e)
		counts := map[string][2]int{}
		text = regexp.MustCompile(`(?m)^#.*$`).ReplaceAll(text, nil)
		for _, record := range strings.FieldsFunc(string(text), func(r rune) bool { return r == '\n' || r == ';' }) {
			f, tail := strings.Split(record, "\t"), stem == "tail_index"
			offset, width := choose(tail, 2, 3), choose(tail, 6, 7)
			data := profileData[T](f[1])
			if tail {
				slices.Sort(data)
			} else {
				data = nil
				for part := range strings.SplitSeq(f[2], ",") {
					if part != "" {
						data = append(data, T(num(part)))
					}
				}
			}
			require(t, len(f) > offset && (len(f)-offset)%width == 0, f)
			for i := offset; i < len(f); i += width {
				b := f[i : i+width]
				y, e := functions[f[0]](data, b)
				block := b[width-5:]
				c := counts[f[0]]
				c[0]++
				valid := errorOK(block[0], e)
				if block[0] != "-" {
					c[1]++
				} else {
					r := []string{"", "", "", "", "", "", "", "-", block[1], "", block[2], block[3], choose(tail, "-", block[4])}
					valid = checkValue[T](r, "", y, e, &report{})
					if tail {
						valid = valid && math.Abs(num(block[4])-num(block[1])) <= 1e-6*num(block[2])
					}
				}
				require(t, valid, f[0], b, y, e)
				counts[f[0]] = c
			}
		}
		want := choose(stem == "tail_index",
			map[string][2]int{"hill_estimator": {35, 6}, "moment_estimator": {35, 12}, "pickands_estimator": {34, 6}},
			map[string][2]int{"runs_cluster_count": {38, 6}, "runs_extremal_index": {38, 7}, "intervals_extremal_index": {38, 8}})
		require(t, reflect.DeepEqual(counts, want), counts)
		t.Logf("%s: %+v", file, counts)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"gev_pdf": GevPdf[float64], "gev_ln_pdf": GevLnPdf[float64], "gev_cdf": GevCdf[float64], "gev_sf": GevSf[float64], "gev_quantile": GevQuantile[float64],
		"gev_fit_mle": GevFitMle[float64], "gpd_pdf": GpdPdf[float64], "gpd_ln_pdf": GpdLnPdf[float64], "gpd_cdf": GpdCdf[float64], "gpd_sf": GpdSf[float64],
		"gpd_quantile": GpdQuantile[float64], "gpd_fit_mle": GpdFitMle[float64], "gpd_profile_log_likelihood": GpdProfileLogLikelihood[float64], "gpd_shape_profile_interval": GpdShapeProfileInterval[float64], "gev_log_likelihood": GevLogLikelihood[float64],
		"gpd_log_likelihood": GpdLogLikelihood[float64], "gev_r_largest_log_likelihood": GevRLargestLogLikelihood[float64], "point_process_log_likelihood": PointProcessLogLikelihood[float64], "gev_score": GevScore[float64], "gev_observed_information": GevObservedInformation[float64],
		"gpd_score": GpdScore[float64], "gpd_observed_information": GpdObservedInformation[float64], "gev_l_moments": GevLMoments[float64], "gpd_l_moments": GpdLMoments[float64], "gev_l_kurtosis": GevLKurtosis[float64],
		"gpd_l_kurtosis": GpdLKurtosis[float64], "gev_mean": GevMean[float64], "gev_variance": GevVariance[float64], "gpd_mean": GpdMean[float64], "gpd_variance": GpdVariance[float64],
		"gev_fit_pwm": GevFitPwm[float64], "gpd_fit_pwm": GpdFitPwm[float64], "gev_return_level": GevReturnLevel[float64], "gpd_return_level": GpdReturnLevel[float64], "gev_return_level_gradient": GevReturnLevelGradient[float64],
		"gev_return_level_variance": GevReturnLevelVariance[float64], "gpd_return_level_gradient": GpdReturnLevelGradient[float64], "gpd_return_level_variance": GpdReturnLevelVariance[float64], "gev_return_period": GevReturnPeriod[float64], "gpd_return_period": GpdReturnPeriod[float64],
		"gev_return_level_interval": GevReturnLevelInterval[float64], "gpd_return_level_interval": GpdReturnLevelInterval[float64], "sample_l_moments": SampleLMoments[float64], "runs_cluster_count": RunsClusterCount[float64], "runs_extremal_index": RunsExtremalIndex[float64],
		"intervals_extremal_index": IntervalsExtremalIndex[float64], "mean_excess": MeanExcess[float64], "gpd_mean_excess": GpdMeanExcess[float64], "hill_estimator": HillEstimator[float64], "moment_estimator": MomentEstimator[float64],
		"pickands_estimator": PickandsEstimator[float64],
	}
	names, pattern := map[string]bool{}, regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"gev", "gev_mle", "gpd", "gpd_mle", "likelihood", "lmoments", "moments", "pwm_fit", "return_level", "sample", "threshold"} {
		text, e := repoFile(t, "src/"+module+".rs"), error(nil)
		require(t, e == nil, e)
		for _, match := range pattern.FindAllStringSubmatch(strings.SplitN(string(text), "#[cfg(test)]", 2)[0], -1) {
			names[match[1]] = true
			require(t, ports[match[1]] != nil, "missing Go port", match[1])
		}
	}

	require(t, len(names) == 51 && len(ports) == 51, len(names), len(ports))
}

// pendingGo lists the `_u` and `_propagate` functions of Rust (the `pub use extreme_u` block of
// src/lib.rs) that Go does not have yet. The Go row for uncertain numbers empties it.
var pendingGo = []string{
	"gev_cdf_propagate", "gev_cdf_u", "gev_l_kurtosis_propagate", "gev_l_kurtosis_u",
	"gev_l_moments_propagate", "gev_l_moments_u", "gev_ln_pdf_propagate", "gev_ln_pdf_u",
	"gev_mean_propagate", "gev_mean_u", "gev_pdf_propagate", "gev_pdf_u",
	"gev_quantile_propagate", "gev_quantile_u", "gev_return_level_propagate", "gev_return_level_u",
	"gev_return_period_propagate", "gev_return_period_u", "gev_sf_propagate", "gev_sf_u",
	"gev_variance_propagate", "gev_variance_u", "gpd_cdf_propagate", "gpd_cdf_u",
	"gpd_l_kurtosis_propagate", "gpd_l_kurtosis_u", "gpd_l_moments_propagate", "gpd_l_moments_u",
	"gpd_ln_pdf_propagate", "gpd_ln_pdf_u", "gpd_mean_excess_propagate", "gpd_mean_excess_u",
	"gpd_mean_propagate", "gpd_mean_u", "gpd_pdf_propagate", "gpd_pdf_u",
	"gpd_quantile_propagate", "gpd_quantile_u", "gpd_return_level_propagate", "gpd_return_level_u",
	"gpd_return_period_propagate", "gpd_return_period_u", "gpd_sf_propagate", "gpd_sf_u",
	"gpd_variance_propagate", "gpd_variance_u",
	"gev_return_level_gradient_propagate", "gev_return_level_gradient_u",
	"gpd_return_level_gradient_propagate", "gpd_return_level_gradient_u",
}

func TestEveryRustUncertainFunctionHasAGoFunctionOrIsPending(t *testing.T) {
	text := string(repoFile(t, "src/lib.rs"))
	block := regexp.MustCompile(`(?s)pub use extreme_u::\{(.*?)\};`).FindStringSubmatch(text)
	require(t, block != nil, "no extreme_u re-export block")
	rust := map[string]bool{}
	for _, name := range regexp.MustCompile(`[a-z0-9_]+`).FindAllString(block[1], -1) {
		if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
			rust[name] = true
		}
	}
	pending := map[string]bool{}
	for _, name := range pendingGo {
		pending[name] = true
		require(t, rust[name], "pendingGo name is no longer in Rust", name)
	}
	require(t, len(pending) == len(pendingGo), "pendingGo has a duplicate")
	for name := range rust {
		require(t, pending[name], "Rust function has no Go function and is not in pendingGo", name)
	}
}
