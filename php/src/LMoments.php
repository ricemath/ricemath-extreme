<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** The L-moments in data units and the L-skewness t3, which has no unit. */
final readonly class LMoments
{
    public function __construct(
        public float $l1,
        public float $l2,
        public float $l3,
        public float $t3,
    ) {
    }
}
