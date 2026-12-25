/* Given the reference table, the XLL _U functions give the std_dev of the table gradients. */
#include <stddef.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
typedef XLOPER12 *(__stdcall *U1)(double, double);
typedef XLOPER12 *(__stdcall *U3)(double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *U4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *U5)(double, double, double, double, double, double, double, double, double, double);
static const char *const moments[] = {"l1", "l2", "l3"};
/* Map a table name to the exported symbol and the result row. */
static int target(const char *name, char *symbol, size_t capacity, size_t *row) {
    char kind[8] = "";
    *row = 0;
    if (strlen(name) > 40) { return 1; }
    if (strncmp(name, "gev_l", 5) == 0 || strncmp(name, "gpd_l", 5) == 0) {
        for (size_t i = 0; i < 3; ++i) {
            if (strcmp(name + 4, moments[i]) == 0) { (void)snprintf(kind, sizeof kind, "%.3s", name); (void)snprintf(symbol, capacity, "xll_%s_l_moments_u", kind); *row = i; return 0; }
        }
    }
    const char *tail = strstr(name, "_return_level_gradient_");
    if (tail != NULL) {
        (void)snprintf(symbol, capacity, "xll_%.3s_return_level_gradient_u", name);
        *row = (size_t)(tail[strlen("_return_level_gradient_")] - '0');
        return 0;
    }
    (void)snprintf(symbol, capacity, "xll_%s_u", name);
    return 0;
}
static XLOPER12 *invoke(FARPROC address, size_t n, const double *v) {
    if (n == 1) { U1 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1]); }
    if (n == 3) { U3 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], v[2], v[3], v[4], v[5]); }
    if (n == 4) { U4 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]); }
    if (n == 5) { U5 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]); }
    return NULL;
}
static int check_line(HMODULE module, char *line) {
    char *save = NULL;
    char *name = strtok_s(line, "\t\r\n", &save);
    double all[24];
    size_t count = 0;
    for (char *field = strtok_s(NULL, "\t\r\n", &save); field != NULL && count < 24; field = strtok_s(NULL, "\t\r\n", &save)) { all[count++] = strtod(field, NULL); }
    if (name == NULL || count % 2 != 0) { return 1; }
    size_t n = count / 2;
    double args[10];
    double variance = 0;
    for (size_t i = 0; i < n; ++i) {
        double sd = 0.01 * (fabs(all[i]) + 1);
        args[i] = all[i];
        args[n + i] = sd;
        variance += all[n + i] * sd * all[n + i] * sd;
    }
    char symbol[96];
    size_t row = 0;
    if (target(name, symbol, sizeof symbol, &row) != 0) { return 1; }
    XLOPER12 *result = invoke(GetProcAddress(module, symbol), n, args);
    if (result == NULL || result->xltype != xltypeMulti || result->val.array.columns != 3) { (void)fprintf(stderr, "no row for %s\n", name); return 1; }
    const XLOPER12 *cell = &result->val.array.lparray[row * 3 + 1];
    double want = sqrt(variance);
    if (cell->xltype != xltypeNum || fabs(cell->val.num - want) > 1e-9 * fmax(want, 1e-6) + 1e-14) { (void)fprintf(stderr, "std_dev differs for %s\n", name); return 1; }
    return 0;
}
int check_uncertain(HMODULE module, const char *path);
int check_uncertain(HMODULE module, const char *path) {
    FILE *stream = fopen(path, "r");
    if (stream == NULL) { (void)fprintf(stderr, "missing table: %s\n", path); return 1; }
    char line[1024];
    unsigned rows = 0;
    unsigned differences = 0;
    while (fgets(line, sizeof line, stream) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        differences += (unsigned)check_line(module, line);
        ++rows;
    }
    (void)fclose(stream);
    (void)printf("XLL uncertain: %u rows, %u differences\n", rows, differences);
    return (differences != 0 || rows < 300) ? 1 : 0;
}
