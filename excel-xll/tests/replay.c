/* Given native R/END records, replay all f64 UDFs and reject missing coverage. */
#include "ricemath_extreme.h"
#include <stdlib.h>
#include <inttypes.h>
#define UNPACK(...) __VA_ARGS__
#define EXPAND(tuple) UNPACK tuple
static const char *const function_names[] = {
    "sample_l_moments", "gev_fit_pwm", "gpd_fit_pwm", "gev_fit_mle",
    "gpd_fit_mle", "gev_log_likelihood", "gpd_log_likelihood", "mean_excess",
    "gev_return_level", "gpd_return_level", "gpd_mean_excess", "gev_return_level_gradient",
    "gev_return_level_variance", "gpd_return_level_gradient", "gpd_return_level_variance", "gev_pdf",
    "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile",
    "gpd_pdf", "gpd_ln_pdf", "gpd_cdf", "gpd_sf",
    "gpd_quantile", "gev_mean", "gev_variance", "gpd_mean",
    "gpd_variance", "gev_l_moments", "gpd_l_moments", "gpd_profile_log_likelihood",
    "gpd_shape_profile_interval", "gev_r_largest_log_likelihood", "point_process_log_likelihood", "gev_score",
    "gev_observed_information", "gpd_score", "gpd_observed_information", "gev_l_kurtosis",
    "gpd_l_kurtosis", "gev_return_period", "gpd_return_period", "gev_return_level_interval",
    "gpd_return_level_interval", "runs_cluster_count", "runs_extremal_index", "intervals_extremal_index",
    "hill_estimator", "moment_estimator", "pickands_estimator",
};
static XLOPER12 input_cells[8192], cov_cells[9];
static XLOPER12 multi(XLOPER12 *cells, const double *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 value = {.xltype = xltypeMulti};
    value.val.array.lparray = cells; value.val.array.rows = 1; value.val.array.columns = (int32_t)n;
    return value;
}
static int matches(const XLOPER12 *value, const double *expected, size_t n, long status);
#define SHAPE(tag, invoke, csig, call, prep, kind, n, lead, types, names, native) \
    typedef int32_t (*Native_##tag)(EXPAND(csig)); \
    static const XLOPER12 *call_##tag(FARPROC address, Native_##tag core, const double *values, size_t length) { \
        typedef XLOPER12 *(__stdcall *Function) SIG_##tag; Function fn = NULL; \
        memcpy((void *)&fn, (const void *)&address, sizeof fn); \
        double a[6] = {0}; XLOPER12 x = {0}; XLOPER12 v = {0}; (void)x; (void)v; (void)a; size_t scalar_count = lead; \
        if ((int64_t)length < (int64_t)scalar_count) { return NULL; } \
        for (size_t j = scalar_count; j != 0; --j) { a[j - 1] = values[j - 1]; } \
        if (strstr(names, "data") != NULL) { x = multi(input_cells, values + (lead), length - (lead)); } \
        if (strstr(names, "cov") != NULL) { \
            size_t offset = strstr(names, ",z") != NULL ? (lead) - 1 : (lead); \
            if (length != offset + 9 + ((lead) - offset)) { return NULL; } \
            v = multi(cov_cells, values + offset, 9); \
            if (offset != (lead)) { a[offset] = values[offset + 9]; } \
        } \
        const XLOPER12 *actual = fn invoke; double out[9] = {0}; size_t count = 0; \
        rm_extreme_params fit = {0}; rm_extreme_l_moments lm = {0}; (void)fit; (void)lm; (void)count; \
        int32_t status = core native; \
        if ((kind) == 1) { out[0] = fit.loc; out[1] = fit.scale; out[2] = fit.shape; } \
        if ((kind) == 2) { out[0] = lm.l1; out[1] = lm.l2; out[2] = lm.l3; out[3] = lm.t3; } \
        if ((kind) == 3) { out[0] = (double)count; } \
        if (matches(actual, out, n, status) == 0) { return NULL; } \
        static XLOPER12 snapshot; snapshot = *actual; return &snapshot; \
    }
#include "udf_list.h"
#undef SHAPE
#define UDF(suffix, id, shape, help) \
    static const XLOPER12 *test_##suffix(FARPROC address, const double *values, size_t n) { return call_##shape(address, rm_extreme_##suffix, values, n); }
