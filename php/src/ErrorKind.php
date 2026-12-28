<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The kind of an error: the low 8 bits of a status code of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
    /** The C library could not be loaded. */
    case LoadFailure = 100;

    /** Return the kind of a status code. An unknown kind gives UnknownError. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status & 0xFF) ?? self::UnknownError;
    }
}
