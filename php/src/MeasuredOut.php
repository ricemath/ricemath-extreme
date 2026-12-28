<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** A result with its standard deviation and its note. */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** False when the note kind is 2: the value and the standard deviation are then NAN. */
    public function isAvailable(): bool
    {
        return $this->noteKind() !== 2;
    }

    /** 0 for no note, 1 for near_limit, 2 for unavailable. */
    public function noteKind(): int
    {
        return $this->note & 255;
    }

    /** The zero-based position of the input that the note names, or null. */
    public function inputPosition(): ?int
    {
        $position = ($this->note >> 8) - 1;
        return $position >= 0 ? $position : null;
    }

    /** The text of the note, or an empty string when there is no note. */
    public function noteText(): string
    {
        return $this->note === 0 ? '' : Extreme::noteText($this->note);
    }
}
