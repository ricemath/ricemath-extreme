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

#define F(n, S) rm_extreme_##n##S
#define D NULL
#define MARK 777
#define V(x) ((FT)(x))
#define W(x) ((double)(x))

/* A call that must give code 0 and one finite value. */
#define OK1(call, name) do { FT o = V(MARK); check((call) == 0 && fin(W(o)), name); } while (0)
/* A call that must give the code and leave out unchanged. */
#define ERR1(call, code, name) do { FT o = V(MARK); check((call) == (code) && W(o) == (double)MARK, name); } while (0)

#define RUN(S, FT, P, L, TOL) \
static void run##S(void) \
{ \
    const FT s[10] = {V(1), V(2), V(3), V(4), V(5), V(6), V(7), V(8), V(9), V(10)}; \
    const FT u[3] = {V(3), V(1), V(2)}; \
    const FT m[4] = {V(1), V(2), V(3), V(6)}; \
    const FT id[9] = {V(1), V(0), V(0), V(0), V(0), V(0), V(0), V(0), V(0)}; \
    const FT bad[9] = {V(1), V(1), V(0), V(0), V(0), V(0), V(0), V(0), V(0)}; \
    FT o = V(0); \
    FT a = V(0); \
    FT b = V(0); \
    FT c = V(0); \
    P p; \
    L l; \
    int32_t r; \
    /* layouts */ \
    check(sizeof(P) == 3 * sizeof(FT) && offsetof(P, loc) == 0 && offsetof(P, scale) == sizeof(FT) \
          && offsetof(P, shape) == 2 * sizeof(FT), "layout params" #S); \
    check(sizeof(L) == 4 * sizeof(FT) && offsetof(L, l1) == 0 && offsetof(L, l2) == sizeof(FT) \
          && offsetof(L, l3) == 2 * sizeof(FT) && offsetof(L, t3) == 3 * sizeof(FT), "layout l_moments" #S); \
    /* exact values */ \
    check(F(gpd_return_level, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), &o, D) == 0 && W(o) == 2.0, "gpd_return_level exact" #S); \
    check(F(mean_excess, S)(m, 4, V(2), &o, D) == 0 && W(o) == 2.5, "mean_excess exact" #S); \
    a = b = c = V(MARK); \
    r = F(gpd_return_level_gradient, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), &a, &b, &c, D); \
    check(r == 0 && W(a) == 6.0 && W(b) == 0.0 && W(c) == 0.0, "gpd_return_level_gradient exact" #S); \
    check(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0), id, &o, D) == 0 && W(o) == 1.0, "gev_return_level_variance exact" #S); \
    check(F(gpd_return_level_variance, S)(V(4), V(0.25), V(2), V(1.5), V(0.4), id, &o, D) == 0 && W(o) == 36.0, "gpd_return_level_variance exact" #S); \
    r = F(gev_cdf, S)(V(1), V(0), V(1), V(0.1), &a, D); \
    r |= F(gev_sf, S)(V(1), V(0), V(1), V(0.1), &b, D); \
    check(r == 0 && near(W(a) + W(b), 1.0, TOL), "cdf + sf is 1" #S); \
    check(F(gev_cdf, S)(V(3), V(3), V(2), V(0.5), &o, D) == 0 && near(W(o), 0.36787944117144233, TOL), "gev_cdf at loc" #S); \
    /* other functions */ \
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
    OK1(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), id, &o, D), "gev_return_level_variance" #S); \
    OK1(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), id, &o, D), "gpd_return_level_variance" #S); \
    a = b = c = V(MARK); \
    r = F(gev_return_level_gradient, S)(V(100), V(0), V(1), V(0.1), &a, &b, &c, D); \
    check(r == 0 && fin(W(a)) && fin(W(b)) && fin(W(c)), "gev_return_level_gradient" #S); \
    a = b = c = V(MARK); \
    r = F(gpd_return_level_gradient, S)(V(100), V(0.05), V(0), V(1), V(0.1), &a, &b, &c, D); \
    check(r == 0 && fin(W(a)) && fin(W(b)) && fin(W(c)), "gpd_return_level_gradient 2" #S); \
    r = F(gev_l_moments, S)(V(0), V(1), V(0.1), &l, D); \
    check(r == 0 && fin(W(l.l1)) && fin(W(l.l2)) && fin(W(l.l3)) && fin(W(l.t3)), "gev_l_moments" #S); \
    r = F(gpd_l_moments, S)(V(0), V(1), V(0.1), &l, D); \
    check(r == 0 && fin(W(l.l1)) && fin(W(l.l2)) && fin(W(l.l3)) && fin(W(l.t3)), "gpd_l_moments" #S); \
    r = F(sample_l_moments, S)(s, 10, &l, D); \
    check(r == 0 && fin(W(l.l1)) && fin(W(l.l2)) && fin(W(l.l3)) && fin(W(l.t3)), "sample_l_moments" #S); \
    r = F(gev_fit_pwm, S)(s, 10, &p, D); \
    check(r == 0 && fin(W(p.loc)) && fin(W(p.scale)) && fin(W(p.shape)), "gev_fit_pwm" #S); \
    r = F(gpd_fit_pwm, S)(s, 10, V(0.5), &p, D); \
    check(r == 0 && fin(W(p.loc)) && fin(W(p.scale)) && fin(W(p.shape)), "gpd_fit_pwm" #S); \
    p.loc = p.scale = p.shape = V(MARK); \
    r = F(gev_fit_mle, S)(s, 10, &p, D); \
    check((r == 0 && fin(W(p.loc)) && fin(W(p.scale)) && fin(W(p.shape))) \
          || ((r == 2 || r == 3) && W(p.loc) == (double)MARK && W(p.scale) == (double)MARK), "gev_fit_mle" #S); \
    p.loc = p.scale = p.shape = V(MARK); \
    r = F(gpd_fit_mle, S)(s, 10, V(0.5), &p, D); \
    check((r == 0 && fin(W(p.loc)) && fin(W(p.scale)) && fin(W(p.shape))) \
          || ((r == 2 || r == 3) && W(p.loc) == (double)MARK && W(p.scale) == (double)MARK), "gpd_fit_mle" #S); \
    /* error codes */ \
    ERR1(F(gev_pdf, S)(V(1), V(0), V(-1), V(0.1), &o, D), 769, "gev_pdf scale -1" #S); \
    ERR1(F(gev_mean, S)(V(0), V(1), V(1), &o, D), 2, "gev_mean shape 1" #S); \
    l.l1 = l.l2 = l.l3 = l.t3 = V(MARK); \
    check(F(sample_l_moments, S)(u, 3, &l, D) == 257 && W(l.l1) == (double)MARK, "sample_l_moments unsorted" #S); \
    check(F(sample_l_moments, S)(u, 0, &l, D) == 257 && W(l.l1) == (double)MARK, "sample_l_moments empty" #S); \
    check(F(sample_l_moments, S)(NULL, 0, &l, D) == 260 && F(sample_l_moments, S)(NULL, 3, &l, D) == 260 \
          && W(l.l1) == (double)MARK, "sample_l_moments null data" #S); \
    ERR1(F(gev_pdf, S)(V(1), V(0), V(1), V(0.1), NULL, D) + (int32_t)MARK * 0 + (int32_t)(W(o) == (double)MARK ? 0 : 1), 1284, "gev_pdf null out" #S); \
    check(F(gev_mean, S)(V(0), V(1), V(0.1), NULL, D) == 1028, "gev_mean null out" #S); \
    check(F(gev_l_moments, S)(V(0), V(1), V(0.1), NULL, D) == 1028, "gev_l_moments null out" #S); \
    check(F(sample_l_moments, S)(s, 10, NULL, D) == 772, "sample_l_moments null out" #S); \
    check(F(gev_fit_pwm, S)(s, 10, NULL, D) == 772, "gev_fit_pwm null out" #S); \
    check(F(gpd_fit_pwm, S)(s, 10, V(0.5), NULL, D) == 1028, "gpd_fit_pwm null out" #S); \
    check(F(mean_excess, S)(s, 10, V(0.5), NULL, D) == 1028, "mean_excess null out" #S); \
    check(F(gev_log_likelihood, S)(s, 10, V(5), V(3), V(0.1), NULL, D) == 1540, "gev_log_likelihood null out" #S); \
    check(F(gpd_return_level, S)(V(100), V(0.05), V(0), V(1), V(0.1), NULL, D) == 1540, "gpd_return_level null out" #S); \
    ERR1(F(gev_fit_pwm, S)(NULL, 10, &p, D) == 260 ? 260 : 0, 260, "gev_fit_pwm null data" #S); \
    check(F(gpd_fit_mle, S)(NULL, 10, V(0.5), &p, D) == 260, "gpd_fit_mle null data" #S); \
    check(F(mean_excess, S)(NULL, 10, V(0.5), &o, D) == 260, "mean_excess null data" #S); \
    check(F(gev_log_likelihood, S)(NULL, 10, V(5), V(3), V(0.1), &o, D) == 260, "gev_log_likelihood null data" #S); \
    a = b = c = V(MARK); \
    r = F(gev_return_level_gradient, S)(V(100), V(0), V(1), V(0.1), &a, &b, NULL, D); \
    check(r == 1796 && W(a) == (double)MARK && W(b) == (double)MARK, "gev gradient null out_shape" #S); \
    r = F(gpd_return_level_gradient, S)(V(100), V(0.05), V(0), V(1), V(0.1), &a, &b, NULL, D); \
    check(r == 2052 && W(a) == (double)MARK && W(b) == (double)MARK, "gpd gradient null out_shape" #S); \
    check(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), bad, &o, D) == 1281, "gev variance asymmetric cov" #S); \
    check(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), bad, &o, D) == 1537, "gpd variance asymmetric cov" #S); \
    check(F(gev_return_level_variance, S)(V(100), V(0), V(1), V(0.1), NULL, &o, D) == 1284, "gev variance null cov" #S); \
    check(F(gpd_return_level_variance, S)(V(100), V(0.05), V(0), V(1), V(0.1), NULL, &o, D) == 1540, "gpd variance null cov" #S); \
}

#define FT double
RUN(, double, rm_extreme_params, rm_extreme_l_moments, 1e-15)
#undef FT
#define FT float
RUN(_f32, float, rm_extreme_params_f32, rm_extreme_l_moments_f32, 1e-6)
#undef FT

static void run_detail(void)
{
    rm_extreme_error_detail d;
    rm_extreme_error_detail z;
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
    memset(&z, 0, sizeof z);
    check(rm_extreme_gev_mean(0, 1, 0.1, &out, &d) == 0 && memcmp(&d, &z, sizeof d) == 0, "detail zero on success");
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

int main(void)
{
    run();
    run_f32();
    run_detail();
    run_kinds();
    printf("smoke checks: %d, %s\n", g_checks, g_failed ? "FAILED" : "ok");
    return g_failed;
}
