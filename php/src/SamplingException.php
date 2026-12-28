<?php

declare(strict_types=1);

namespace RiceMath\Sampling;

/** The only exception of the package: it has a kind and the detail of the C library. */
final class SamplingException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly ?ErrorDetail $detail = null,
    ) {
        parent::__construct($message, $detail?->code ?? 0);
    }

    /** Return the name of the argument at fault, or an empty text. */
    public function field(): string
    {
        return $this->detail?->field ?? '';
    }

    /** Return the reason in plain words, or an empty text. */
    public function reason(): string
    {
        return $this->detail?->reason ?? '';
    }
}
