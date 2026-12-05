/* C99 smoke test: calls every exported function of the C library and checks codes and values. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_extreme.h"

static int g_checks = 0;
static int g_failed = 0;

static void check(int ok, const char *name)
{
    g_checks++;
    if (!ok) {
        g_failed = 1;
        printf("FAIL: %s\n", name);
    }
}

static int fin(double v)
{
    return isfinite(v) != 0;
}

static int near(double a, double b, double tol)
{
    return fabs(a - b) <= tol;
}

static void chk_fin(int32_t r, double v, const char *name)
{
    check(r == 0 && fin(v), name);
}

static void chk_eq(int32_t r, double v, double want, double tol, const char *name)
{
    check(r == 0 && near(v, want, tol), name);
}

static void chk_code(int32_t r, int32_t want, double v, const char *name)
{
    check(r == want && v == 777.0, name);
}

static void chk_fin3(int32_t r, double a, double b, double c, const char *name)
{
    check(r == 0 && fin(a) && fin(b) && fin(c), name);
}

static void chk_fin4(int32_t r, const double *v, const char *name)
{
    check(r == 0 && fin(v[0]) && fin(v[1]) && fin(v[2]) && fin(v[3]), name);
}

/* A fit by maximum likelihood: finite fields, or code 2 or 3 and a first field that is unchanged. */
static void chk_mle(int32_t r, double a, double b, double c, const char *name)
{
    int good = r == 0 && fin(a) && fin(b) && fin(c);
    int unchanged = (r == 2 || r == 3) && a == 777.0;
    check(good || unchanged, name);
}

static int all_zero(const unsigned char *p, size_t n)
{
    size_t i;
    for (i = 0; i < n; i++) {
        if (p[i] != 0) {
            return 0;
        }
    }
    return 1;
}

#define F(n, S) rm_extreme_##n##S
#define D NULL
#define V(x) ((FT)(x))
#define W(x) ((double)(x))
#define OK1(call, name) o = V(777); r = (call); chk_fin(r, W(o), name)
#define EQ(call, want, tol, name) o = V(777); r = (call); chk_eq(r, W(o), want, tol, name)
#define GRAD(call, name) r = (call); chk_fin3(r, W(a), W(b), W(c), name)
#define PAR(call, fn, name) r = (call); fn(r, W(p.loc), W(p.scale), W(p.shape), name)
#define LMOM(call, name) r = (call); g[0] = W(l.l1); g[1] = W(l.l2); g[2] = W(l.l3); g[3] = W(l.t3); chk_fin4(r, g, name)
#define ERR1(call, code, name) o = V(777); r = (call); chk_code(r, code, W(o), name)

