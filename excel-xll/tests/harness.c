/* Given the XLL, registration and UDF calls must preserve the C ABI and bits. */
/* Include the standard size_t provider before the Windows headers. */
#include <stddef.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <basetsd.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <winnt.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "replay.h"
#include "ricemath_extreme.h"
#define UNPACK(...) __VA_ARGS__
#define EXPAND(tuple) UNPACK tuple
#define SHAPE(tag, invoke, csig, call, prep, kind, n, lead, types, names, native) \
    static const char *const types_##tag = (types); static const char *const names_##tag = (names);
#include "udf_list.h"
#undef SHAPE
static struct { const char *symbol; const char *id; const char *types; const char *names; unsigned seen; } rows[] = {
    {"xll_version", "EXTREME.VERSION", "Q$", "", 0},
#define UDF(name, id, shape, help) {"xll_" #name, "EXTREME." #id, types_##shape, names_##shape, 0},
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, k, types, names, inputs) {"xll_" #name "_u", "EXTREME." #id "_U", types, names, 0},
#include "udf_u_list.h"
#undef UDFU
};
int check_uncertain(HMODULE module, const char *path);
int check_docs(HMODULE module, const char *const *ids, unsigned *seen, size_t count);
static unsigned failures;
static unsigned frees;
static int fail_registration;
static void check(int ok) { if (ok == 0) { ++failures; } }
static int equal(const XLOPER12 *value, const char *text) {
    if (value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    SIZE_T length = strlen(text);
    if (length != value->val.str[0]) { return 0; }
    for (SIZE_T i = 0; i < length; ++i) {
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
    check(equal(args[6], "ricemath extreme"));
    check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    for (SIZE_T i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equal(args[3], rows[i].id)) { ++rows[i].seen; check(equal(args[1], rows[i].symbol)); check(equal(args[2], rows[i].types)); check(equal(args[4], rows[i].names)); }
    }
    out->xltype = fail_registration != 0 ? xltypeErr : xltypeNum;
    out->val.num = 1;
    return xlretSuccess;
}
/* Given the linked C library, when VERSION is called twice, then its Excel text matches. */
static void check_version(HMODULE module) {
    typedef XLOPER12 *(__stdcall *Version)(void);
    FARPROC address = GetProcAddress(module, "xll_version");
    Version version = NULL;
    memcpy((void *)&version, (const void *)&address, sizeof version);
    check(version != NULL);
    if (version == NULL) { return; }
    for (unsigned i = 0; i < 2; ++i) {
        const XLOPER12 *value = version();
        check(value != NULL);
        if (value != NULL) { check(equal(value, rm_extreme_version())); }
    }
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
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
    const char *ids[sizeof rows / sizeof rows[0]];
    unsigned documented[sizeof rows / sizeof rows[0]] = {0};
    for (SIZE_T i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        check(rows[i].seen == 1);
        ids[i] = rows[i].id;
    }
    check_version(module);
    check(check_docs(module, ids, documented, sizeof rows / sizeof rows[0]) == 0);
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
    check(replay(module, argv[2]) == 0);
    check(check_uncertain(module, "tests/data/uncertain_reference.tsv") == 0);
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: %u UDFs, registration, bits, errors, lifecycle: %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
