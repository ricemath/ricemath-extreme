/* Native Excel entry points; every cell result belongs to its calling thread. */
/* Include the standard size_t provider before the Windows headers. */
#include <stddef.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <heapapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_extreme.h"
#include "ricemath_extreme_uncertain.h"
typedef int (__stdcall *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[9];
typedef struct { double *values; size_t length; } Range;
static Excel12v callback(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    Excel12v excel = NULL;
    _Static_assert(sizeof excel == sizeof address, "Windows function pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    return excel;
}
static int integer(double value, size_t *out) {
    if (!(value >= 0 && value < 18446744073709551616.0)) { return xlerrNum; }
    *out = (size_t)value;
    return (double)*out == value ? 0 : xlerrNum;
}
static void release(Range *r) { if (r->values != NULL) { (void)HeapFree(GetProcessHeap(), 0, r->values); } }
static int copy_range(const XLOPER12 *value, Range *out) {
    if ((value->xltype & ~(uint32_t)xlbitXLFree) != xltypeMulti || value->val.array.rows < 0 || value->val.array.columns < 0) { return xlerrValue; }
    size_t n = (size_t)value->val.array.rows * (size_t)value->val.array.columns;
    if (n > SIZE_MAX / sizeof(double) || (n != 0 && value->val.array.lparray == NULL)) { return xlerrValue; }
    out->values = HeapAlloc(GetProcessHeap(), 0, (n == 0 ? 1 : n) * sizeof(double));
    if (out->values == NULL) { return xlerrValue; }
    out->length = n;
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype == xltypeNum) { out->values[i] = cell->val.num; }
        else if (cell->xltype == xltypeInt) { out->values[i] = cell->val.w; }
        else { return xlerrValue; }
    }
    return 0;
}
static int range(const XLOPER12 *input, Range *out) {
    Excel12v excel = callback();
    if (input == NULL || excel == NULL) { return xlerrValue; }
    XLOPER12 source = *input; XLOPER12 coerced = {0}; XLOPER12 type = {.val.num = xltypeMulti, .xltype = xltypeInt};
    type.val.w = xltypeMulti;
    XLOPER12 *args[] = {&source, &type};
    if (excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return xlerrValue; }
    int error = copy_range(&coerced, out);
    if ((coerced.xltype & xlbitXLFree) != 0) { XLOPER12 *free_args[] = {&coerced}; (void)excel(xlFree, NULL, 1, free_args); }
    return error;
}
static XLOPER12 *finish(int error, int32_t status, const double *out, size_t n) {
    int32_t kind = rm_extreme_error_kind(status);
    if (error != 0 || kind != RM_EXTREME_OK) {
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_EXTREME_INVALID_INPUT || kind == RM_EXTREME_NO_VALUE) ? xlerrNum : xlerrValue;
        if (error != 0) { result.val.err = error; }
    } else if (n == 1) { result.xltype = xltypeNum; result.val.num = out[0]; }
    else {
        for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = out[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)n;
    }
    return &result;
}
#define UNPACK(...) __VA_ARGS__
#define EXPAND(tuple) UNPACK tuple
#define SHAPE(tag, invoke, csig, call, prep, kind, n, lead, types, names, native) \
    typedef int32_t (*Core_##tag)(EXPAND(csig)); \
    static XLOPER12 *(tag)(Core_##tag fn, EXPAND(SIG_##tag)) { \
        Range d = {0}; Range v = {0}; size_t whole = 0; size_t count = 0; double out[9] = {0}; \
        rm_extreme_params fit = {0}; rm_extreme_l_moments lm = {0}; int code = 0; \
        (void)d; (void)v; (void)whole; (void)count; (void)fit; (void)lm; \
        EXPAND(prep); \
        int32_t status = code == 0 ? fn call : RM_EXTREME_OK; \
        if ((kind) == 1) { out[0] = fit.loc; out[1] = fit.scale; out[2] = fit.shape; } \
        if ((kind) == 2) { out[0] = lm.l1; out[1] = lm.l2; out[2] = lm.l3; out[3] = lm.t3; } \
        if ((kind) == 3) { out[0] = (double)count; } \
        release(&d); release(&v); return finish(code, status, out, n); \
    } \
    static const char *const types_##tag = (types); static const char *const names_##tag = (names);
#include "udf_list.h"
#undef SHAPE
#define UDF(name, id, shape, help) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name SIG_##shape; \
    XLOPER12 *__stdcall xll_##name SIG_##shape { return shape(rm_extreme_##name, EXPAND(ARGS_##shape)); }
#include "udf_list.h"
#undef UDF
/* Uncertain forms: inputs then one standard deviation each; a row of value, std_dev, note per result. */
static _Thread_local XLOPER12 u_cells[9];
static _Thread_local XCHAR u_notes[3][160];
static void u_text(XCHAR *buffer, const char *text) {
    size_t n = strlen(text);
    if (n > 150) { n = 150; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)n;
}
static void u_input_name(const char *names, int32_t position, char *out, size_t capacity) {
    const char *at = names;
    for (int32_t i = 0; i < position && at != NULL; ++i) {
        at = strchr(at, ',');
        if (at != NULL) { ++at; }
    }
    if (at == NULL) { at = ""; }
    size_t n = strcspn(at, ",");
    if (n >= capacity) { n = capacity - 1; }
    memcpy(out, at, n);
    out[n] = 0;
}
static void u_row(size_t row, const rm_measured_out *o, const char *names) {
    XLOPER12 *cell = &u_cells[row * 3];
    char text[128] = "";
    int32_t kind = o->note & 255;
    if (kind == RM_EXTREME_NOTE_UNAVAILABLE) {
        cell[0].xltype = xltypeErr; cell[0].val.err = xlerrNA;
        cell[1].xltype = xltypeErr; cell[1].val.err = xlerrNA;
        (void)strncpy(text, rm_extreme_note_text(o->note), sizeof text - 1);
    } else {
        cell[0].xltype = xltypeNum; cell[0].val.num = o->value;
        cell[1].xltype = xltypeNum; cell[1].val.num = o->std_dev;
        if (kind == RM_EXTREME_NOTE_NEAR_LIMIT) {
            char name[48];
            u_input_name(names, (o->note >> 8) - 1, name, sizeof name);
            (void)snprintf(text, sizeof text, "near_limit: %s", name);
        }
    }
    u_text(u_notes[row], text);
    cell[2].xltype = xltypeStr; cell[2].val.str = u_notes[row];
}
static XLOPER12 *finish_u(int32_t status, const rm_measured_out *o, size_t rows, const char *names) {
    int32_t kind = rm_extreme_error_kind(status);
    if (kind != RM_EXTREME_OK) {
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_EXTREME_INVALID_INPUT || kind == RM_EXTREME_NO_VALUE || kind == RM_EXTREME_INVALID_STD_DEV) ? xlerrNum : xlerrValue;
        return &result;
    }
    size_t usable = 0;
    for (size_t i = 0; i < rows; ++i) { if ((o[i].note & 255) != RM_EXTREME_NOTE_UNAVAILABLE) { ++usable; } }
    if (usable == 0) { result.xltype = xltypeErr; result.val.err = xlerrNum; return &result; }
    for (size_t i = 0; i < rows; ++i) { u_row(i, &o[i], names); }
    result.xltype = xltypeMulti; result.val.array.lparray = u_cells; result.val.array.rows = (int32_t)rows; result.val.array.columns = 3;
    return &result;
}
#define UPARAMS_1 double a0, double s0
#define UPARAMS_3 double a0, double a1, double a2, double s0, double s1, double s2
#define UPARAMS_4 double a0, double a1, double a2, double a3, double s0, double s1, double s2, double s3
#define UPARAMS_5 double a0, double a1, double a2, double a3, double a4, double s0, double s1, double s2, double s3, double s4
#define UIN_1 (rm_measured){a0, s0}
#define UIN_3 (rm_measured){a0, s0}, (rm_measured){a1, s1}, (rm_measured){a2, s2}
#define UIN_4 UIN_3, (rm_measured){a3, s3}
#define UIN_5 UIN_4, (rm_measured){a4, s4}
#define UOUT_1 &o[0]
#define UOUT_3 &o[0], &o[1], &o[2]
#define UDFU(name, id, n, k, types, names, inputs) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name##_u(UPARAMS_##n); \
    XLOPER12 *__stdcall xll_##name##_u(UPARAMS_##n) { \
        rm_measured_out o[3] = {{0, 0, 0}, {0, 0, 0}, {0, 0, 0}}; \
        int32_t status = rm_extreme_##name##_u(UIN_##n, UOUT_##k, NULL); \
        return finish_u(status, o, k, inputs); \
    }
