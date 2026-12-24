/* C99 four-thread test: distinct valid, warning, error and propagation cases run at the same time
 * and must match their serial results bit for bit. Needs POSIX threads. */
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_extreme_uncertain.h"

#define ROUNDS 2000
#define SENT 1234.5

typedef struct {
  int id;
  int32_t status;
  rm_measured_out out;
  double grad[4];
  char field[32];
  char reason[128];
  int bad;
} job;

static void run_once(job *j) {
  rm_extreme_error_detail d;
  rm_measured_out o;
  rm_measured z = { 0.0, 0.0 };
  rm_measured one = { 1.0, 0.0 };
  memset(&d, 0, sizeof d);
  memset(&o, 0, sizeof o);
  memset(j->grad, 0, sizeof j->grad);
  o.value = SENT;
  o.std_dev = SENT;
  o.note = 77;
  if (j->id == 0) {
    rm_measured x = { 1.2, 0.05 };
    rm_measured sc = { 1.5, 0.02 };
    rm_measured sh = { 0.2, 0.01 };
    j->status = rm_extreme_gev_cdf_u(x, z, sc, sh, &o, &d);
  } else if (j->id == 1) {
    rm_measured sh = { 0.45, 0.03 };
    j->status = rm_extreme_gev_variance_u(z, one, sh, &o, &d);
  } else if (j->id == 2) {
    rm_measured x = { 1.0, 0.1 };
    rm_measured t = { 1.0, 0.0 };
    rm_measured sh = { 0.1, 0.0 };
    j->status = rm_extreme_gpd_pdf_u(x, t, one, sh, &o, &d);
  } else {
    const double v[4] = { 1.2, 0.5, 1.5, -0.3 };
    const double s[4] = { 0.05, 0.02, 0.03, 0.01 };
    j->status = rm_extreme_gev_pdf_propagate(v, s, NULL, &o, j->grad, &d);
  }
  j->out = o;
  memcpy(j->field, d.field, sizeof j->field);
  memcpy(j->reason, d.reason, sizeof j->reason);
}

static int same(const job *a, const job *b) {
  return a->status == b->status && a->out.value == b->out.value && a->out.std_dev == b->out.std_dev && a->out.note == b->out.note &&
         a->grad[0] == b->grad[0] && a->grad[1] == b->grad[1] && a->grad[2] == b->grad[2] &&
         a->grad[3] == b->grad[3] && strcmp(a->field, b->field) == 0 &&
         strcmp(a->reason, b->reason) == 0;
}

static void *worker(void *arg) {
  job *j = (job *)arg;
  job want = *j;
  int i;
  for (i = 0; i < ROUNDS; i++) {
    run_once(j);
    if (!same(j, &want)) {
      j->bad++;
    }
    if (rm_extreme_note_text(j->out.note) == NULL) {
      j->bad++;
    }
  }
  return NULL;
}

int main(void) {
  job jobs[4];
  job serial[4];
  pthread_t th[4];
  int i;
  int failed = 0;
  memset(jobs, 0, sizeof jobs);
  for (i = 0; i < 4; i++) {
    jobs[i].id = i;
    run_once(&jobs[i]);
    serial[i] = jobs[i];
  }
  failed += (serial[0].status != 0 || serial[0].out.note != 0 || !(serial[0].out.std_dev > 0.0));
  failed += (serial[1].status != 0 || serial[1].out.note != 1 + 256 * 3);
  failed += (serial[2].status == 0 || serial[2].out.value != SENT || serial[2].out.std_dev != SENT || serial[2].out.note != 77);
  failed += (serial[3].status != 0 || serial[3].grad[0] == 0.0);
  for (i = 0; i < 4; i++) {
    jobs[i].bad = 0;
    if (pthread_create(&th[i], NULL, worker, &jobs[i]) != 0) {
      return 2;
    }
  }
  for (i = 0; i < 4; i++) {
    pthread_join(th[i], NULL);
    failed += (jobs[i].bad != 0 || !same(&jobs[i], &serial[i]));
  }
  if (failed) {
    printf("threads test failed: %d\n", failed);
    return 1;
  }
  printf("threads test passed\n");
  return 0;
}
