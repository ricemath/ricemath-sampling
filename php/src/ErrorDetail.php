<?php

declare(strict_types=1);

namespace RiceMath\Sampling;

/** The detail of an error of the C library. A field that the library did not set is null. */
final readonly class ErrorDetail
{
    public function __construct(
        public int $code,
        public string $field,
        public string $reason,
        public ?int $expected = null,
        public ?int $found = null,
        public ?int $index = null,
        public ?float $expectedValue = null,
        public ?float $foundValue = null,
    ) {
    }

    /** Return the argument position (from 0) that the code names, or -1 when it names none. */
    public function argumentIndex(): int
    {
        return ($this->code >> 8) - 1;
    }
}
