#ifndef RICEMATH_COSMO_UNCERTAIN_H
#define RICEMATH_COSMO_UNCERTAIN_H

/* Optional C interface for callers who want an uncertainty with each value.
 * It includes the plain header, which is unchanged. */
#include "ricemath_cosmo.h"

#ifdef __cplusplus
extern "C" {
#endif

/* Shared measured types. Each type has its own guard, and the guard name is defined inside
 * the guard, so a header of another library can define the same type in either order. */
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

/*
 * Note encoding (field `note` of rm_measured_out and rm_measured_out_f32):
 *   0                          nothing to report.
 *   kind + 256 * (input + 1)   a note about the input at zero-based position `input`
 *                              (the same position rule as the error code of the plain header).
 *   kind alone                 a note at a seam with no named input.
 * Kind 1 is near_limit: the result is valid but an input is near a limit of the method.
 * Kind 2 is unavailable: the value or its uncertainty is not available; value and std_dev
 * are NaN.
 * A call that gives a note returns status 0. The caller MUST inspect `note` after each
 * call: status 0 alone does not say that the result is free of notes.
 * New error kinds of this interface take fresh numbers, above 6; the numbers of the plain
 * header keep their meaning.
 */
#define RM_COSMO_NOTE_NEAR_LIMIT 1
#define RM_COSMO_NOTE_UNAVAILABLE 2

/* Static text for a note. The pointer is valid for the life of the program, is never null
 * and must not be freed. An unknown note gives "unknown note". Any thread may call it. */
const char *rm_cosmo_note_text(int32_t note);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_COSMO_UNCERTAIN_H */
