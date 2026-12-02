// Threshold and tail estimators: shared references, invariance and public API parity.
package extreme

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strconv"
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

// dataRows reads the compact reference records, whose comments replace a header.
func dataRows(t *testing.T, file string) [][]string {
	t.Helper()
	text, e := os.ReadFile(filepath.Clean("../tests/data/" + file))
	require(t, e == nil, e)
	var rows [][]string
	for line := range strings.SplitSeq(strings.TrimSpace(string(text)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		for record := range strings.SplitSeq(line, ";") {
			rows = append(rows, strings.Split(record, "\t"))
		}
	}
	return rows
}

func typedList[T Float](s string) []T {
	if s == "" {
		return nil
	}
	parts := strings.Split(s, ",")
	out := make([]T, len(parts))
	for i, p := range parts {
		out[i] = T(num(p))
	}
	return out
}

func referenceValue[T Float](t *testing.T, y T, e error, block []string, tail bool) bool {
	t.Helper()
	if block[0] != "-" {
		require(t, errorOK(block[0], e), block, y, e)
		return false
	}
	require(t, e == nil, block, e)
	o, scale, bound, x := num(block[1]), num(block[2]), num(block[3]), num(block[4])
	tolerance := bound * float64(epsilon[T]()) * scale
	require(t, math.Abs(float64(y)-o) <= tolerance, "O", block, y)
	if tail {
		require(t, math.Abs(x-o) <= 1e-6*scale, "X", block, y)
	} else {
		require(t, math.Abs(float64(y)-x) <= tolerance, "X", block, y)
	}
	return true
}

func extremalFunction[T Float](name string, data []T, threshold T, run int) (T, error) {
	switch name {
	case "runs_cluster_count":
		n, e := RunsClusterCount(data, threshold, run)
		return T(n), e
	case "runs_extremal_index":
		return RunsExtremalIndex(data, threshold, run)
	default:
		return IntervalsExtremalIndex(data, threshold)
	}
}

func TestRunsClusterCountIntervalsExtremalIndexReplay(t *testing.T) {
	replayExtremal[float64](t)
	replayExtremal[float32](t)
	for _, run := range []int{1, 2, 5, math.MaxInt} {
		n, e := RunsClusterCount([]float64{2, 0, 0, 2}, 1, run)
		require(t, e == nil && n == choose(run <= 2, 2, 1), n, e)
	}
	for _, run := range []int{1, 2, 5} {
		data := make([]float32, 20)
		data[1], data[10] = 2, 2
		y, e := RunsExtremalIndex(data, 1, run)
		require(t, e == nil && y == 1, y, e)
		y, e = IntervalsExtremalIndex(data, 1)
		require(t, e == nil && y == 1, y, e)
	}
}

func replayExtremal[T Float](t *testing.T) {
	t.Helper()
	counts := map[string][2]int{}
	file := choose(is32[T](), "extremal_index_f32.tsv", "extremal_index.tsv")
	for _, f := range dataRows(t, file) {
		require(t, len(f) >= 10 && (len(f)-3)%7 == 0, f)
		data := typedList[T](f[2])
		for i := 3; i < len(f); i += 7 {
			b := f[i : i+7]
			run, e := strconv.Atoi(b[1])
			require(t, e == nil, e)
			threshold := T(num(b[0]))
			y, e := extremalFunction(f[0], data, threshold, run)
			c := counts[f[0]]
			c[0]++
			if b[2] != "-" {
				c[1]++
			}
			counts[f[0]] = c
			if !referenceValue(t, y, e, b[2:], false) {
				continue
			}
			if f[0] == "runs_cluster_count" {
				require(t, float64(y) == num(b[3]), f, y)
			}
			scaled := slices.Clone(data)
			for j := range scaled {
				scaled[j] *= 2
			}
			z, e := extremalFunction(f[0], scaled, T(2*threshold), run)
			require(t, e == nil && z == y, f, z, e)
			rev := slices.Clone(data)
			slices.Reverse(rev)
			z, e = extremalFunction(f[0], rev, threshold, run)
			require(t, e == nil && abs(y-z) <= T(num(b[5])*float64(epsilon[T]())*num(b[4])), f, z, e)
		}
	}
	want := map[string][2]int{"runs_cluster_count": {38, 6}, "runs_extremal_index": {38, 7}, "intervals_extremal_index": {38, 8}}
	require(t, reflect.DeepEqual(counts, want), counts)
	t.Logf("%s: %+v", file, counts)
}

func TestHillEstimatorMomentEstimatorPickandsEstimatorReplay(t *testing.T) {
	replayTail[float64](t)
	replayTail[float32](t)
}

func replayTail[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func([]T, int) (T, error){"hill_estimator": HillEstimator[T], "moment_estimator": MomentEstimator[T], "pickands_estimator": PickandsEstimator[T]}
	counts := map[string][2]int{}
	file := choose(is32[T](), "tail_index_f32.tsv", "tail_index.tsv")
	for _, f := range dataRows(t, file) {
		require(t, len(f) >= 8 && (len(f)-2)%6 == 0, f)
		data := profileData[T](f[1])
		slices.Sort(data)
		estimator := functions[f[0]]
		for i := 2; i < len(f); i += 6 {
			b := f[i : i+6]
			k, e := strconv.Atoi(b[0])
			require(t, e == nil, e)
			y, e := estimator(data, k)
			c := counts[f[0]]
			c[0]++
			if b[1] != "-" {
				c[1]++
			}
			counts[f[0]] = c
			if !referenceValue(t, y, e, b[1:], true) {
				continue
			}
			scaled := slices.Clone(data)
			for j := range scaled {
				scaled[j] *= 2
			}
			z, e := estimator(scaled, k)
			tolerance := T(T(128*epsilon[T]()) * (1 + abs(y)))
			require(t, e == nil && abs(y-z) <= tolerance, f, z, e)
			if f[0] == "pickands_estimator" {
				for j := range scaled {
					scaled[j] = data[j] + 2
				}
				z, e = estimator(scaled, k)
				require(t, e == nil && abs(y-z) <= tolerance, f, z, e)
			}
		}
	}
	want := map[string][2]int{"hill_estimator": {35, 6}, "moment_estimator": {35, 12}, "pickands_estimator": {34, 6}}
	require(t, reflect.DeepEqual(counts, want), counts)
	t.Logf("%s: %+v", file, counts)
}

func TestHillEstimatorMomentEstimatorPickandsEstimatorRankBoundaries(t *testing.T) {
	for _, f := range []func([]float64, int) (float64, error){HillEstimator[float64], MomentEstimator[float64], PickandsEstimator[float64]} {
		_, e := f([]float64{0, 0, 0, 1}, 1)
		require(t, errors.Is(e, ErrNoValue), e)
		for _, k := range []int{-1, 0, 4, math.MaxInt} {
			_, e = f([]float64{1, 2, 4, 8}, k)
			require(t, errorOK("InvalidInput:k", e), e)
		}
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e = f([]float64{x}, 0)
			require(t, errorOK("InvalidInput:data", e), e)
		}
		_, e = f([]float64{2, 1}, 0)
		require(t, errorOK("InvalidInput:data", e), e)
	}
	_, e := HillEstimator([]float64{0x1p-1022, 1, math.MaxFloat64}, 2)
	require(t, e == nil, e)
	_, e = MomentEstimator([]float32{0x1p-126, 1, math.MaxFloat32}, 2)
	require(t, e == nil, e)
	_, e = PickandsEstimator([]float64{-math.MaxFloat64, -math.MaxFloat64, -math.MaxFloat64 / 2, math.MaxFloat64}, 1)
	require(t, e == nil, e)
	y, e := HillEstimator([]float64{1, 1}, 1)
	require(t, e == nil && y == 0, y, e)
}

