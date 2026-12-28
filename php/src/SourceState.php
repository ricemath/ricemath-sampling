<?php

declare(strict_types=1);

namespace RiceMath\Sampling;

/** Holds the random source of one call and the exception that it threw, if any. */
final class SourceState
{
    public ?\Throwable $error = null;

    /** @param callable(): int $source Gives 64 random bits for each call. */
    public function __construct(private $source)
    {
    }

    /** Return the function that the C library calls. It never throws into C code. */
    public function callback(): \Closure
    {
        return function (): int {
            if ($this->error !== null) {
                return 0;
            }
            try {
                return (int) ($this->source)();
            } catch (\Throwable $e) {
                $this->error = $e;
                return 0;
            }
        };
    }
}
