package com.ricemath.sampling;

/** The error of a call of the library. It holds the error kind and the detail of the C library. */
public final class SamplingException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The value of {@link #kind()}. */
    private final ErrorKind kind;
    /** The value of {@link #argumentIndex()}. */
    private final int argumentIndex;
    /** The value of the set mask of the detail. */
    private final int set;
    /** The value of {@link #expected()}. */
    private final long expected;
    /** The value of {@link #found()}. */
    private final long found;
    /** The value of {@link #index()}. */
    private final long index;
    /** The value of {@link #expectedValue()}. */
    private final double expectedValue;
    /** The value of {@link #foundValue()}. */
    private final double foundValue;
    /** The value of {@link #field()}. */
    private final String field;
    /** The value of {@link #reason()}. */
    private final String reason;

    SamplingException(ErrorKind kind, int argumentIndex, int set, long expected, long found, long index,
            double expectedValue, double foundValue, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argumentIndex = argumentIndex;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the argument at fault, in the order of the C function.
     *
     * @return the position, or -1 when the error names no argument
     */
    public int argumentIndex() {
        return argumentIndex;
    }

    /**
     * Tells if the detail has an expected integer.
     *
     * @return true when {@link #expected()} has a value
     */
    public boolean hasExpected() {
        return (set & 1) != 0;
    }

    /**
     * Tells if the detail has a found integer.
     *
     * @return true when {@link #found()} has a value
     */
    public boolean hasFound() {
        return (set & 2) != 0;
    }

    /**
     * Tells if the detail has an index.
     *
     * @return true when {@link #index()} has a value
     */
    public boolean hasIndex() {
        return (set & 4) != 0;
    }

    /**
     * Tells if the detail has an expected number.
     *
     * @return true when {@link #expectedValue()} has a value
     */
    public boolean hasExpectedValue() {
        return (set & 8) != 0;
    }

    /**
     * Tells if the detail has a found number.
     *
     * @return true when {@link #foundValue()} has a value
     */
    public boolean hasFoundValue() {
        return (set & 16) != 0;
    }

    /**
     * Returns the expected integer, for example a length. Read it as unsigned.
     *
     * @return the integer, or 0 when {@link #hasExpected()} is false
     */
    public long expected() {
        return expected;
    }

    /**
     * Returns the integer that was found, for example a length. Read it as unsigned.
     *
     * @return the integer, or 0 when {@link #hasFound()} is false
     */
    public long found() {
        return found;
    }

    /**
     * Returns the position of the element at fault.
     *
     * @return the index, or 0 when {@link #hasIndex()} is false
     */
    public long index() {
        return index;
    }

    /**
     * Returns the expected number.
     *
     * @return the number, or 0 when {@link #hasExpectedValue()} is false
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the number that was found.
     *
     * @return the number, or 0 when {@link #hasFoundValue()} is false
     */
    public double foundValue() {
        return foundValue;
    }

    /**
     * Returns the name of the argument at fault, as the C library names it.
     *
     * @return the name, or an empty string
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason in plain words.
     *
     * @return the reason, or an empty string
     */
    public String reason() {
        return reason;
    }
}