func TestMeanExcessGpdMeanExcessProperties(t *testing.T) {
	excessProperties[float64](t)
	excessProperties[float32](t)
}

func excessProperties[T Float](t *testing.T) {
	t.Helper()
	for _, data := range [][]T{{1, 2, 3, 6}, {6, 1, 2, 3}, {3, 6, 1, 2}, {2, 2, 6, 3, 1}} {
		y, e := MeanExcess(data, 2)
		require(t, e == nil && y == 2.5, y, e)
	}
	for _, p := range [][3]T{{0, 1, 0}, {1, 1, 0.3}, {0, 4, -0.5}, {2, 2, 0.25}} {
		excess, e := GpdMeanExcess(p[0], p[0], p[1], p[2])
		require(t, e == nil, e)
		mean, e := GpdMean(p[0], p[1], p[2])
		require(t, e == nil, e)
		require(t, abs(excess-(mean-p[0])) <= T(8*epsilon[T]())*abs(mean-p[0]), excess, mean)
	}
	for _, shape := range []T{0.3, -0.3} {
		levels := choose(shape > 0, []T{0, 1, 4, 10}, []T{0, 0.5, 1, 2})
		previous, e := GpdMeanExcess(levels[0], 0, 1, shape)
		require(t, e == nil, e)
		for _, level := range levels[1:] {
			y, e := GpdMeanExcess(level, 0, 1, shape)
			require(t, e == nil && choose(shape > 0, y > previous, y < previous), y, e)
			previous = y
		}
	}
	_, e := MeanExcess([]T{1, 2, 2}, 2)
	require(t, errors.Is(e, ErrNoValue), e)
	_, e = MeanExcess([]T{1}, 5)
	require(t, errors.Is(e, ErrNoValue), e)
	_, e = GpdMeanExcess(T(-0.1), 0, 1, 0.3)
	require(t, errorOK("InvalidInput:level", e), e)
	for _, level := range []T{2, 4} {
		_, e = GpdMeanExcess(level, 0, 1, -0.5)
		require(t, errors.Is(e, ErrNoValue), e)
	}
	_, e = GpdMeanExcess(T(0), 0, 1, 1)
	require(t, errors.Is(e, ErrNoValue), e)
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
		"gev_pdf":                      GevPdf[float64],
		"gev_ln_pdf":                   GevLnPdf[float64],
		"gev_cdf":                      GevCdf[float64],
		"gev_sf":                       GevSf[float64],
		"gev_quantile":                 GevQuantile[float64],
		"gev_fit_mle":                  GevFitMle[float64],
		"gpd_pdf":                      GpdPdf[float64],
		"gpd_ln_pdf":                   GpdLnPdf[float64],
		"gpd_cdf":                      GpdCdf[float64],
		"gpd_sf":                       GpdSf[float64],
		"gpd_quantile":                 GpdQuantile[float64],
		"gpd_fit_mle":                  GpdFitMle[float64],
		"gpd_profile_log_likelihood":   GpdProfileLogLikelihood[float64],
		"gpd_shape_profile_interval":   GpdShapeProfileInterval[float64],
		"gev_log_likelihood":           GevLogLikelihood[float64],
		"gpd_log_likelihood":           GpdLogLikelihood[float64],
		"gev_r_largest_log_likelihood": GevRLargestLogLikelihood[float64],
		"point_process_log_likelihood": PointProcessLogLikelihood[float64],
		"gev_score":                    GevScore[float64],
		"gev_observed_information":     GevObservedInformation[float64],
		"gpd_score":                    GpdScore[float64],
		"gpd_observed_information":     GpdObservedInformation[float64],
		"gev_l_moments":                GevLMoments[float64],
		"gpd_l_moments":                GpdLMoments[float64],
		"gev_l_kurtosis":               GevLKurtosis[float64],
		"gpd_l_kurtosis":               GpdLKurtosis[float64],
		"gev_mean":                     GevMean[float64],
		"gev_variance":                 GevVariance[float64],
		"gpd_mean":                     GpdMean[float64],
		"gpd_variance":                 GpdVariance[float64],
		"gev_fit_pwm":                  GevFitPwm[float64],
		"gpd_fit_pwm":                  GpdFitPwm[float64],
		"gev_return_level":             GevReturnLevel[float64],
		"gpd_return_level":             GpdReturnLevel[float64],
		"gev_return_level_gradient":    GevReturnLevelGradient[float64],
		"gev_return_level_variance":    GevReturnLevelVariance[float64],
		"gpd_return_level_gradient":    GpdReturnLevelGradient[float64],
		"gpd_return_level_variance":    GpdReturnLevelVariance[float64],
		"gev_return_period":            GevReturnPeriod[float64],
		"gpd_return_period":            GpdReturnPeriod[float64],
		"gev_return_level_interval":    GevReturnLevelInterval[float64],
		"gpd_return_level_interval":    GpdReturnLevelInterval[float64],
		"sample_l_moments":             SampleLMoments[float64],
		"runs_cluster_count":           RunsClusterCount[float64],
		"runs_extremal_index":          RunsExtremalIndex[float64],
		"intervals_extremal_index":     IntervalsExtremalIndex[float64],
		"mean_excess":                  MeanExcess[float64],
		"gpd_mean_excess":              GpdMeanExcess[float64],
		"hill_estimator":               HillEstimator[float64],
		"moment_estimator":             MomentEstimator[float64],
		"pickands_estimator":           PickandsEstimator[float64],
	}
}
