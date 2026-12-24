/* C99 test of the measured calls: replays tests/data/uncertain_reference.tsv through the _u and
 * _propagate forms in both precisions, then checks edge cases. Usage: uncertain <tsv path>. */
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_extreme_uncertain.h"

typedef void (*fn_t)(void);
/* kind 0: one output; 1: three L-moment outputs; 2: three gradient outputs. */
typedef struct {
  const char *name;
  int nin;
  int kind;
  fn_t u;
  fn_t p;
  fn_t plain;
} entry;

/* One parsed reference row: the entry, the output index k, then the values and the gradients. */
typedef struct {
  const entry *e;
  int k;
  double all[16];
} row_t;

static int failures = 0;

static void check_at(int cond, const char *file, int line, const char *fmt, ...) {
  va_list ap;
  if (cond) {
    return;
  }
  failures++;
  printf("FAIL %s:%d ", file, line);
  va_start(ap, fmt);
  (void)vprintf(fmt, ap);
  va_end(ap);
  printf("\n");
}
#define CHECK(cond, ...) check_at((cond) != 0, __FILE__, __LINE__, __VA_ARGS__)

static int same_bits(const void *a, const void *b, size_t n) {
  const unsigned char *x = (const unsigned char *)a;
  const unsigned char *y = (const unsigned char *)b;
  size_t i;
  for (i = 0; i < n; i++) {
    if (x[i] != y[i]) {
      return 0;
    }
  }
  return 1;
}

/* The functions of the reference file by their row name: name, input count, output kind. */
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

/* Maps a row name to its entry. */
static const entry *by_name(const entry *table, const char *name, size_t len) {
  const entry *e;
  for (e = table; e->name != 0; e++) {
    if (strlen(e->name) == len && strncmp(e->name, name, len) == 0) {
      return e;
    }
  }
  return 0;
}

/* Maps a row name to its entry; sets k to the output index of a three-output call. */
static const entry *find(const entry *table, const char *row, int *k) {
  size_t len = strlen(row);
  char moments[32];
  const entry *e = by_name(table, row, len);
  *k = 0;
  if (e != 0) {
    return e;
  }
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

/* Parses a reference line: 1 for a row, 0 for a comment or blank line, -1 for a bad row. */
static int parse_row(const entry *table, char *line, row_t *r) {
  char *tok;
  int n = 0;
  if (line[0] == '#') {
    return 0;
  }
  tok = strtok(line, "\t\n");
  if (tok == 0) {
    return 0;
  }
  r->e = find(table, tok, &r->k);
  if (r->e == 0) {
    CHECK(0, "unknown row %s", tok);
    return -1;
  }
  memset(r->all, 0, sizeof r->all);
  for (tok = strtok(0, "\t\n"); tok != 0 && n < 16; tok = strtok(0, "\t\n")) {
    r->all[n++] = strtod(tok, 0);
  }
  if (n != 2 * r->e->nin) {
    CHECK(0, "bad row length for %s", r->e->name);
    return -1;
  }
  return 1;
}

static double widen_64(double x) { return x; }
static double narrow_64(double x) { return x; }
static double widen_32(float x) { return (double)x; }
static float narrow_32(double x) { return (float)x; }

#define S_CAT(a, b) a##b
#define T double
#define MT rm_measured
#define MO rm_measured_out
#define LMT rm_extreme_l_moments
#define TOL 1e-9
#define SUITE_TABLE T64
#define WIDEN widen_64
#define NARROW narrow_64
#define S(n) S_CAT(n, _64)
#include "uncertain_suite.h"
#undef S
#undef NARROW
#undef WIDEN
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
#define WIDEN widen_32
#define NARROW narrow_32
#define S(n) S_CAT(n, _32)
#include "uncertain_suite.h"
#undef S
#undef NARROW
#undef WIDEN
#undef SUITE_TABLE
#undef TOL
#undef LMT
#undef MO
#undef MT
#undef T

#define SENT_V 123.5

/* A null output reports the position of out and changes nothing. */
static void edge_null_pointers(void) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  rm_measured a = { 1.0, 0.01 };
  rm_measured loc = { 0.0, 0.01 };
  rm_measured scale = { 1.0, 0.01 };
  rm_measured shape = { 0.1, 0.01 };
  const double v[4] = { 1.0, 0.0, 1.0, 0.1 };
  const double s[4] = { 0.01, 0.01, 0.01, 0.01 };
  double grad[4];
  memset(&d, 0, sizeof d);
  o.value = SENT_V;
  o.std_dev = SENT_V;
  o.note = 77;
  CHECK(rm_extreme_gev_pdf_u(a, loc, scale, shape, 0, &d) == 4 + 256 * 5, "null out code");
  CHECK(d.code == 4 + 256 * 5, "null out detail");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, 0, grad, &d) == 4 + 256 * 4, "null propagate out");
  CHECK(rm_extreme_gev_pdf_propagate(0, s, 0, &o, grad, &d) == 4 + 256 * 1, "null value");
  CHECK(rm_extreme_gev_pdf_propagate(v, 0, 0, &o, grad, 0) == 4 + 256 * 2, "null std_dev without detail");
  CHECK(o.value == SENT_V && o.note == 77, "null pointer wrote");
}