/* One macro writes the checks of both types. */
#define RUN_EXACT(S, FT, TOL) \
static void exact##S(void) \
{ \
    const FT m[4] = {V(1), V(2), V(3), V(6)}; \
    const FT id[9] = {V(1), V(0), V(0), V(0), V(0), V(0), V(0), V(0), V(0)}; \
    FT o = V(0); \
    FT a = V(777); \
    FT b = V(777); \
    FT c = V(777); \
    int32_t r; \
    EQ(F(gpd_return_level, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), &o, D), 2.0, 0.0, "gpd_return_level exact" #S); \
    EQ(F(mean_excess, S)(m, 4, V(2), &o, D), 2.5, 0.0, "mean_excess exact" #S); \
    r = F(gpd_return_level_gradient, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), &a, &b, &c, D); \
    check(r == 0, "gpd gradient code" #S); \
    check(W(a) == 6.0 && W(b) == 0.0 && W(c) == 0.0, "gpd_return_level_gradient exact" #S); \
    EQ(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0), id, &o, D), 1.0, 0.0, "gev variance exact" #S); \
    EQ(F(gpd_return_level_variance, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), id, &o, D), 36.0, 0.0, "gpd variance exact" #S); \
    r = F(gev_cdf, S)(V(1), V(0), V(1), V(0.1), &a, D); \
    r |= F(gev_sf, S)(V(1), V(0), V(1), V(0.1), &b, D); \
    chk_eq(r, W(a) + W(b), 1.0, TOL, "cdf + sf is 1" #S); \
    EQ(F(gev_cdf, S)(V(3), V(3), V(2), V(0.5), &o, D), 0.36787944117144233, TOL, "gev_cdf at loc" #S); \
}

#define RUN_FUNCS(S, FT) \
static void funcs##S(void) \
{ \
    const FT s[10] = {V(1), V(2), V(3), V(4), V(5), V(6), V(7), V(8), V(9), V(10)}; \
    const FT id[9] = {V(1), V(0), V(0), V(0), V(0), V(0), V(0), V(0), V(0)}; \
    FT bounds[2]; \
    size_t clusters = 0; \
    FT o = V(0); \
    int32_t r; \
    OK1(F(gev_l_kurtosis, S)(V(0.1), &o, D), "gev kurtosis" #S); \
    OK1(F(gev_return_period, S)(V(3), V(0), V(1), V(0.1), &o, D), "gev period" #S); \
    r = F(gev_return_level_interval, S)(V(10), V(0), V(1), V(0.1), id, V(1.96), bounds, D); \
    check(r == 0 && fin(W(bounds[0])) && bounds[0] <= bounds[1], "gev interval" #S); \
    OK1(F(gpd_l_kurtosis, S)(V(0.1), &o, D), "gpd kurtosis" #S); \
    OK1(F(gpd_return_period, S)(V(3), V(0.5), V(0), V(1), V(0.1), &o, D), "gpd period" #S); \
    r = F(gpd_return_level_interval, S)(V(10), V(0.5), V(0), V(1), V(0.1), id, V(1.96), bounds, D); \
    check(r == 0 && fin(W(bounds[0])) && bounds[0] <= bounds[1], "gpd interval" #S); \
    OK1(F(hill_estimator, S)(s, 10, 2, &o, D), "hill_estimator" #S); \
    OK1(F(moment_estimator, S)(s, 10, 2, &o, D), "moment_estimator" #S); \
    OK1(F(pickands_estimator, S)(s, 10, 2, &o, D), "pickands_estimator" #S); \
    OK1(F(intervals_extremal_index, S)(s, 10, V(5), &o, D), "intervals index" #S); \
    OK1(F(runs_extremal_index, S)(s, 10, V(5), 1, &o, D), "runs index" #S); \
    r = F(runs_cluster_count, S)(s, 10, V(5), 1, &clusters, D); \
    check(r == 0 && clusters == 1, "runs count" #S); \
    OK1(F(gev_pdf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gev_pdf" #S); \
    OK1(F(gev_ln_pdf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gev_ln_pdf" #S); \
    OK1(F(gev_quantile, S)(V(0.5), V(0), V(1), V(0.1), &o, D), "gev_quantile" #S); \
    OK1(F(gpd_pdf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gpd_pdf" #S); \
    OK1(F(gpd_ln_pdf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gpd_ln_pdf" #S); \
    OK1(F(gpd_cdf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gpd_cdf" #S); \
    OK1(F(gpd_sf, S)(V(1), V(0), V(1), V(0.1), &o, D), "gpd_sf" #S); \
    OK1(F(gpd_quantile, S)(V(0.5), V(0), V(1), V(0.1), &o, D), "gpd_quantile" #S); \
    OK1(F(gev_mean, S)(V(0), V(1), V(0.1), &o, D), "gev_mean" #S); \
    OK1(F(gev_variance, S)(V(0), V(1), V(0.1), &o, D), "gev_variance" #S); \
    OK1(F(gpd_mean, S)(V(0), V(1), V(0.1), &o, D), "gpd_mean" #S); \
    OK1(F(gpd_variance, S)(V(0), V(1), V(0.1), &o, D), "gpd_variance" #S); \
    OK1(F(gev_log_likelihood, S)(s, 10, V(5), V(3), V(0.1), &o, D), "gev_log_likelihood" #S); \
    OK1(F(gpd_log_likelihood, S)(s, 10, V(0.5), V(1), V(0.1), &o, D), "gpd_log_likelihood" #S); \
    OK1(F(gev_return_level, S)(V(100), V(0), V(1), V(0.1), &o, D), "gev_return_level" #S); \
    OK1(F(gpd_return_level, S)(V(100), V(0.05), V(0), V(1), V(0.1), &o, D), "gpd_return_level" #S); \
    OK1(F(gpd_mean_excess, S)(V(3), V(2), V(1), V(0.1), &o, D), "gpd_mean_excess" #S); \
    OK1(F(mean_excess, S)(s, 10, V(0.5), &o, D), "mean_excess" #S); \
    OK1(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), id, &o, D), "gev variance" #S); \
    OK1(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), id, &o, D), "gpd variance" #S); \
}

#define RUN_STRUCTS(S, FT, P, L) \
static void structs##S(void) \
{ \
    const FT s[10] = {V(1), V(2), V(3), V(4), V(5), V(6), V(7), V(8), V(9), V(10)}; \
    FT a = V(777); \
    FT b = V(777); \
    FT c = V(777); \
    double g[4]; \
    int32_t r; \
    P p = {V(0), V(0), V(0)}; \
    L l = {V(0), V(0), V(0), V(0)}; \
    check(sizeof(P) == 3 * sizeof(FT) && offsetof(P, loc) == 0 && offsetof(P, scale) == sizeof(FT) \
          && offsetof(P, shape) == 2 * sizeof(FT), "layout params" #S); \
    check(sizeof(L) == 4 * sizeof(FT) && offsetof(L, l1) == 0 && offsetof(L, l2) == sizeof(FT) \
          && offsetof(L, l3) == 2 * sizeof(FT) && offsetof(L, t3) == 3 * sizeof(FT), "layout l_moments" #S); \
    GRAD(F(gev_return_level_gradient, S)(V(100), V(0), V(1), V(0.1), &a, &b, &c, D), "gev gradient" #S); \
    GRAD(F(gpd_return_level_gradient, S)(V(100), V(0.05), V(0), V(1), V(0.1), &a, &b, &c, D), "gpd gradient" #S); \
    LMOM(F(gev_l_moments, S)(V(0), V(1), V(0.1), &l, D), "gev_l_moments" #S); \
    LMOM(F(gpd_l_moments, S)(V(0), V(1), V(0.1), &l, D), "gpd_l_moments" #S); \
    LMOM(F(sample_l_moments, S)(s, 10, &l, D), "sample_l_moments" #S); \
    PAR(F(gev_fit_pwm, S)(s, 10, &p, D), chk_fin3, "gev_fit_pwm" #S); \
    PAR(F(gpd_fit_pwm, S)(s, 10, V(0.5), &p, D), chk_fin3, "gpd_fit_pwm" #S); \
    p.loc = p.scale = p.shape = V(777); \
    PAR(F(gev_fit_mle, S)(s, 10, &p, D), chk_mle, "gev_fit_mle" #S); \
    p.loc = p.scale = p.shape = V(777); \
    PAR(F(gpd_fit_mle, S)(s, 10, V(0.5), &p, D), chk_mle, "gpd_fit_mle" #S); \
}

#define RUN_ERRORS(S, FT, L, P) \
static void errors##S(void) \
{ \
    P p = {V(0), V(0), V(0)}; \
    const FT s[10] = {V(1), V(2), V(3), V(4), V(5), V(6), V(7), V(8), V(9), V(10)}; \
    const FT u[3] = {V(3), V(1), V(2)}; \
    const FT bad[9] = {V(1), V(1), V(0), V(0), V(0), V(0), V(0), V(0), V(0)}; \
    FT o = V(0); \
    FT a = V(777); \
    FT b = V(777); \
    L l = {V(0), V(0), V(0), V(0)}; \
    int32_t r; \
    ERR1(F(gev_pdf, S)(V(1), V(0), V(-1), V(0.1), &o, D), 769, "gev_pdf scale -1" #S); \
    ERR1(F(gev_mean, S)(V(0), V(1), V(1), &o, D), 2, "gev_mean shape 1" #S); \
    l.l1 = l.l2 = l.l3 = l.t3 = V(777); \
    chk_code(F(sample_l_moments, S)(u, 3, &l, D), 257, W(l.l1), "sample_l_moments unsorted" #S); \
    chk_code(F(sample_l_moments, S)(u, 0, &l, D), 257, W(l.l1), "sample_l_moments empty" #S); \
    chk_code(F(sample_l_moments, S)(NULL, 0, &l, D), 260, W(l.l1), "sample_l_moments null data 0" #S); \
    chk_code(F(sample_l_moments, S)(NULL, 3, &l, D), 260, W(l.l1), "sample_l_moments null data 3" #S); \
    check(F(gev_pdf, S)(V(1), V(0), V(1), V(0.1), NULL, D) == 1284, "gev_pdf null out" #S); \
    check(F(gev_mean, S)(V(0), V(1), V(0.1), NULL, D) == 1028, "gev_mean null out" #S); \
    check(F(gev_l_moments, S)(V(0), V(1), V(0.1), NULL, D) == 1028, "gev_l_moments null out" #S); \
    check(F(sample_l_moments, S)(s, 10, NULL, D) == 772, "sample_l_moments null out" #S); \
    check(F(gev_fit_pwm, S)(s, 10, NULL, D) == 772, "gev_fit_pwm null out" #S); \
    check(F(gpd_fit_pwm, S)(s, 10, V(0.5), NULL, D) == 1028, "gpd_fit_pwm null out" #S); \
    check(F(mean_excess, S)(s, 10, V(0.5), NULL, D) == 1028, "mean_excess null out" #S); \
    check(F(gev_log_likelihood, S)(s, 10, V(5), V(3), V(0.1), NULL, D) == 1540, "gev_log_likelihood null out" #S); \
    check(F(gpd_return_level, S)(V(100), V(0.05), V(0), V(1), V(0.1), NULL, D) == 1540, "gpd_return_level null out" #S); \
    check(F(gev_fit_pwm, S)(NULL, 10, &p, D) == 260, "gev_fit_pwm null data" #S); \
    check(F(gpd_fit_mle, S)(NULL, 10, V(0.5), &p, D) == 260, "gpd_fit_mle null data" #S); \
    check(F(mean_excess, S)(NULL, 10, V(0.5), &o, D) == 260, "mean_excess null data" #S); \
    check(F(gev_log_likelihood, S)(NULL, 10, V(5), V(3), V(0.1), &o, D) == 260, "gev_log_likelihood null data" #S); \
    r = F(gev_return_level_gradient, S)(V(100), V(0), V(1), V(0.1), &a, &b, NULL, D); \
    check(r == 1796 && W(a) == 777.0 && W(b) == 777.0, "gev gradient null out_shape" #S); \
    r = F(gpd_return_level_gradient, S)(V(100), V(0.05), V(0), V(1), V(0.1), &a, &b, NULL, D); \
    check(r == 2052 && W(a) == 777.0 && W(b) == 777.0, "gpd gradient null out_shape" #S); \
    check(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), bad, &o, D) == 1281, "gev variance asymmetric cov" #S); \
    check(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), bad, &o, D) == 1537, "gpd variance asymmetric cov" #S); \
    check(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), NULL, &o, D) == 1284, "gev variance null cov" #S); \
    check(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), NULL, &o, D) == 1540, "gpd variance null cov" #S); \
}

#define FT double
RUN_EXACT(, double, 1e-15)
RUN_FUNCS(, double)
RUN_STRUCTS(, double, rm_extreme_params, rm_extreme_l_moments)
RUN_ERRORS(, double, rm_extreme_l_moments, rm_extreme_params)
#undef FT
#define FT float
RUN_EXACT(_f32, float, 1e-6)
RUN_FUNCS(_f32, float)
RUN_STRUCTS(_f32, float, rm_extreme_params_f32, rm_extreme_l_moments_f32)
RUN_ERRORS(_f32, float, rm_extreme_l_moments_f32, rm_extreme_params_f32)
#undef FT

static void run_detail(void)
{
    rm_extreme_error_detail d;
    double out = 0.0;
    check(sizeof d == 208 && offsetof(rm_extreme_error_detail, code) == 0 && offsetof(rm_extreme_error_detail, set) == 4
          && offsetof(rm_extreme_error_detail, expected) == 8 && offsetof(rm_extreme_error_detail, found) == 16
          && offsetof(rm_extreme_error_detail, index) == 24 && offsetof(rm_extreme_error_detail, expected_value) == 32
          && offsetof(rm_extreme_error_detail, found_value) == 40 && offsetof(rm_extreme_error_detail, field) == 48
          && offsetof(rm_extreme_error_detail, reason) == 80, "layout detail");
    memset(&d, 0xA5, sizeof d);
    check(rm_extreme_gev_pdf(0.5, 0, 0, 0.1, &out, &d) == 769 && d.code == 769 && d.set == 0u
          && strcmp(d.field, "scale") == 0 && strcmp(d.reason, "must be finite and greater than 0") == 0, "detail scale");
    memset(&d, 0xA5, sizeof d);
    check(rm_extreme_gev_mean(0, 1, 0.1, NULL, &d) == 1028 && strcmp(d.field, "out") == 0, "detail null out");
    memset(&d, 0xA5, sizeof d);
        check(rm_extreme_gev_mean(0, 1, 0.1, &out, &d) == 0 && all_zero((const unsigned char *)&d, sizeof d), "detail zero on success");
}

static void run_kinds(void)
{
    static const char *const names[7] = {"ok", "invalid_input", "no_value", "no_convergence",
                                         "null_pointer", "panic", "unknown_error"};
    int32_t i;
    check(rm_extreme_error_kind(1284) == 4, "error_kind 1284");
    check(strcmp(rm_extreme_error_kind_name(1284), "null_pointer") == 0, "error_kind_name 1284");
    for (i = 0; i < 7; i++) {
        check(strcmp(rm_extreme_error_kind_name(i), names[i]) == 0, "error_kind_name table");
    }
    check(strcmp(rm_extreme_error_kind_name(99), "unknown") == 0, "error_kind_name 99");
    check(strlen(rm_extreme_version()) > 0, "version not empty");
}

static void run_part3(void)
{
    const double data[] = {1, 2, 3, 4, 6, 9, 15, 25, 40};
    const float data32[] = {1, 2, 3, 4, 6, 9, 15, 25, 40};
    const double cov[9] = {0};
    const float cov32[9] = {0};
    double out[2] = {0};
    float out32[2] = {0};
    size_t count = 0;
#define PART3(S, DATA, COV, OUT) \
    check(F(gev_l_kurtosis, S)(0, OUT, NULL) == 0, "gev_l_kurtosis"); \
    check(F(gpd_l_kurtosis, S)(0, OUT, NULL) == 0, "gpd_l_kurtosis"); \
    check(F(gev_return_period, S)(2, 0, 1, 0, OUT, NULL) == 0, "gev_return_period"); \
    check(F(gpd_return_period, S)(2, 0.5, 0, 1, 0, OUT, NULL) == 0, "gpd_return_period"); \
    check(F(gev_return_level_interval, S)(10, 0, 1, 0, COV, 2, OUT, NULL) == 0, "gev_return_level_interval"); \
    check(F(gpd_return_level_interval, S)(10, 0.5, 0, 1, 0, COV, 2, OUT, NULL) == 0, "gpd_return_level_interval"); \
    check(F(runs_cluster_count, S)(DATA, 9, 3, 1, &count, NULL) == 0, "runs_cluster_count"); \
    check(F(runs_extremal_index, S)(DATA, 9, 3, 1, OUT, NULL) == 0, "runs_extremal_index"); \
    check(F(intervals_extremal_index, S)(DATA, 9, 3, OUT, NULL) == 0, "intervals_extremal_index"); \
    check(F(hill_estimator, S)(DATA, 9, 4, OUT, NULL) == 0, "hill_estimator"); \
    check(F(moment_estimator, S)(DATA, 9, 4, OUT, NULL) == 0, "moment_estimator"); \
    check(F(pickands_estimator, S)(DATA, 9, 2, OUT, NULL) == 0, "pickands_estimator");
    PART3(, data, cov, out)
    PART3(_f32, data32, cov32, out32)
#undef PART3
}

int main(void)
{
    exact();
    funcs();
    structs();
    errors();
    exact_f32();
    funcs_f32();
    structs_f32();
    errors_f32();
    run_detail();
    run_kinds();
    run_part3();
    printf("smoke checks: %d, %s\n", g_checks, g_failed ? "FAILED" : "ok");
    return g_failed;
}
