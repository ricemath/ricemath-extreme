/* Given the guide, exported UDF results and registered names must match it. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
int check_docs(HMODULE module);
#define UNPACK(...) __VA_ARGS__
#define EXPAND(tuple) UNPACK tuple
static const char *const doc_ids[] = {
#define UDF(name, id, shape, help) "EXTREME." #id,
#include "udf_list.h"
#undef UDF
};
typedef XLOPER12 *(__stdcall *DocFour)(double, double, double, double);
typedef XLOPER12 *(__stdcall *DocThree)(double, double, double);
static int doc_example(HMODULE module, char lines[4][128]) {
    FARPROC address = GetProcAddress(module, "xll_gev_cdf");
    DocFour cdf = NULL;
    memcpy((void *)&cdf, (const void *)&address, sizeof cdf);
    address = GetProcAddress(module, "xll_gpd_mean");
    DocThree mean = NULL;
    memcpy((void *)&mean, (const void *)&address, sizeof mean);
    address = GetProcAddress(module, "xll_gev_return_level");
    DocFour level = NULL;
    memcpy((void *)&level, (const void *)&address, sizeof level);
    if (cdf == NULL || mean == NULL || level == NULL) { return 1; }
    const XLOPER12 *value = cdf(0, 0, 1, 0);
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    (void)snprintf(lines[0], 128, "EXTREME.GEV_CDF(0,0,1,0): %.12g", value->val.num);
    value = mean(10, 2, 0.1);
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    (void)snprintf(lines[1], 128, "EXTREME.GPD_MEAN(10,2,0.1): %.12g", value->val.num);
    value = level(100, 10, 2, 0.1);
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    (void)snprintf(lines[2], 128, "EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1): %.12g", value->val.num);
    value = cdf(0, 0, -1, 0);
    if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 1; }
    (void)snprintf(lines[3], 128, "EXTREME.GEV_CDF(0,0,-1,0): #NUM!");
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 0;
}
static int doc_line(FILE *stream, char *line, size_t capacity, unsigned *number) {
    if (fgets(line, (int)capacity, stream) == NULL) { return 0; }
    ++*number;
    line[strcspn(line, "\r\n")] = 0;
    return 1;
}
static int doc_block(FILE *stream, unsigned *number, const char *const expected[4]) {
    char line[1024] = "<end of file>";
    for (size_t i = 0; i < 6; ++i) {
        const char *want = "```";
        if (i == 0) { want = "```text"; }
        else if (i < 5) { want = expected[i - 1]; }
        if (doc_line(stream, line, sizeof line, number) == 0 || strcmp(line, want) != 0) {
            (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing line\nexpected: %s\nfound: %s\n", *number, want, line);
            return 1;
        }
    }
    return 0;
}
static int doc_names(const char *line, unsigned *seen) {
    if (strncmp(line, "| `EXTREME.", 11) != 0) { return 0; }
    for (size_t i = 0; i < sizeof doc_ids / sizeof doc_ids[0]; ++i) {
        char prefix[160];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", doc_ids[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++seen[i]; return 0; }
    }
    (void)fprintf(stderr, "undocumented registration in function table: %s\n", line);
    return 1;
}
int check_docs(HMODULE module) {
    char actual[4][128];
    if (doc_example(module, actual) != 0) { return 1; }
    const char *expected[] = {actual[0], actual[1], actual[2], actual[3]};
    FILE *stream = fopen("docs/excel-xll.md", "r");
    if (stream == NULL) { (void)fprintf(stderr, "missing document: docs/excel-xll.md\n"); return 1; }
    unsigned seen[sizeof doc_ids / sizeof doc_ids[0]] = {0};
    unsigned number = 0;
    unsigned blocks = 0;
    int different = 0;
    char line[1024];
    while (doc_line(stream, line, sizeof line, &number) != 0) {
        if (doc_names(line, seen) != 0) { different = 1; break; }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (doc_block(stream, &number, expected) != 0) { different = 1; break; }
        }
    }
    if (ferror(stream) != 0 || blocks != 1) { different = 1; }
    (void)fclose(stream);
    for (size_t i = 0; i < sizeof doc_ids / sizeof doc_ids[0]; ++i) {
        if (seen[i] != 1) {
            (void)fprintf(stderr, "document count for %s: %u (expected 1)\n", doc_ids[i], seen[i]);
            different = 1;
        }
    }
    (void)printf("XLL document: %u example blocks, %d differences\n", blocks, different);
    return different;
}
