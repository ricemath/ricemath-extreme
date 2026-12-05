// PWM tests replay generated fits and check location, scale and skewness.
package extreme

import (
	"testing"
)

func TestGevFitPwmGpdFitPwmReplay(t *testing.T) {
	pwmReplay[float64](t)
	pwmReplay[float32](t)
}

func pwmReplay[T Float](t *testing.T) {
	t.Helper()
	g := replayData[T, Params[T]](t, "gev_fit_pwm", GevFitPwm[T])
	p := replayData1[T, Params[T]](t, "gpd_fit_pwm", GpdFitPwm[T])
	t.Logf("PWM f32=%v: GEV=%+v GPD=%+v", is32[T](), g, p)
	require(t, g.rows == 27 && g.errorRows == 12 && p.rows == 30 && p.errorRows == 18, g, p)
}
