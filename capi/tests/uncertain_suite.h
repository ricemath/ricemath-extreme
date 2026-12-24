/* Replay suite for one precision, included twice by uncertain.c. The including file defines T, MT, MO,
 * LMT, TOL, SUITE_TABLE, S(), WIDEN() and NARROW() before each inclusion. */

typedef struct {
  T v[5];
  T want[5];
  T sd[5];
  T plain[3];
  T got[15];
  MT m[5];
  MO ou[3];
  MO op[3];
} S(cs);

static int32_t S(plain_lmoments)(const entry *e, const T *v, T *out) {
  rm_extreme_error_detail d;
  LMT s;
  int32_t r;
  memset(&d, 0, sizeof d);
  memset(&s, 0, sizeof s);
  r = ((int32_t(*)(T, T, T, LMT *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], &s, &d);
  out[0] = s.l1;
  out[1] = s.l2;
  out[2] = s.l3;
  return r;
}

static int32_t S(plain_grad)(const entry *e, const T *v, T *out) {
  rm_extreme_error_detail d;
  memset(&d, 0, sizeof d);
  if (e->nin == 4) {
    return ((int32_t(*)(T, T, T, T, T *, T *, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], out, out + 1, out + 2, &d);
  }
  return ((int32_t(*)(T, T, T, T, T, T *, T *, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], v[4], out, out + 1, out + 2, &d);
}

static int32_t S(plain_scalar)(const entry *e, const T *v, T *out) {
  rm_extreme_error_detail d;
  memset(&d, 0, sizeof d);
  switch (e->nin) {
    case 1: return ((int32_t(*)(T, T *, rm_extreme_error_detail *))e->plain)(v[0], out, &d);
    case 3: return ((int32_t(*)(T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], out, &d);
    case 4: return ((int32_t(*)(T, T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], out, &d);
    default: return ((int32_t(*)(T, T, T, T, T, T *, rm_extreme_error_detail *))e->plain)(v[0], v[1], v[2], v[3], v[4], out, &d);
  }
}

static int32_t S(plain_value)(const entry *e, const T *v, T *out) {
  if (e->kind == 1) {
    return S(plain_lmoments)(e, v, out);
  }
  if (e->kind == 2) {
    return S(plain_grad)(e, v, out);
  }
  return S(plain_scalar)(e, v, out);
}

/* Calls the _u form of a one-output function with the measured inputs. */
static int32_t S(call_u_scalar)(const entry *e, const MT *m, MO *o, rm_extreme_error_detail *d) {
  switch (e->nin) {
    case 1: return ((int32_t(*)(MT, MO *, rm_extreme_error_detail *))e->u)(m[0], o, d);
    case 3: return ((int32_t(*)(MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], o, d);
    case 4: return ((int32_t(*)(MT, MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], o, d);
    default: return ((int32_t(*)(MT, MT, MT, MT, MT, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], m[4], o, d);
  }
}

/* Calls the _u form of a three-output function; the outputs go to o[0..3). */
static int32_t S(call_u_triple)(const entry *e, const MT *m, MO *o, rm_extreme_error_detail *d) {
  if (e->nin == 3) {
    return ((int32_t(*)(MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], o, o + 1, o + 2, d);
  }
  if (e->nin == 4) {
    return ((int32_t(*)(MT, MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], o, o + 1, o + 2, d);
  }
  return ((int32_t(*)(MT, MT, MT, MT, MT, MO *, MO *, MO *, rm_extreme_error_detail *))e->u)(m[0], m[1], m[2], m[3], m[4], o, o + 1, o + 2, d);
}

static int32_t S(call_u)(const entry *e, const MT *m, MO *o, rm_extreme_error_detail *d) {
  if (e->kind == 0) {
    return S(call_u_scalar)(e, m, o, d);
  }
  return S(call_u_triple)(e, m, o, d);
}

static int32_t S(call_p)(const entry *e, const T *v, const T *s, MO *o, T *grad, rm_extreme_error_detail *d) {
  if (e->kind == 0) {
    return ((int32_t(*)(const T *, const T *, const double *, MO *, T *, rm_extreme_error_detail *))e->p)(v, s, 0, o, grad, d);
  }
  return ((int32_t(*)(const T *, const T *, const double *, MO *, MO *, MO *, T *, rm_extreme_error_detail *))e->p)(v, s, 0, o, o + 1, o + 2, grad, d);
}

static void S(load)(const row_t *r, S(cs) *c) {
  int i;
  memset(c, 0, sizeof *c);
  for (i = 0; i < r->e->nin; i++) {
    c->v[i] = NARROW(r->all[i]);
    c->want[i] = NARROW(r->all[r->e->nin + i]);
    c->sd[i] = NARROW(0.001 * (1.0 + fabs(r->all[i])));
    c->m[i].value = c->v[i];
    c->m[i].std_dev = c->sd[i];
  }
}

/* Checks the returned gradient against the reference; returns the reference variance. */
static double S(check_gradient)(const row_t *r, const S(cs) *c) {
  double var = 0.0;
  int i;
  for (i = 0; i < r->e->nin; i++) {
    double g = WIDEN(c->got[r->k * r->e->nin * (r->e->kind != 0) + i]);
    double w = WIDEN(c->want[i]);
    double s = WIDEN(c->sd[i]);
    double floor_w = fabs(w) > 1e-6 ? fabs(w) : 1e-6;
    CHECK(fabs(g - w) <= TOL * floor_w + 1e-6 * TOL, "%s gradient %d got %g want %g", r->e->name, i, g, w);
    var += w * w * s * s;
  }
  return var;
}

/* Replays one reference row; returns 1 when its deviation was compared. */
static int S(replay_row)(const row_t *r) {
  S(cs) c;
  rm_extreme_error_detail d;
  const entry *e = r->e;
  int k = r->k;
  int pi = e->kind == 0 ? 0 : k;
  double sdv;
  memset(&d, 0, sizeof d);
  S(load)(r, &c);
  if (S(plain_value)(e, c.v, c.plain) != 0) {
    CHECK(0, "plain call failed for %s", e->name);
    return 0;
  }
  CHECK(S(call_u)(e, c.m, c.ou, &d) == 0, "u status %s", e->name);
  CHECK(S(call_p)(e, c.v, c.sd, c.op, c.got, &d) == 0, "propagate status %s", e->name);
  CHECK(same_bits(&c.ou[k].value, &c.plain[pi], sizeof(T)), "u value bits %s", e->name);
  CHECK(same_bits(&c.op[k].value, &c.plain[pi], sizeof(T)), "propagate value bits %s", e->name);
  if (c.ou[k].note == 2 || c.op[k].note == 2) {
    return 0;
  }
  sdv = sqrt(S(check_gradient)(r, &c));
  if ((c.ou[k].note & 255) != 0 || (c.op[k].note & 255) != 0) {
    return 0;
  }
  CHECK(fabs(WIDEN(c.op[k].std_dev) - sdv) <= 10 * TOL * sdv + 1e-30, "%s std_dev %g want %g", e->name, WIDEN(c.op[k].std_dev), sdv);
  CHECK(same_bits(&c.ou[k].std_dev, &c.op[k].std_dev, sizeof(T)), "u and propagate std_dev %s", e->name);
  return 1;
}

static int S(replay)(const char *path) {
  FILE *f = fopen(path, "r");
  char line[1024];
  int rows = 0;
  row_t r;
  if (f == 0) {
    printf("cannot open %s\n", path);
    return -1;
  }
  while (fgets(line, sizeof line, f) != 0) {
    if (parse_row(SUITE_TABLE, line, &r) > 0) {
      rows += S(replay_row)(&r);
    }
  }
  fclose(f);
  return rows;
}