/* A bad std_dev names std_dev at its position and writes nothing. */
static void edge_bad_std_dev(void) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  const double bad[3] = { -1.0, INFINITY, NAN };
  const double v[4] = { 1.0, 0.0, 1.0, 0.1 };
  double grad[4] = { 0.0, 0.0, 0.0, 0.0 };
  int i;
  int j;
  memset(&d, 0, sizeof d);
  for (i = 0; i < 3; i++) {
    for (j = 0; j < 4; j++) {
      double s[4] = { 0.01, 0.01, 0.01, 0.01 };
      rm_measured in[4] = { { 1.0, 0.01 }, { 0.0, 0.01 }, { 1.0, 0.01 }, { 0.1, 0.01 } };
      int32_t r;
      in[j].std_dev = bad[i];
      o.value = SENT_V;
      o.std_dev = SENT_V;
      o.note = 77;
      r = rm_extreme_gev_pdf_u(in[0], in[1], in[2], in[3], &o, &d);
      CHECK(r == 7 + 256 * (j + 1), "bad std_dev code %d", (int)r);
      CHECK(strcmp(d.field, "std_dev") == 0, "bad std_dev field");
      CHECK(o.value == SENT_V && o.std_dev == SENT_V && o.note == 77, "bad std_dev wrote");
      s[j] = bad[i];
      grad[0] = SENT_V;
      r = rm_extreme_gev_pdf_propagate(v, s, 0, &o, grad, &d);
      CHECK(r == 7 + 256 * 2 && strcmp(d.field, "std_dev") == 0 && o.note == 77 && grad[0] == SENT_V, "bad std_dev propagate");
    }
  }
}

/* A nominal input out of range behaves like the plain call and writes nothing; float keeps its sentinel. */
static void edge_range_and_float(void) {
  rm_extreme_error_detail d;
  rm_extreme_error_detail plain_d;
  rm_measured_out o;
  rm_measured_out_f32 of = { 7.0f, 8.0f, 9 };
  rm_measured a = { 1.0, 0.01 };
  rm_measured loc = { 0.0, 0.01 };
  rm_measured scale = { -1.0, 0.01 };
  rm_measured shape = { 0.1, 0.01 };
  rm_measured_f32 fa = { 1.0f, -1.0f };
  rm_measured_f32 fz = { 0.0f, 0.0f };
  rm_measured_f32 fo = { 1.0f, 0.0f };
  rm_measured_f32 fs = { 0.1f, 0.0f };
  double plain_out = 0.0;
  memset(&d, 0, sizeof d);
  memset(&plain_d, 0, sizeof plain_d);
  o.value = SENT_V;
  o.std_dev = SENT_V;
  o.note = 77;
  CHECK(rm_extreme_gev_pdf_u(a, loc, scale, shape, &o, &d) == rm_extreme_gev_pdf(1.0, 0.0, -1.0, 0.1, &plain_out, &plain_d), "range code");
  CHECK(d.code == plain_d.code && strcmp(d.field, plain_d.field) == 0 && strcmp(d.reason, plain_d.reason) == 0, "range detail");
  CHECK(o.value == SENT_V && o.note == 77, "range wrote");
  CHECK(rm_extreme_gev_pdf_f32_u(fa, fz, fo, fs, &of, 0) == 7 + 256 * 1, "float bad std_dev");
  CHECK(of.value == 7.0f && of.std_dev == 8.0f && of.note == 9, "float sentinel");
}

/* NULL correlation is the identity; all-exact inputs give zero std_dev; out_grad may be NULL. */
static void edge_propagate_exact(void) {
  rm_extreme_error_detail d;
  rm_measured_out o2;
  rm_measured_out o3;
  const double v[4] = { 1.0, 0.0, 1.0, 0.1 };
  const double s[4] = { 0.01, 0.01, 0.01, 0.01 };
  const double z[4] = { 0.0, 0.0, 0.0, 0.0 };
  double grad[4] = { 0.0, 0.0, 0.0, 0.0 };
  double grad2[4] = { 0.0, 0.0, 0.0, 0.0 };
  const double ident[16] = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 };
  int i;
  memset(&d, 0, sizeof d);
  memset(&o2, 0, sizeof o2);
  memset(&o3, 0, sizeof o3);
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, &o2, grad, &d) == 0, "propagate null corr");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, ident, &o3, grad2, &d) == 0, "propagate identity");
  CHECK(o2.std_dev == o3.std_dev && same_bits(grad, grad2, sizeof grad), "null equals identity");
  CHECK(rm_extreme_gev_pdf_propagate(v, s, 0, &o3, 0, &d) == 0 && o3.std_dev == o2.std_dev, "null out_grad");
  CHECK(rm_extreme_gev_pdf_propagate(v, z, 0, &o3, grad2, &d) == 0 && o3.std_dev == 0.0, "exact gives zero");
  for (i = 0; i < 4; i++) {
    CHECK(grad2[i] == grad[i] && grad2[i] != 0.0, "exact gradient %d", i);
  }
}

