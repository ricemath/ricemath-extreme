/* The .Call entry points of the package. The wrappers are in calls.inc. */
#include "calls.inc"

static SEXP text(const char *s) { return Rf_ScalarString(Rf_mkChar(s ? s : "")); }

/* .Call(rm_call, id, width, args): returns list(status, field, reason, kind, values). */
SEXP rm_call(SEXP id, SEXP width, SEXP args) {
  if (TYPEOF(id) != INTSXP || LENGTH(id) != 1 || TYPEOF(width) != INTSXP || LENGTH(width) != 1 ||
      TYPEOF(args) != REALSXP) {
    Rf_error("bad call arguments");
  }
  int k = INTEGER(id)[0];
  if (k < 0 || k >= RM_COUNT) Rf_error("unknown function number");
  wfn f = INTEGER(width)[0] == 32 ? table[k].f32 : table[k].f64;
  rm_extreme_error_detail d;
  memset(&d, 0, sizeof d);
  double o[16];
  size_t no = 0;
  int st = f(REAL(args), (size_t)XLENGTH(args), o, &no, &d);
  if (st == -1) Rf_error("wrong number of arguments");
  if (st == -2) Rf_error("a count argument must be a whole number, zero or more");
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
  int code = st != 0 && d.code != 0 ? d.code : st;
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(code));
  char field[33];
  memcpy(field, d.field, 32);
  field[32] = 0;
  char reason[129];
  memcpy(reason, d.reason, 128);
  reason[128] = 0;
  SET_VECTOR_ELT(out, 1, text(field));
  SET_VECTOR_ELT(out, 2, text(reason));
  SET_VECTOR_ELT(out, 3, text(code ? rm_extreme_error_kind_name(code) : "ok"));
  SEXP v = PROTECT(Rf_allocVector(REALSXP, st == 0 ? (R_xlen_t)no : 0));
  for (size_t j = 0; st == 0 && j < no; j++) REAL(v)[j] = o[j];
  SET_VECTOR_ELT(out, 4, v);
  UNPROTECT(2);
  return out;
}

SEXP rm_version(void) { return text(rm_extreme_version()); }

SEXP rm_names(void) {
  SEXP v = PROTECT(Rf_allocVector(STRSXP, RM_COUNT));
  for (int j = 0; j < RM_COUNT; j++) SET_STRING_ELT(v, j, Rf_mkChar(table[j].name));
  UNPROTECT(1);
  return v;
}
