/* C99 test of the measured calls: replays tests/data/uncertain_reference.tsv through the _u and
 * _propagate forms in both precisions, then checks edge cases. Usage: uncertain <tsv path>. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_extreme_uncertain.h"

typedef void (*fn_t)(void);
/* kind 0: one output; 1: three L-moment outputs; 2: three gradient outputs. */
typedef struct { const char *name; int nin; int kind; fn_t u, p, plain; } entry;

static int failures = 0;
#define CHECK(cond, ...) do { if (!(cond)) { failures++; printf("FAIL %s:%d ", __FILE__, __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)

/* The functions of the reference file by their row name; k is the output of a three-output call. */
#define LIST(X) \
  X(gev_pdf, 4, 0) X(gev_ln_pdf, 4, 0) X(gev_cdf, 4, 0) X(gev_sf, 4, 0) X(gev_quantile, 4, 0) \
  X(gpd_pdf, 4, 0) X(gpd_ln_pdf, 4, 0) X(gpd_cdf, 4, 0) X(gpd_sf, 4, 0) X(gpd_quantile, 4, 0) \
  X(gev_mean, 3, 0) X(gev_variance, 3, 0) X(gpd_mean, 3, 0) X(gpd_variance, 3, 0) \
  X(gev_l_kurtosis, 1, 0) X(gpd_l_kurtosis, 1, 0) \
  X(gev_return_level, 4, 0) X(gpd_return_level, 5, 0) X(gev_return_period, 4, 0) \
  X(gpd_return_period, 5, 0) X(gpd_mean_excess, 4, 0) \
  X(gev_l_moments, 3, 1) X(gpd_l_moments, 3, 1) \
  X(gev_return_level_gradient, 4, 2) X(gpd_return_level_gradient, 5, 2)
#define E64(n, nin, kind) { #n, nin, kind, (fn_t)rm_extreme_##n##_u, (fn_t)rm_extreme_##n##_propagate, (fn_t)rm_extreme_##n },
#define E32(n, nin, kind) { #n, nin, kind, (fn_t)rm_extreme_##n##_f32_u, (fn_t)rm_extreme_##n##_f32_propagate, (fn_t)rm_extreme_##n##_f32 },
static const entry T64[] = { LIST(E64) { 0, 0, 0, 0, 0, 0 } };
static const entry T32[] = { LIST(E32) { 0, 0, 0, 0, 0, 0 } };

/* Maps a row name and output to its entry; sets k to the output index of a three-output call. */
static const entry *by_name(const entry *table, const char *name, size_t len) {
  const entry *e;
  for (e = table; e->name; e++) if (strlen(e->name) == len && strncmp(e->name, name, len) == 0) return e;
  return 0;
}
static const entry *find(const entry *table, const char *row, int *k) {
  size_t len = strlen(row);
  char moments[32];
  const entry *e;
  *k = 0;
  if ((e = by_name(table, row, len)) != 0) return e;
  if (len > 2 && row[len - 2] == '_' && row[len - 1] >= '0' && row[len - 1] <= '2') {
    *k = row[len - 1] - '0';
    return by_name(table, row, len - 2);
  }
  if (len == 6 && row[4] == 'l' && row[5] >= '1' && row[5] <= '3') {
    *k = row[5] - '1';
    memcpy(moments, row, 4);
    memcpy(moments + 4, "l_moments", 10);
    return by_name(table, moments, strlen(moments));
  }
  return 0;
}

#define S_CAT(a, b) a##b
#define T double
#define MT rm_measured
#define MO rm_measured_out
#define LMT rm_extreme_l_moments
#define TOL 1e-9
#define SUITE_TABLE T64
#define S(n) S_CAT(n, _64)
#include "uncertain_suite.h"
#undef S
#undef SUITE_TABLE
#undef TOL
#undef LMT
#undef MO
#undef MT
#undef T
#define T float
#define MT rm_measured_f32
#define MO rm_measured_out_f32
#define LMT rm_extreme_l_moments_f32
#define TOL 2e-5
#define SUITE_TABLE T32
#define S(n) S_CAT(n, _32)
#include "uncertain_suite.h"
#undef S
#undef SUITE_TABLE
#undef TOL
#undef LMT
#undef MO
#undef MT
#undef T

