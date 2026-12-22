package com.ricemath.sampling;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An argument has a value that the function does not accept. */
    INVALID_INPUT,
    /** The function has no value to give for these arguments. */
    NO_VALUE,
    /** An iterative method did not reach its goal. */
    NO_CONVERGENCE,
    /** A required pointer was null. The Java methods never cause this. */
    NULL_POINTER,
    /** The library stopped a failure inside its code. */
    PANIC,
    /** The library gave a kind that this version does not know. */
    UNKNOWN_ERROR;

    /**
     * Maps the kind number of the C library to a kind.
     *
     * @param kind the kind number, from 1 to 6
     * @return the kind, or {@link #UNKNOWN_ERROR} for any other number
     */
    static ErrorKind fromNumber(int kind) {
        return kind >= 1 && kind <= 5 ? values()[kind - 1] : UNKNOWN_ERROR;
    }
}
