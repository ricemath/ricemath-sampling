<?php

declare(strict_types=1);

use RiceMath\Sampling\ErrorKind;
use RiceMath\Sampling\Sampling;
use RiceMath\Sampling\SamplingException;
use RiceMath\Sampling\Tests\Support;

require __DIR__ . '/Support.php';

$rng = Support::splitMix64(1);
try {
    Sampling::exponential(-1.0, $rng);
    Support::check(false, 'exponential(-1) gave no error');
} catch (SamplingException $e) {
    Support::check($e->kind === ErrorKind::InvalidInput, 'kind ' . $e->kind->name);
    Support::check($e->field() === 'rate', 'field ' . $e->field());
    Support::check($e->detail?->argumentIndex() === 0, 'argument index');
    Support::check($e->reason() !== '' && str_contains($e->getMessage(), 'rate'), 'message ' . $e->getMessage());
}
try {
    $threshold = [0, 0];
    $alias = [0, 0, 0];
    $work = [0, 0, 0];
    Sampling::aliasBuild([3, 0, 1], $threshold, $alias, $work);
    Support::check(false, 'a short threshold gave no error');
} catch (SamplingException $e) {
    Support::check($e->kind === ErrorKind::InvalidInput && $e->field() === 'threshold', 'short: ' . $e->getMessage());
}
try {
    $w = 0.0;
    $slot = 0;
    Sampling::reservoirSkipNext(3, $w, $slot, $rng);
    Support::check(false, 'w = 0 gave no error');
} catch (SamplingException $e) {
    Support::check($e->field() === 'w', 'w: ' . $e->getMessage());
}
try {
    Sampling::vonMises(0.0, -1.0, $rng);
    Support::check(false, 'vonMises(0, -1) gave no error');
} catch (SamplingException $e) {
    Support::check($e->field() === 'concentration' && $e->detail?->argumentIndex() === 1, 'bad k: ' . $e->getMessage());
}
$boom = new RuntimeException('boom');
try {
    Sampling::uniformFine(static function () use ($boom): int {
        throw $boom;
    });
    Support::check(false, 'the exception of the source was lost');
} catch (RuntimeException $e) {
    Support::check($e === $boom, 'another exception came back');
}
Support::check(Sampling::uniformBelow(10, $rng) < 10, 'the library does not work after an error');
Support::check(Sampling::errorKindName(1) === 'invalid_input', 'error kind name ' . Sampling::errorKindName(1));
Support::check(Sampling::errorKind(1 + 256) === 1, 'error kind of a code with a position');
Support::finish('errors');