#include "udf_u_list.h"
#undef UDFU
static const struct { const char *symbol; const char *id; const char *help; const char *types; const char *names; } registrations[] = {
    {"xll_version", "EXTREME.VERSION", "Linked C library version as text.", "Q$", ""},
#define UDF(name, id, shape, help) {"xll_" #name, "EXTREME." #id, help, types_##shape, names_##shape},
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, k, types, names, inputs) {"xll_" #name "_u", "EXTREME." #id "_U", "Value, std_dev and note rows; standard deviations follow the inputs.", types, names},
#include "udf_u_list.h"
#undef UDFU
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
__declspec(dllexport) XLOPER12 *__stdcall xll_version(void);
XLOPER12 *__stdcall xll_version(void) {
    static _Thread_local XCHAR version[256];
    if (string(&result, version, rm_extreme_version()) == 0) {
        result.xltype = xltypeErr;
        result.val.err = xlerrValue;
    }
    return &result;
}
static int register_row(Excel12v excel, XLOPER12 *module, size_t i) {
    XLOPER12 values[14] = {0};
    XLOPER12 *args[14];
    XCHAR buffers[14][256];
    const char *texts[14] = {"", registrations[i].symbol, registrations[i].types, registrations[i].id,
        registrations[i].names, "", "ricemath extreme", "", "", registrations[i].help,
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
