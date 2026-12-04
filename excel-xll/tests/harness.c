/* Given the XLL, registration and UDF calls must preserve the C ABI and bits. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <winnt.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_extreme.h"
#include "replay.c"
typedef XLOPER12 *(__stdcall *Udf)(double, double, double, double);
typedef int32_t (*Core)(double, double, double, double, double *, rm_extreme_error_detail *);
static struct { const char *symbol; const char *id; Core core; unsigned seen; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "EXTREME." #id, rm_extreme_##name, 0},
#include "udf_list.h"
#undef UDF
};
static unsigned failures;
static unsigned frees;
static int fail_registration;
static void check(int ok) { if (ok == 0) { ++failures; } }
static int equal(const XLOPER12 *value, const char *text) {
    if (value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    size_t length = strlen(text);
    if (length != value->val.str[0]) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int __stdcall MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args);
int __stdcall MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    static XCHAR path[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 14) { ++failures; return 1; }
    check(equal(args[1], "xll_gev_pdf") || equal(args[1], "xll_gev_ln_pdf") ||
          equal(args[1], "xll_gev_cdf") || equal(args[1], "xll_gev_sf"));
    check(equal(args[2], "QBBBB$"));
    check(equal(args[4], "x,loc,scale,shape"));
    check(equal(args[6], "ricemath extreme"));
    check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equal(args[3], rows[i].id)) { ++rows[i].seen; check(equal(args[1], rows[i].symbol)); }
    }
    out->xltype = fail_registration != 0 ? xltypeErr : xltypeNum;
    out->val.num = 1;
    return xlretSuccess;
}
static void test_udf(HMODULE module, size_t i) {
    FARPROC address = GetProcAddress(module, rows[i].symbol);
    Udf udf = NULL;
    _Static_assert(sizeof udf == sizeof address, "Windows function pointer size");
    memcpy((void *)&udf, (const void *)&address, sizeof udf);
    check(udf != NULL);
    if (udf == NULL) { return; }
    double expected = 0;
    check(rows[i].core(1, 0, 2, 0.1, &expected, NULL) == RM_EXTREME_OK);
    const XLOPER12 *actual = udf(1, 0, 2, 0.1);
    check(actual != NULL);
    if (actual == NULL) { return; }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    memcpy(&actual_bits, &actual->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(actual->xltype == xltypeNum && actual_bits == expected_bits);
    actual = udf(1, 0, -1, 0.1);
    check(actual->xltype == xltypeErr && actual->val.err == xlerrNum);
    if (strcmp(rows[i].symbol, "xll_gev_ln_pdf") == 0) {
        actual = udf(-20, 0, 1, 0.1);
        check(actual->xltype == xltypeErr && actual->val.err == xlerrNum);
    }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (__stdcall *Lifecycle)(void);
    typedef XLOPER12 *(__stdcall *Manager)(const XLOPER12 *);
    FARPROC address = GetProcAddress(module, "xlAutoOpen");
    Lifecycle open = NULL;
    memcpy((void *)&open, (const void *)&address, sizeof open);
    check(open != NULL);
    if (open != NULL) { check(open() == 1); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1); test_udf(module, i); }
    fail_registration = 1;
    if (open != NULL) { check(open() == 0); }
    check(frees == 2);
    address = GetProcAddress(module, "xlAddInManagerInfo12");
    Manager manager = NULL;
    memcpy((void *)&manager, (const void *)&address, sizeof manager);
    check(manager != NULL);
    if (manager != NULL) {
        XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equal(manager(&action), "ricemath extreme"));
        action.val.num = 2;
        check(manager(&action)->xltype == xltypeErr);
    }
    address = GetProcAddress(module, "xlAutoClose");
    Lifecycle close = NULL;
    memcpy((void *)&close, (const void *)&address, sizeof close);
    check(close != NULL);
    if (close != NULL) { check(close() == 1); }
    check(argc >= 3 && replay(module, argc >= 3 ? argv[2] : "") == 0);
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: %u UDFs, registration, bits, errors, lifecycle: %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
