/* Uncertain-input entry point of the package: calls the C _propagate functions. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include <stdint.h>
#include "ricemath_extreme_uncertain.h"

typedef int32_t (*p1d)(const double *, const double *, const double *, rm_measured_out *, double *, rm_extreme_error_detail *);
typedef int32_t (*p3d)(const double *, const double *, const double *, rm_measured_out *, rm_measured_out *, rm_measured_out *, double *, rm_extreme_error_detail *);
typedef int32_t (*p1f)(const float *, const float *, const double *, rm_measured_out_f32 *, float *, rm_extreme_error_detail *);
typedef int32_t (*p3f)(const float *, const float *, const double *, rm_measured_out_f32 *, rm_measured_out_f32 *, rm_measured_out_f32 *, float *, rm_extreme_error_detail *);

typedef struct { const char *name; int nout; void *f64; void *f32; } prop_entry;

#define P(n, k) {#n, k, (void *)rm_extreme_##n##_propagate, (void *)rm_extreme_##n##_f32_propagate},
static const prop_entry ptable[] = {
  P(gev_pdf, 1)
  P(gev_ln_pdf, 1)
  P(gev_cdf, 1)
  P(gev_sf, 1)
  P(gev_quantile, 1)
  P(gpd_pdf, 1)
  P(gpd_ln_pdf, 1)
  P(gpd_cdf, 1)
  P(gpd_sf, 1)
  P(gpd_quantile, 1)
  P(gev_mean, 1)
  P(gev_variance, 1)
  P(gpd_mean, 1)
  P(gpd_variance, 1)
  P(gev_l_kurtosis, 1)
  P(gpd_l_kurtosis, 1)
  P(gev_return_level, 1)
  P(gpd_return_level, 1)
  P(gev_return_period, 1)
  P(gpd_return_period, 1)
  P(gpd_mean_excess, 1)
  P(gev_l_moments, 3)
  P(gpd_l_moments, 3)
  P(gev_return_level_gradient, 3)
  P(gpd_return_level_gradient, 3)
};
#undef P

static SEXP text(const char *s) { return Rf_ScalarString(Rf_mkChar(s ? s : "")); }

/* .Call(rm_propagate, name, width, values, std_devs, correlation or NULL):
   list(status, field, reason, kind, value, std_dev, note, gradient, note_text). */
SEXP rm_propagate(SEXP name, SEXP width, SEXP values, SEXP sds, SEXP corr) {
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(width) != INTSXP || LENGTH(width) != 1 ||
      TYPEOF(values) != REALSXP || TYPEOF(sds) != REALSXP || XLENGTH(values) != XLENGTH(sds)) {
    Rf_error("bad call arguments");
  }
  const char *nm = CHAR(STRING_ELT(name, 0));
  const prop_entry *e = NULL;
  for (size_t j = 0; j < sizeof ptable / sizeof ptable[0]; j++)
    if (strcmp(ptable[j].name, nm) == 0) e = &ptable[j];
  if (!e) Rf_error("no uncertain path for this function");
  int n = (int)XLENGTH(values);
  const double *cp = NULL;
  if (corr != R_NilValue) {
    if (TYPEOF(corr) != REALSXP || XLENGTH(corr) != (R_xlen_t)n * n) Rf_error("bad correlation matrix");
    cp = REAL(corr);
  }
  int single = INTEGER(width)[0] == 32;
  int k = e->nout;
  rm_extreme_error_detail d;
  memset(&d, 0, sizeof d);
  rm_measured_out o[3];
  rm_measured_out_f32 of[3];
  double g[15];
  float gf[15];
  double v[5], s[5];
  float vf[5], sf[5];
  memset(o, 0, sizeof o);
  memset(of, 0, sizeof of);
  memset(g, 0, sizeof g);
  memset(gf, 0, sizeof gf);
  if (n < 1 || n > 5) Rf_error("wrong number of arguments");
  for (int j = 0; j < n; j++) {
    v[j] = REAL(values)[j];
    s[j] = REAL(sds)[j];
    vf[j] = (float)v[j];
    sf[j] = (float)s[j];
  }
  int st;
  if (!single)
    st = k == 1 ? ((p1d)e->f64)(v, s, cp, o, g, &d) : ((p3d)e->f64)(v, s, cp, o, o + 1, o + 2, g, &d);
  else
    st = k == 1 ? ((p1f)e->f32)(vf, sf, cp, of, gf, &d) : ((p3f)e->f32)(vf, sf, cp, of, of + 1, of + 2, gf, &d);
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 9));
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(st));
  char field[33], reason[129];
  memcpy(field, d.field, 32);
  field[32] = 0;
  memcpy(reason, d.reason, 128);
  reason[128] = 0;
  SET_VECTOR_ELT(out, 1, text(field));
  SET_VECTOR_ELT(out, 2, text(reason));
  SET_VECTOR_ELT(out, 3, text(st ? ((st & 255) == RM_EXTREME_INVALID_STD_DEV ? "invalid_std_dev" : rm_extreme_error_kind_name(st)) : "ok"));
  SEXP rv = PROTECT(Rf_allocVector(REALSXP, k));
  SEXP rs = PROTECT(Rf_allocVector(REALSXP, k));
  SEXP rn = PROTECT(Rf_allocVector(INTSXP, k));
  SEXP rg = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)k * n));
  SEXP rt = PROTECT(Rf_allocVector(STRSXP, k));
  for (int j = 0; j < k; j++) {
    REAL(rv)[j] = single ? (double)of[j].value : o[j].value;
    REAL(rs)[j] = single ? (double)of[j].std_dev : o[j].std_dev;
    int note = single ? of[j].note : o[j].note;
    INTEGER(rn)[j] = note;
    SET_STRING_ELT(rt, j, Rf_mkChar(note ? rm_extreme_note_text(note) : ""));
  }
  for (int j = 0; j < k * n; j++) REAL(rg)[j] = single ? (double)gf[j] : g[j];
  SET_VECTOR_ELT(out, 4, rv);
  SET_VECTOR_ELT(out, 5, rs);
  SET_VECTOR_ELT(out, 6, rn);
  SET_VECTOR_ELT(out, 7, rg);
  SET_VECTOR_ELT(out, 8, rt);
  UNPROTECT(6);
  return out;
}
