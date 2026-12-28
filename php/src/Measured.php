<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** A number with its standard deviation (not a variance), in the unit of the value. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** A number with no uncertainty: the standard deviation is 0. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
