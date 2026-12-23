/* Test helper: reads a decimal text (end at a space or a null byte) as the nearest binary64.
 * The reference files hold values at the edges of the allowed ranges, and a decimal
 * conversion that rounds in another way moves them out of the range. */
#include <stdlib.h>

int rmc_strtod(const char *text, double *out);
int rmc_strtod(const char *text, double *out) {
    char *end = NULL;
    *out = strtod(text, &end);
    return end == text ? 1 : 0;
}