#include "udf_list.h"
#undef UDF
static const XLOPER12 *dispatch(HMODULE module, const char *name, const double *values, size_t n) {
    const struct { const char *name; const char *symbol; const XLOPER12 *(*call)(FARPROC, const double *, size_t); } entries[] = {
#define UDF(suffix, id, shape, help) {#suffix, "xll_" #suffix, test_##suffix},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
        if (strcmp(name, entries[i].name) == 0) { return entries[i].call(GetProcAddress(module, entries[i].symbol), values, n); }
    }
    return NULL;
}
static int decode(const char *text, double *values, size_t *count) {
    *count = 0;
    if (*text == '\0' || strcmp(text, "-") == 0) { return 1; }
    const char *cursor = text;
    while (*cursor != '\0') {
        if (*count == 8192 || strspn(cursor, "0123456789abcdef") != 16) { return 0; }
        char *end = NULL; uint64_t bits = strtoull(cursor, &end, 16);
        if (end == NULL || (*end != ',' && *end != '\0')) { return 0; }
        memcpy(&values[(*count)++], &bits, sizeof bits);
        if (*end == '\0') { break; }
        cursor = end + 1;
        if (*cursor == '\0') { return 0; }
    }
    return 1;
}
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y;
}
static int matches(const XLOPER12 *value, const double *expected, size_t n, long status) {
    if (value == NULL) { return 0; }
    if (status != 0) { long kind = status & 255; return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    if (n == 1) { return value->xltype == xltypeNum && same_bits(value->val.num, expected[0]); }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) { const XLOPER12 *cell = &value->val.array.lparray[i]; if (cell->xltype != xltypeNum || same_bits(cell->val.num, expected[i]) == 0) { return 0; } }
    return 1;
}
typedef struct { unsigned differences; unsigned total; unsigned replayed; unsigned skipped; unsigned ended; unsigned successes[51]; } Replay;
static void record(HMODULE module, Replay *r, char *line) {
    char *fields[8] = {line}; size_t width = 1;
    for (char *c = line; *c != '\0'; ++c) { if (*c == '\t' && width < 8) { *c = '\0'; fields[width++] = c + 1; } }
    if (width != 8 || strcmp(fields[0], "R") != 0 || r->ended != 0) { ++r->differences; return; }
    ++r->total;
    if (strcmp(fields[1], "f64") != 0) { ++r->skipped; return; }
    unsigned long index = strtoul(fields[2], NULL, 10); size_t n = 0; size_t outputs = 0; double values[8192]; double expected[8192];
    if (index >= 51 || decode(fields[4], values, &n) == 0 || decode(fields[5], expected, &outputs) == 0) { ++r->differences; return; }
    char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", function_names[index]);
    if (GetProcAddress(module, symbol) == NULL) { ++r->skipped; return; }
    long status = strtol(fields[6], NULL, 10);
    const XLOPER12 *actual = dispatch(module, function_names[index], values, n); ++r->replayed;
    if (matches(actual, expected, outputs, status) == 0) { if (r->differences++ < 10) { (void)fprintf(stderr, "%s %s differs\n", fields[3], function_names[index]); } }
    else if (status == 0) { ++r->successes[index]; }
}
static int replay(HMODULE module, const char *path) {
    FILE *stream = fopen(path, "r");
    if (stream == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    Replay r = {0};
    for (size_t i = 0; i < sizeof function_names / sizeof function_names[0]; ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", function_names[i]);
        if (GetProcAddress(module, symbol) == NULL) { ++r.differences; (void)fprintf(stderr, "missing rm_extreme_%s\n", function_names[i]); }
    }
    char line[262144];
    while (fgets(line, sizeof line, stream) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { if (r.ended != 0 || strtoul(line + 4, NULL, 10) != r.total) { ++r.differences; } r.ended = 1; }
        else { record(module, &r, line); }
    }
    if (ferror(stream) != 0 || r.ended == 0) { ++r.differences; }
    (void)fclose(stream);
    for (size_t i = 0; i < 51; ++i) { if (r.successes[i] == 0) { ++r.differences; (void)fprintf(stderr, "no valid replay for %s\n", function_names[i]); } }
    (void)printf("XLL replay: %u lines, %u replayed, %u skipped, %u differences\n", r.total, r.replayed, r.skipped, r.differences);
    return r.differences == 0 ? 0 : 1;
}
