// Threshold references and parity with the Rust public API.
package extreme

import (
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func TestMeanExcessGpdMeanExcessReplay(t *testing.T) {
	replayExcess[float64](t)
	replayExcess[float32](t)
}
func replayExcess[T Float](t *testing.T) {
	t.Helper()
	a := replayData1[T, T](t, "mean_excess", MeanExcess[T])
	b := replay4[T, T](t, "gpd_mean_excess", GpdMeanExcess[T])
	t.Logf("mean_excess: %+v; gpd_mean_excess: %+v", a, b)
	require(t, a.rows == 39 && a.errorRows == 12 && b.rows == 82 && b.errorRows == 16, a, b)
}

func TestRunsClusterCountIntervalsExtremalIndexHillEstimatorMomentEstimatorPickandsEstimatorReplay(t *testing.T) {
	replayIndices[float64](t)
	replayIndices[float32](t)
}

// replayIndices adapts the compact references to the shared O/error checker.
func replayIndices[T Float](t *testing.T) {
	t.Helper()
	tailFunctions := map[string]func([]T, int) (T, error){"hill_estimator": HillEstimator[T], "moment_estimator": MomentEstimator[T], "pickands_estimator": PickandsEstimator[T]}
	for _, stem := range []string{"extremal_index", "tail_index"} {
		file := stem + choose(is32[T](), "_f32.tsv", ".tsv")
		text, e := os.ReadFile(filepath.Clean("../tests/data/" + file))
		require(t, e == nil, e)
		counts := map[string][2]int{}
		for line := range strings.SplitSeq(strings.TrimSpace(string(text)), "\n") {
			if strings.HasPrefix(line, "#") {
				continue
			}
			for record := range strings.SplitSeq(line, ";") {
				f := strings.Split(record, "\t")
				tail := stem == "tail_index"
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
					k := int(num(b[choose(tail, 0, 1)]))
					y, e := T(0), error(nil)
					if tail {
						y, e = tailFunctions[f[0]](data, k)
					} else {
						threshold := T(num(b[0]))
						switch f[0] {
						case "runs_cluster_count":
							var n int
							n, e = RunsClusterCount(data, threshold, k)
							y = T(n)
						case "runs_extremal_index":
							y, e = RunsExtremalIndex(data, threshold, k)
						case "intervals_extremal_index":
							y, e = IntervalsExtremalIndex(data, threshold)
						default:
							t.Fatal("unknown function", f[0])
						}
					}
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
		}
		want := map[string][2]int{"runs_cluster_count": {38, 6}, "runs_extremal_index": {38, 7}, "intervals_extremal_index": {38, 8}}
		if stem == "tail_index" {
			want = map[string][2]int{"hill_estimator": {35, 6}, "moment_estimator": {35, 12}, "pickands_estimator": {34, 6}}
		}
		require(t, reflect.DeepEqual(counts, want), counts)
		t.Logf("%s: %+v", file, counts)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoPorts()
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"gev", "gev_mle", "gpd", "gpd_mle", "likelihood", "lmoments", "moments", "pwm_fit", "return_level", "sample", "threshold"} {
		text, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(text), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			names[match[1]] = true
			require(t, ports[match[1]] != nil, "missing Go port", match[1])
		}
	}
	for name, fn := range ports {
		require(t, names[name] && reflect.TypeOf(fn).Kind() == reflect.Func, "no Rust function", name)
	}
	require(t, len(names) == 51 && len(ports) == 51, len(names), len(ports))
}

func rustGoPorts() map[string]any {
	return map[string]any{
		"gev_pdf": GevPdf[float64], "gev_ln_pdf": GevLnPdf[float64], "gev_cdf": GevCdf[float64],
		"gev_sf": GevSf[float64], "gev_quantile": GevQuantile[float64], "gev_fit_mle": GevFitMle[float64],
		"gpd_pdf": GpdPdf[float64], "gpd_ln_pdf": GpdLnPdf[float64], "gpd_cdf": GpdCdf[float64],
		"gpd_sf": GpdSf[float64], "gpd_quantile": GpdQuantile[float64], "gpd_fit_mle": GpdFitMle[float64],
		"gpd_profile_log_likelihood": GpdProfileLogLikelihood[float64], "gpd_shape_profile_interval": GpdShapeProfileInterval[float64], "gev_log_likelihood": GevLogLikelihood[float64],
		"gpd_log_likelihood": GpdLogLikelihood[float64], "gev_r_largest_log_likelihood": GevRLargestLogLikelihood[float64], "point_process_log_likelihood": PointProcessLogLikelihood[float64],
		"gev_score": GevScore[float64], "gev_observed_information": GevObservedInformation[float64], "gpd_score": GpdScore[float64],
		"gpd_observed_information": GpdObservedInformation[float64], "gev_l_moments": GevLMoments[float64], "gpd_l_moments": GpdLMoments[float64],
		"gev_l_kurtosis": GevLKurtosis[float64], "gpd_l_kurtosis": GpdLKurtosis[float64], "gev_mean": GevMean[float64],
		"gev_variance": GevVariance[float64], "gpd_mean": GpdMean[float64], "gpd_variance": GpdVariance[float64],
		"gev_fit_pwm": GevFitPwm[float64], "gpd_fit_pwm": GpdFitPwm[float64], "gev_return_level": GevReturnLevel[float64],
		"gpd_return_level": GpdReturnLevel[float64], "gev_return_level_gradient": GevReturnLevelGradient[float64], "gev_return_level_variance": GevReturnLevelVariance[float64],
		"gpd_return_level_gradient": GpdReturnLevelGradient[float64], "gpd_return_level_variance": GpdReturnLevelVariance[float64], "gev_return_period": GevReturnPeriod[float64],
		"gpd_return_period": GpdReturnPeriod[float64], "gev_return_level_interval": GevReturnLevelInterval[float64], "gpd_return_level_interval": GpdReturnLevelInterval[float64],
		"sample_l_moments": SampleLMoments[float64], "runs_cluster_count": RunsClusterCount[float64], "runs_extremal_index": RunsExtremalIndex[float64],
		"intervals_extremal_index": IntervalsExtremalIndex[float64], "mean_excess": MeanExcess[float64], "gpd_mean_excess": GpdMeanExcess[float64],
		"hill_estimator": HillEstimator[float64], "moment_estimator": MomentEstimator[float64], "pickands_estimator": PickandsEstimator[float64],
	}
}
