package com.ricemath.extreme;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A rejected native call with a copied, caller-owned C error detail. */
public final class ExtremeException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The C error kind. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No finite value exists. */ NO_VALUE,
        /** The solver did not converge. */ NO_CONVERGENCE,
        /** A null pointer was supplied. */ NULL_POINTER,
        /** A Rust panic was caught. */ PANIC,
        /** An unknown native failure. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN (C kind 7). */ INVALID_STD_DEV;

        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** A complete copy of rm_extreme_error_detail. Unsigned 64-bit fields retain their bits.
     * Numeric fields are meaningful only when their bit in set is present.
     * @param code C error code
     * @param set bit flags: expected=1, found=2, index=4, expectedValue=8, foundValue=16
     * @param expected expected count
     * @param found actual count
     * @param index zero-based sample index
     * @param expectedValue expected numeric value
     * @param foundValue actual numeric value
     * @param field core field name
     * @param reason explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}

    /** The complete copied error.
     * @serial native detail without any native pointer
     */
    private final Detail detail;

    ExtremeException(MemorySegment memory) { this(read(memory)); }

    ExtremeException(Detail detail) {
        super(Kind.fromCode(detail.code()) + ": " + detail.field() + ": " + detail.reason()
                + " (" + detail + ")");
        this.detail = detail;
    }

    private static Detail read(MemorySegment m) {
        return new Detail(m.get(JAVA_INT, 0), m.get(JAVA_INT, 4), m.get(JAVA_LONG, 8),
                m.get(JAVA_LONG, 16), m.get(JAVA_LONG, 24), m.get(JAVA_DOUBLE, 32),
                m.get(JAVA_DOUBLE, 40), m.asSlice(48, 32).getString(0),
                m.asSlice(80, 128).getString(0));
    }

    /** Return the error kind.
     * @return decoded kind
     */
    public Kind kind() { return Kind.fromCode(detail.code()); }

    /** Return all C error fields, copied before the call arena closes.
     * @return immutable detail
     */
    public Detail detail() { return detail; }

    /** Return the zero-based C argument position, or -1 when no argument applies.
     * @return C argument position
     */
    public int position() { return (detail.code() >>> 8) - 1; }
}
