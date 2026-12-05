/* Native Excel entry points; every cell result belongs to its calling thread. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_extreme.h"
typedef int (__stdcall *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
typedef int32_t (*Scalar4)(double, double, double, double, double *, rm_extreme_error_detail *);
static _Thread_local XLOPER12 result;
static XLOPER12 *scalar4(Scalar4 fn, double x, double loc, double scale, double shape) {
    double value = 0;
    int32_t kind = rm_extreme_error_kind(fn(x, loc, scale, shape, &value, NULL));
    result.xltype = kind == RM_EXTREME_OK ? xltypeNum : xltypeErr;
    if (kind == RM_EXTREME_OK) { result.val.num = value; }
    else { result.val.err = (kind == RM_EXTREME_INVALID_INPUT || kind == RM_EXTREME_NO_VALUE) ? xlerrNum : xlerrValue; }
    return &result;
}
#define UDF(name, id, shape, help) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double x, double loc, double scale, double xi); \
    XLOPER12 *__stdcall xll_##name(double x, double loc, double scale, double xi) { \
        return shape(rm_extreme_##name, x, loc, scale, xi); \
    }
#include "udf_list.h"
#undef UDF
static const struct { const char *symbol; const char *id; const char *help; } registrations[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "EXTREME." #id, help},
#include "udf_list.h"
#undef UDF
};
static int string(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = strlen(text);
    if (n > 255) { return 0; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)n;
    out->xltype = xltypeStr;
    out->val.str = buffer;
    return 1;
}
static int register_row(Excel12v excel, XLOPER12 *module, size_t i) {
    XLOPER12 values[14] = {0};
    XLOPER12 *args[14];
    XCHAR buffers[14][256];
    const char *texts[14] = {"", registrations[i].symbol, "QBBBB$", registrations[i].id,
        "x,loc,scale,shape", "", "ricemath extreme", "", "", registrations[i].help,
        "Finite observation, in data units.", "Finite location, in data units.",
        "Finite positive scale, in data units.", "Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0."};
    for (size_t j = 0; j < 14; ++j) {
        if (string(&values[j], buffers[j], texts[j]) == 0) { return 0; }
        args[j] = &values[j];
    }
    args[0] = module;
    XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
    args[5] = &macro_type;
    XLOPER12 registered = {0};
    return excel(xlfRegister, &registered, 14, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int __stdcall xlAutoOpen(void);
int __stdcall xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    if (host == NULL) { return 0; }
    FARPROC address = GetProcAddress(host, "MdCallBack12");
    Excel12v excel = NULL;
    _Static_assert(sizeof excel == sizeof address, "Windows function pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        if (register_row(excel, &module, i) == 0) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module};
    if (excel(xlFree, NULL, 1, args) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int __stdcall xlAutoClose(void);
int __stdcall xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    result.xltype = xltypeErr;
    result.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1) {
        (void)string(&result, name, "ricemath extreme");
    }
    return &result;
}