/* Linked inputs: variance is the full correlated gradient sum. */
static void edge_correlated(void) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  const double v[4] = { 1.0, 0.0, 1.0, 0.1 };
  const double s[4] = { 0.01, 0.01, 0.01, 0.01 };
  double r[16] = { 1, .5, 0, 0, .5, 1, 0, 0, 0, 0, 1, -.3, 0, 0, -.3, 1 };
  double grad[4] = { 0.0, 0.0, 0.0, 0.0 };
  double var = 0.0;
  int i;
  int j;
  memset(&d, 0, sizeof d);
  memset(&o, 0, sizeof o);
  CHECK(rm_extreme_gev_pdf_propagate(v, s, r, &o, grad, &d) == 0, "correlated");
  for (i = 0; i < 4; i++) {
    for (j = 0; j < 4; j++) {
      var += grad[i] * grad[j] * r[i * 4 + j] * s[i] * s[j];
    }
  }
  CHECK(fabs(o.std_dev - sqrt(var)) <= 1e-12 * sqrt(var), "correlated variance %g %g", o.std_dev, sqrt(var));
  r[1] = 0.7;
  CHECK(rm_extreme_gev_pdf_propagate(v, s, r, &o, grad, &d) != 0 && strcmp(d.field, "correlation") == 0, "asymmetric correlation");
}

/* Range warnings: near_limit names the input; a wholly inside interval has none. */
static void edge_range_warning(void) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  rm_measured z = { 0.0, 0.0 };
  rm_measured one = { 1.0, 0.0 };
  rm_measured near_in = { 0.45, 0.03 };
  rm_measured far_in = { 0.2, 0.01 };
  memset(&d, 0, sizeof d);
  memset(&o, 0, sizeof o);
  CHECK(rm_extreme_gev_variance_u(z, one, near_in, &o, &d) == 0 && o.note == 1 + 256 * 3 && o.std_dev > 0.0, "near limit shape note %d", o.note);
  CHECK(strcmp(rm_extreme_note_text(o.note), "near_limit: input 2") == 0, "note text");
  CHECK(rm_extreme_gev_variance_u(z, one, far_in, &o, &d) == 0 && o.note == 0, "no warning inside");
}

/* A corner at the threshold: status 0, near_limit for x. A jump with one output: error, no write. */
static void edge_corner_and_jump(void) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  rm_measured x1 = { 1.0, 0.1 };
  rm_measured t = { 1.0, 0.0 };
  rm_measured sc = { 1.0, 0.0 };
  rm_measured sh = { 0.1, 0.0 };
  memset(&d, 0, sizeof d);
  memset(&o, 0, sizeof o);
  o.value = SENT_V;
  o.note = 77;
  CHECK(rm_extreme_gpd_cdf_u(x1, t, sc, sh, &o, &d) == 0 && o.note == 1 + 256 * 1 && o.std_dev > 0.0, "corner note %d", o.note);
  o.value = SENT_V;
  o.std_dev = SENT_V;
  o.note = 77;
  CHECK(rm_extreme_gpd_pdf_u(x1, t, sc, sh, &o, &d) == 2 && o.value == SENT_V && o.note == 77 && d.reason[0] != 0, "jump error");
  CHECK(rm_extreme_gpd_pdf_u(x1, t, sc, sh, &o, 0) == 2, "jump without detail");
}

/* Three outputs keep their order and all are written together. */
static void edge_three_outputs(void) {
  rm_extreme_error_detail d;
  rm_measured_out l1;
  rm_measured_out l2;
  rm_measured_out l3;
  rm_measured z = { 0.0, 0.01 };
  rm_measured one = { 1.0, 0.01 };
  rm_measured sh = { 0.1, 0.01 };
  memset(&d, 0, sizeof d);
  memset(&l1, 0, sizeof l1);
  memset(&l2, 0, sizeof l2);
  memset(&l3, 0, sizeof l3);
  CHECK(rm_extreme_gev_l_moments_u(z, one, sh, &l1, &l2, &l3, &d) == 0, "l moments");
  CHECK(l1.std_dev > 0.0 && l2.std_dev > 0.0 && l3.std_dev > 0.0, "l moment deviations");
  CHECK(rm_extreme_gev_l_moments_u(z, one, sh, &l1, 0, &l3, &d) == 4 + 256 * 5, "null middle output");
}

static void edge_cases(void) {
  edge_null_pointers();
  edge_bad_std_dev();
  edge_range_and_float();
  edge_propagate_exact();
  edge_correlated();
  edge_range_warning();
  edge_corner_and_jump();
  edge_three_outputs();
}

int main(int argc, char **argv) {
  int a;
  int b;
  if (argc < 2) {
    printf("usage: uncertain <tsv>\n");
    return 2;
  }
  a = replay_64(argv[1]);
  b = replay_32(argv[1]);
  printf("replayed %d f64 rows and %d f32 rows\n", a, b);
  CHECK(a > 150 && b > 150, "too few rows replayed");
  edge_cases();
  if (failures != 0) {
    printf("%d failures\n", failures);
    return 1;
  }
  printf("uncertain C test passed\n");
  return 0;
}
