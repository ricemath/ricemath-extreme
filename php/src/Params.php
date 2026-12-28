<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** The parameters of a fitted curve: location and scale in data units, shape with no unit. */
final readonly class Params
{
    public function __construct(public float $loc, public float $scale, public float $shape)
    {
    }
}
