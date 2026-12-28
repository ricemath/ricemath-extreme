<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** The result of a propagate call: the outputs and the gradient of each output. */
final readonly class Propagation
{
    /**
     * @param list<MeasuredOut> $outputs the outputs, in the order of the C header
     * @param list<float> $gradient output by output, one number for each input
     */
    public function __construct(public array $outputs, public array $gradient)
    {
    }

    /** The partial derivative of an output with respect to an input. */
    public function partial(int $output, int $input): float
    {
        $inputs = intdiv(count($this->gradient), max(1, count($this->outputs)));
        return $this->gradient[$output * $inputs + $input];
    }
}
