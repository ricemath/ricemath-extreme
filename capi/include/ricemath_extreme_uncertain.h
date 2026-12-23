/* Optional measured types and shared support for the uncertain calls. Hand written. */
#ifndef RICEMATH_EXTREME_UNCERTAIN_H
#define RICEMATH_EXTREME_UNCERTAIN_H
#include "ricemath_extreme.h"
#ifdef __cplusplus
extern "C" {
#endif
/*
 * A call that reports a note returns status 0: callers must inspect note.
 * note: 0 is nothing to report; else kind + 256 * (input position + 1).
 * Kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * Kind alone is a seam with no named input.
 * std_dev of an input must be finite and not negative. Otherwise the call
 * returns error kind 7 (RM_EXTREME_INVALID_STD_DEV; rm_extreme_error_kind_name keeps its text "unknown" for it)
 * with the position of the input and the field name std_dev, and writes
 * no output.
 * rm_extreme_note_text returns static text; do not free it.
 */
#define RM_EXTREME_INVALID_STD_DEV 7
#define RM_EXTREME_NOTE_NEAR_LIMIT 1
#define RM_EXTREME_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_extreme_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
