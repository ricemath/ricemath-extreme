/* Body of the replay suite, included once per precision by uncertain.c. The including file defines
 * T, MT, MO, LMT, TOL, SUITE_TABLE and S(). */
static int S(plain_value)(const entry *e, const T *v, T *out) {
  rm_extreme_error_detail d;
  int32_t r;
  if (e->kind == 1) {
    LMT s;
    memset(&s, 0, sizeof s);
    r = ((int32_t (*)(T, T, T, LMT *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], &s, &d);
    out[0] = s.l1; out[1] = s.l2; out[2] = s.l3; return r; }
  if (e->kind == 2) {
    if (e->nin == 4) r = ((int32_t (*)(T, T, T, T, T *, T *, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], out, out + 1, out + 2, &d);
    else r = ((int32_t (*)(T, T, T, T, T, T *, T *, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], v[4], out, out + 1, out + 2, &d);
    return r; }
  switch (e->nin) {
    case 1: return ((int32_t (*)(T, T *, rm_extreme_error_detail *))e->plain)(v[0], out, &d);
    case 3: return ((int32_t (*)(T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], out, &d);
    case 4: return ((int32_t (*)(T, T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], out, &d);
    default: return ((int32_t (*)(T, T, T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], v[4], out, &d); }
}
/* Calls the _u form with the measured inputs; outputs go to o[0..nout). */
static int32_t S(call_u)(const entry *e, const MT *m, MO *o, rm_extreme_error_detail *d) {
  typedef int32_t (*f4)(MT, MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *);
  typedef int32_t (*f5)(MT, MT, MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *);
  if (e->kind == 0) switch (e->nin) {
    case 1: return ((int32_t (*)(MT, MO *, rm_extreme_error_detail *))e->u)(m[0], o, d);
    case 3: return ((int32_t (*)(MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], o, d);
    case 4: return ((int32_t (*)(MT, MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], o, d);
    default: return ((int32_t (*)(MT, MT, MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], m[4], o, d); }
  if (e->nin == 3) return ((int32_t (*)(MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], o, o + 1, o + 2, d);
  if (e->nin == 4) return ((f4)e->u)(m[0], m[1], m[2], m[3], o, o + 1, o + 2, d);
  return ((f5)e->u)(m[0], m[1], m[2], m[3], m[4], o, o + 1, o + 2, d);
}
static int32_t S(call_p)(const entry *e, const T *v, const T *s, const double *corr, MO *o, T *grad, rm_extreme_error_detail *d) {
  if (e->kind == 0) return ((int32_t (*)(const T *, const T *, const double *, MO *, T *, rm_extreme_error_detail *))e->p)(v, s, corr, o, grad, d);
  return ((int32_t (*)(const T *, const T *, const double *, MO *, MO *, MO *, T *, rm_extreme_error_detail *))e->p)(v, s, corr, o, o + 1, o + 2, grad, d);
}
static int S(replay)(const char *path) {
  FILE *f = fopen(path, "r");
  char line[1024];
  int rows = 0;
  if (!f) { printf("cannot open %s\n", path); return -1; }
  while (fgets(line, sizeof line, f)) {
    char *tok;
    double all[16] = { 0 };
    int n = 0;
    int k;
    int nout;
    int i;
    const entry *e;
    T v[5] = { 0 };
    T want[5] = { 0 };
    T got[15] = { 0 };
    T plain[3] = { 0 };
    T sd[5] = { 0 };
    MT m[5];
    MO ou[3];
    MO op[3];
    rm_extreme_error_detail d;
    double var = 0.0;
    memset(m, 0, sizeof m); memset(ou, 0, sizeof ou); memset(op, 0, sizeof op); memset(&d, 0, sizeof d);
    if (line[0] == '#') continue;
    tok = strtok(line, "\t\n"); if (!tok) continue;
    e = find(SUITE_TABLE, tok, &k);
    if (!e) { CHECK(0, "unknown row %s", tok); continue; }
    while ((tok = strtok(0, "\t\n")) != 0 && n < 16) all[n++] = strtod(tok, 0);
    if (n != 2 * e->nin) { CHECK(0, "bad row length for %s", e->name); continue; }
    for (i = 0; i < e->nin; i++) { v[i] = (T)all[i]; want[i] = (T)all[e->nin + i]; sd[i] = (T)(0.001 * (1.0 + fabs(all[i]))); m[i].value = v[i]; m[i].std_dev = sd[i]; }
    nout = e->kind == 0 ? 1 : 3;
    if (S(plain_value)(e, v, plain) != 0) { CHECK(0, "plain call failed for %s", e->name); continue; }
    CHECK(S(call_u)(e, m, ou, &d) == 0, "u status %s", e->name);
    CHECK(S(call_p)(e, v, sd, 0, op, got, &d) == 0, "propagate status %s", e->name);
    CHECK(memcmp(&ou[k].value, &plain[e->kind == 0 ? 0 : k], sizeof(T)) == 0, "u value bits %s", e->name);
    CHECK(memcmp(&op[k].value, &plain[e->kind == 0 ? 0 : k], sizeof(T)) == 0, "propagate value bits %s", e->name);
    if (ou[k].note == 2 || op[k].note == 2) continue;
    for (i = 0; i < e->nin; i++) {
      double g = (double)got[k * e->nin * (e->kind != 0) + i], w = (double)want[i];
      CHECK(fabs(g - w) <= TOL * (fabs(w) > 1e-6 ? fabs(w) : 1e-6) + 1e-6 * TOL, "%s gradient %d got %g want %g", e->name, i, g, w);
      var += w * w * (double)sd[i] * (double)sd[i]; }
    if ((ou[k].note & 255) == 0 && (op[k].note & 255) == 0) {
      double sdv = sqrt(var);
      CHECK(fabs((double)op[k].std_dev - sdv) <= 10 * TOL * sdv + 1e-30, "%s std_dev %g want %g", e->name, (double)op[k].std_dev, sdv);
      CHECK(memcmp(&ou[k].std_dev, &op[k].std_dev, sizeof(T)) == 0, "u and propagate std_dev %s", e->name);
      rows++; }
    (void)nout;
  }
  fclose(f); return rows;
}
