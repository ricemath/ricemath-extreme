<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** The kind of an error. The numbers 0 to 7 are the kinds of the C library. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case InvalidStdDev = 7;
    /** The package could not load the C library. */
    case LibraryNotFound = -1;
    /** A PHP argument is not valid: a wrong array length or a negative count. */
    case InvalidArgument = -2;

    /** Return the kind for a kind number of the C library. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::UnknownError;
    }
}
