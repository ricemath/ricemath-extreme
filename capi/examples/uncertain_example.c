#include <inttypes.h>
#include <stdio.h>
#include "ricemath_extreme_uncertain.h"

int main(void)
{
    const rm_measured p = { 0.99, 0.0 };
    const rm_measured loc = { 10.0, 0.5 };
    const rm_measured scale = { 2.0, 0.1 };
    const rm_measured shape = { 0.1, 0.02 };
    const double value[4] = { 0.99, 10.0, 2.0, 0.1 };
    const double sd[4] = { 0.0, 0.5, 0.1, 0.02 };
    double plain;
    double grad[4];
    rm_measured_out measured;
    rm_measured_out linked;
    rm_extreme_error_detail detail;
    int32_t code;

    code = rm_extreme_gev_quantile(0.99, 10.0, 2.0, 0.1, &plain, NULL);
    if (code != 0) {
        return 1;
    }
    printf("plain: %.6f\n", plain);
    code = rm_extreme_gev_quantile_u(p, loc, scale, shape, &measured, &detail);
    if (code != 0) {
        return 1;
    }
    printf("measured: %.6f +- %.6f\n", measured.value, measured.std_dev);
    printf("note: %" PRId32 " (%s)\n", measured.note, rm_extreme_note_text(measured.note));
    if (measured.note != 0) {
        printf("check the note before you use the result\n");
    }
    code = rm_extreme_gev_quantile_propagate(value, sd, NULL, &linked, grad, &detail);
    if (code != 0) {
        return 1;
    }
    printf("propagate: %.6f +- %.6f\n", linked.value, linked.std_dev);
    printf("gradient: %.6f %.6f %.6f %.6f\n", grad[0], grad[1], grad[2], grad[3]);
    code = rm_extreme_gev_quantile_u(p, loc, scale, (rm_measured){ 0.1, -1.0 }, &measured, &detail);
    printf("bad std_dev: kind=%" PRId32 " field=%s\n", rm_extreme_error_kind(code), detail.field);
    return 0;
}
