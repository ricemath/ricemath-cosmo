package com.ricemath.cosmo;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Unchecked native failure with the complete C error detail, copied before the call arena closes. */
public final class CosmoException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Native failure categories. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** Quantity has no value. */ NO_VALUE,
        /** Iteration did not converge. */ NO_CONVERGENCE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown failure. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** A correlation matrix is not valid. */ BAD_CORRELATION,
        /** An uncertain output is not available. */ UNAVAILABLE;
        static Kind of(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** Original C error detail code; computing methods throw rather than return it. */
    public final int code;
    /** Error category. */
    public final Kind kind;
    /** Presence bitmask: expected=1, found=2, index=4, expectedValue=8, foundValue=16. */
    public final int set;
    /** Expected count, unsigned 64-bit bits; meaningful when set bit 1 is present. */
    public final long expected;
    /** Actual count, unsigned 64-bit bits; meaningful when set bit 2 is present. */
    public final long found;
    /** Failing index, unsigned 64-bit bits; meaningful when set bit 4 is present. */
    public final long index;
    /** Expected scalar, meaningful when set bit 8 is present. */
    public final double expectedValue;
    /** Actual scalar, meaningful when set bit 16 is present. */
    public final double foundValue;
    /** Original core field name. */
    public final String field;
    /** Explanation from the C library. */
    public final String reason;
    /** Zero-based C argument position, or -1 when absent. */
    public final int argumentPosition;

    /** Builds an error of the uncertainty types, with no native detail.
     * @param kind the error category
     * @param field the core field name, or the output name
     * @param reason the explanation
     */
    CosmoException(Kind kind, String field, String reason) {
        super(kind + " field=" + field + ": " + reason);
        this.code = kind.ordinal();
        this.kind = kind;
        argumentPosition = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    CosmoException(int code, MemorySegment detail) {
        this(code, detail, null);
    }

    private static String describe(int code, MemorySegment detail, String text) {
        String key = keyOf(detail, text);
        String line = (detail.get(JAVA_INT, 4) & 4) != 0 ? " line=" + detail.get(JAVA_LONG, 24) : "";
        return Kind.of(code) + " field=" + key + ": " + detail.getString(80) + line;
    }

    private static String keyOf(MemorySegment detail, String text) {
        boolean range = (detail.get(JAVA_INT, 4) & 4) != 0;
        if (range && text != null) {
            byte[] bytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            long from = detail.get(JAVA_LONG, 8);
            long to = detail.get(JAVA_LONG, 16);
            if (from >= 0 && from < to && to <= bytes.length) {
                return new String(bytes, (int) from, (int) (to - from), java.nio.charset.StandardCharsets.UTF_8);
            }
        }
        return detail.getString(48);
    }

    /** Builds an error of a settings call; the text is the config text that the call read.
     * @param code the C status
     * @param detail the C error detail
     * @param text the config text, or null
     */
    CosmoException(int code, MemorySegment detail, String text) {
        super(describe(code, detail, text));
        this.code = detail.get(JAVA_INT, 0);
        kind = Kind.of(code);
        argumentPosition = (code >>> 8) - 1;
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = keyOf(detail, text);
        reason = detail.getString(80);
    }

    /** The line of the config text that the error names.
     * @return the line number counted from 1, or 0 when the error has no line
     */
    public long line() {
        return (set & 4) != 0 ? index : 0;
    }

    /** The key or the word of the config text that the error names.
     * @return the key
     */
    public String key() {
        return field;
    }
}
