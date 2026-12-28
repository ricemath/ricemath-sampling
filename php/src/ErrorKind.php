<?php

declare(strict_types=1);

namespace RiceMath\Sampling;

/** The kind of an error. The numbers 1 to 6 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    /** The C library could not be loaded. */
    case Library = 100;

    /** Return the kind for a number; an unknown number gives UnknownError. */
    public static function fromNumber(int $kind): self
    {
        return self::tryFrom($kind) ?? self::UnknownError;
    }
}