#define SENT_V 123.5
static void edge_cases(void) {
  rm_extreme_error_detail d;
  rm_extreme_error_detail plain_d;
  rm_measured_out o;
  rm_measured_out o2;
  rm_measured_out o3;
  rm_measured a = { 1.0, 0.01 };
  rm_measured loc = { 0.0, 0.01 };
  rm_measured scale = { 1.0, 0.01 };
  rm_measured shape = { 0.1, 0.01 };
  double bad[3] = { -1.0, INFINITY, NAN };
  double v[4] = { 1.0, 0.0, 1.0, 0.1 };
  double s[4] = { 0.01, 0.01, 0.01, 0.01 };
  double plain_out;
  double grad[4];
  double grad2[4];
  double ident[16] = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 };
  rm_measured_out_f32 of = { 7.0f, 8.0f, 9 };
  int i;
  int j;
  /* A null output reports the position of out and changes nothing. */
  o.value = o.std_dev = SENT_V; o.note = 77;
  CHECK(rm_extreme_gev_pdf_u(a, loc, scale, shape, 0, &d) == 4 + 256 * 5, "null out code");
  CHECK(d.code == 4 + 256 * 5, "null out detail");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, 0, grad, &d) == 4 + 256 * 4, "null propagate out");
  CHECK(rm_extreme_gev_pdf_propagate(0, s, 0, &o, grad, &d) == 4 + 256 * 1, "null value");
  CHECK(rm_extreme_gev_pdf_propagate(v, 0, 0, &o, grad, 0) == 4 + 256 * 2, "null std_dev without detail");
  /* A bad std_dev names std_dev at its position and writes nothing. */
  for (i = 0; i < 3; i++) for (j = 0; j < 4; j++) {
    rm_measured in[4];
    int32_t r;
    in[0] = a; in[1] = loc; in[2] = scale; in[3] = shape; in[j].std_dev = bad[i];
    o.value = o.std_dev = SENT_V; o.note = 77;
    r = rm_extreme_gev_pdf_u(in[0], in[1], in[2], in[3], &o, &d);
    CHECK(r == 7 + 256 * (j + 1), "bad std_dev code %d", (int)r);
    CHECK(strcmp(d.field, "std_dev") == 0, "bad std_dev field");
    CHECK(o.value == SENT_V && o.std_dev == SENT_V && o.note == 77, "bad std_dev wrote");
    s[j] = bad[i]; grad[0] = SENT_V;
    r = rm_extreme_gev_pdf_propagate(v, s, 0, &o, grad, &d);
    CHECK(r == 7 + 256 * 2 && strcmp(d.field, "std_dev") == 0 && o.note == 77 && grad[0] == SENT_V, "bad std_dev propagate");
    s[j] = 0.01;
  }
  /* A nominal input out of range behaves like the plain call and writes nothing. */
  scale.value = -1.0; o.value = SENT_V; o.note = 77;
  CHECK(rm_extreme_gev_pdf_u(a, loc, scale, shape, &o, &d) == rm_extreme_gev_pdf(1.0, 0.0, -1.0, 0.1, &plain_out, &plain_d), "range code");
  CHECK(d.code == plain_d.code && strcmp(d.field, plain_d.field) == 0 && strcmp(d.reason, plain_d.reason) == 0, "range detail");
  CHECK(o.value == SENT_V && o.note == 77, "range wrote");
  scale.value = 1.0;
  /* Float outputs keep their sentinel too. */
  { rm_measured_f32 fa = { 1.0f, -1.0f };
    rm_measured_f32 fz = { 0.0f, 0.0f };
    rm_measured_f32 fo = { 1.0f, 0.0f };
    rm_measured_f32 fs = { 0.1f, 0.0f };
    CHECK(rm_extreme_gev_pdf_f32_u(fa, fz, fo, fs, &of, 0) == 7 + 256 * 1, "float bad std_dev");
    CHECK(of.value == 7.0f && of.std_dev == 8.0f && of.note == 9, "float sentinel"); }
  /* NULL correlation is the identity; all-exact inputs give zero std_dev; out_grad may be NULL. */
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, &o2, grad, &d) == 0, "propagate null corr");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, ident, &o3, grad2, &d) == 0, "propagate identity");
  CHECK(o2.std_dev == o3.std_dev && memcmp(grad, grad2, sizeof grad) == 0, "null equals identity");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, &o3, 0, &d) == 0 && o3.std_dev == o2.std_dev, "null out_grad");
  { double z[4] = { 0, 0, 0, 0 };
    CHECK(rm_extreme_gev_pdf_propagate(v, z, 0, &o3, grad2, &d) == 0 && o3.std_dev == 0.0, "exact gives zero");
    for (i = 0; i < 4; i++) CHECK(grad2[i] == grad[i] && grad2[i] != 0.0, "exact gradient %d", i); }
  /* Linked inputs: variance is the full correlated gradient sum. */
  { double r[16] = { 1, .5, 0, 0, .5, 1, 0, 0, 0, 0, 1, -.3, 0, 0, -.3, 1 };
    double var = 0.0;
    CHECK(rm_extreme_gev_pdf_propagate(v, s, r, &o3, grad2, &d) == 0, "correlated");
    for (i = 0; i < 4; i++) for (j = 0; j < 4; j++) var += grad2[i] * grad2[j] * r[i * 4 + j] * s[i] * s[j];
    CHECK(fabs(o3.std_dev - sqrt(var)) <= 1e-12 * sqrt(var), "correlated variance %g %g", o3.std_dev, sqrt(var));
    r[1] = 0.7; CHECK(rm_extreme_gev_pdf_propagate(v, s, r, &o3, grad2, &d) != 0 && strcmp(d.field, "correlation") == 0, "asymmetric correlation"); }
  /* Range warnings: near_limit names the input; a wholly inside interval has none. */
  { rm_measured z = { 0.0, 0.0 };
    rm_measured one = { 1.0, 0.0 };
    rm_measured near = { 0.45, 0.03 };
    rm_measured far = { 0.2, 0.01 };
    CHECK(rm_extreme_gev_variance_u(z, one, near, &o, &d) == 0 && o.note == 1 + 256 * 3 && o.std_dev > 0.0, "near limit shape note %d", o.note);
    CHECK(strcmp(rm_extreme_note_text(o.note), "near_limit: input 2") == 0, "note text");
    CHECK(rm_extreme_gev_variance_u(z, one, far, &o, &d) == 0 && o.note == 0, "no warning inside"); }
  /* A corner at the threshold: status 0, near_limit for x. A jump with one output: error, no write. */
  { rm_measured x1 = { 1.0, 0.1 };
    rm_measured t = { 1.0, 0.0 };
    rm_measured sc = { 1.0, 0.0 };
    rm_measured sh = { 0.1, 0.0 };
    o.value = SENT_V; o.note = 77;
    CHECK(rm_extreme_gpd_cdf_u(x1, t, sc, sh, &o, &d) == 0 && o.note == 1 + 256 * 1 && o.std_dev > 0.0, "corner note %d", o.note);
    o.value = SENT_V; o.std_dev = SENT_V; o.note = 77;
    CHECK(rm_extreme_gpd_pdf_u(x1, t, sc, sh, &o, &d) == 2 && o.value == SENT_V && o.note == 77 && d.reason[0] != 0, "jump error");
    CHECK(rm_extreme_gpd_pdf_u(x1, t, sc, sh, &o, 0) == 2, "jump without detail"); }
  /* Three outputs keep their order and all are written together. */
  { rm_measured_out l1;
    rm_measured_out l2;
    rm_measured_out l3;
    rm_measured z = { 0.0, 0.01 };
    rm_measured one = { 1.0, 0.01 };
    rm_measured sh = { 0.1, 0.01 };
    CHECK(rm_extreme_gev_l_moments_u(z, one, sh, &l1, &l2, &l3, &d) == 0, "l moments");
    CHECK(l1.std_dev > 0.0 && l2.std_dev > 0.0 && l3.std_dev > 0.0, "l moment deviations");
    CHECK(rm_extreme_gev_l_moments_u(z, one, sh, &l1, 0, &l3, &d) == 4 + 256 * 5, "null middle output"); }
}

int main(int argc, char **argv) {
  int a;
  int b;
  if (argc < 2) { printf("usage: uncertain <tsv>\n"); return 2; }
  a = replay_64(argv[1]); b = replay_32(argv[1]);
  printf("replayed %d f64 rows and %d f32 rows\n", a, b);
  CHECK(a > 150 && b > 150, "too few rows replayed");
  edge_cases();
  if (failures) { printf("%d failures\n", failures); return 1; }
  printf("uncertain C test passed\n");
  return 0;
}
