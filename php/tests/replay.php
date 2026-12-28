<?php

declare(strict_types=1);

use RiceMath\Sampling\ErrorKind;
use RiceMath\Sampling\Sampling;
use RiceMath\Sampling\SamplingException;
use RiceMath\Sampling\Tests\Support;

require __DIR__ . '/Support.php';

/** @var array<string, true> $replayed The C names (without the prefix) that a row replayed. */
$replayed = [];

function camelName(string $snake): string
{
    $parts = explode('_', $snake);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

function errorMatches(string $want, SamplingException $e): bool
{
    if (str_starts_with($want, 'InvalidInput:')) {
        return $e->kind === ErrorKind::InvalidInput && $e->field() === substr($want, 13);
    }
    return ($want === 'NoValue' && $e->kind === ErrorKind::NoValue)
        || ($want === 'NoConvergence' && $e->kind === ErrorKind::NoConvergence);
}

/** Draw sample number index (from 0) of a source and return the last one. */
function lastOf(string $variant, callable $draw, callable $src): mixed
{
    $last = null;
    $n = Support::part($variant, 'i', 0) + 1;
    for ($i = 0; $i < $n; $i++) {
        $last = $draw($src);
    }
    return $last;
}

function floatFile(string $file, bool $f32): void
{
    global $replayed;
    $eps = $f32 ? 2.0 ** -23 : 2.0 ** -52;
    $count = 0;
    foreach (Support::rows('tests/fixtures/' . $file) as $r) {
        $fn = $r[0];
        $tag = $file . ' ' . $fn . ' ' . $r[1] . ' ' . $r[2];
        $a = Support::doubles($r[2]);
        $seed = Support::part($r[1], 's', 0);
        $method = camelName($fn) . ($f32 ? 'F32' : '');
        $wantError = $r[3] !== '-';
        $replayed[$fn] = true;
        $count++;
        try {
            if ($fn === 'uniform_open') {
                $y = Sampling::{$method}(Support::u64(substr($r[1], 1)));
            } elseif ($fn === 'stratified' || $fn === 'latin_hypercube') {
                $n = (int) $a[0];
                $d = count($a) > 1 ? (int) $a[1] : 1;
                $out = array_fill(0, $n * $d, 0.0);
                $src = Support::splitMix64($seed);
                if ($fn === 'stratified') {
                    Sampling::{$method}($out, $src);
                } else {
                    $perm = array_fill(0, $n, 0);
                    Sampling::{$method}($n, $out, $perm, $src);
                }
                $y = $out[Support::part($r[1], 'i', 0)];
            } else {
                $y = lastOf($r[1], static fn (callable $s): float => Sampling::{$method}(...$a, ...[$s]), Support::splitMix64($seed));
            }
            if ($wantError) {
                Support::check(false, $tag . ': no error, wanted ' . $r[3]);
                continue;
            }
            $o = Support::number($r[4]);
            $bound = (float) $r[7] * $eps * (float) $r[6];
            $ok = $bound <= 0 ? pack('d', $y) === pack('d', $o) : abs($y - $o) <= $bound;
            if ($ok && $r[8] !== '-') {
                $x = Support::number($r[8]);
                $ok = abs($y - $x) <= $bound + abs($x - $o);
            }
            Support::check($ok, $tag . ': got ' . $y . ', expected ' . $o);
        } catch (SamplingException $e) {
            Support::check($wantError && errorMatches($r[3], $e), $tag . ': ' . $e->getMessage() . ' wanted ' . $r[3]);
        }
    }
    Support::check($count > 1000, $file . ': only ' . $count . ' rows');
}

function integers(): void
{
    global $replayed;
    $count = 0;
    foreach (Support::rows('tests/fixtures/integers.tsv') as $r) {
        $fn = $r[0];
        $tag = 'integers ' . $fn . ' ' . $r[1] . ' ' . $r[2];
        $seed = Support::part($r[1], 's', 0);
        $f32 = str_starts_with($r[1], 'f32/');
        $src = Support::splitMix64($seed);
        $wantError = $r[3] !== '-';
        $want = Support::longs($r[4]);
        $replayed[$fn === 'shuffle' ? 'shuffle_u64' : $fn] = true;
        $count++;
        try {
            $got = [];
            switch ($fn) {
                case 'splitmix64':
                    $got = [$src(), $src(), $src(), $src()];
                    break;
                case 'uniform_below':
                    $n = Support::u64($r[2]);
                    $got = [lastOf($r[1], static fn (callable $s): int => Sampling::uniformBelow($n, $s), $src)];
                    break;
                case 'shuffle':
                    $items = (int) $r[2] > 0 ? range(0, (int) $r[2] - 1) : [];
                    Sampling::shuffleU64($items, $src);
                    $got = $items;
                    break;
                case 'bernoulli':
                    $p = Support::number($r[2]);
                    $got = [lastOf($r[1], static fn (callable $s): int => ($f32 ? Sampling::bernoulliF32($p, $s) : Sampling::bernoulli($p, $s)) ? 1 : 0, $src)];
                    break;
                case 'geometric':
                    $p = Support::number($r[2]);
                    $got = [lastOf($r[1], static fn (callable $s): int => $f32 ? Sampling::geometricF32($p, $s) : Sampling::geometric($p, $s), $src)];
                    break;
                case 'bernoulli_ratio':
                    $nd = Support::longs($r[2]);
                    $got = [lastOf($r[1], static fn (callable $s): int => Sampling::bernoulliRatio($nd[0], $nd[1], $s) ? 1 : 0, $src)];
                    break;
                case 'choose_sorted':
                    $nk = Support::longs($r[2]);
                    $got = array_fill(0, $nk[1], 0);
                    Sampling::chooseSorted($nk[0], $got, $src);
                    break;
                case 'reservoir_offer':
                    $nk = Support::longs($r[2]);
                    $out = array_fill(0, $nk[1], 0);
                    $seen = 0;
                    for ($item = 0; $item < $nk[0]; $item++) {
                        Sampling::reservoirOffer($out, $seen, $item, $src);
                    }
                    $got = array_slice($out, 0, min($nk[0], $nk[1]));
                    break;
                case 'weighted_reservoir_offer':
                    $k = Support::part($r[1], 'k', 0);
                    $w = Support::doubles($r[2]);
                    $items = array_fill(0, $k, 0);
                    $keys = array_fill(0, $k, 0.0);
                    $len = 0;
                    foreach ($w as $i => $weight) {
                        if ($f32) {
                            Sampling::weightedReservoirOfferF32($items, $keys, $len, $i, $weight, $src);
                        } else {
                            Sampling::weightedReservoirOffer($items, $keys, $len, $i, $weight, $src);
                        }
                    }
                    $got = array_slice($items, 0, $len);
                    break;
                case 'alias_build':
                case 'alias_sample':
                    $weights = Support::longs($r[2]);
                    $m = count($weights);
                    $threshold = array_fill(0, $m, 0);
                    $alias = array_fill(0, $m, 0);
                    $work = array_fill(0, $m, 0);
                    $total = Sampling::aliasBuild($weights, $threshold, $alias, $work);
                    $got = $fn === 'alias_build'
                        ? [$total, ...$threshold, ...$alias]
                        : [lastOf($r[1], static fn (callable $s): int => Sampling::aliasSample($threshold, $alias, $total, $s), $src)];
                    break;
                default:
                    throw new InvalidArgumentException($fn);
            }
            if ($wantError) {
                Support::check(false, $tag . ': no error, wanted ' . $r[3]);
            } else {
                Support::check($got === $want, $tag . ': got ' . implode(',', $got) . ' expected ' . implode(',', $want));
            }
        } catch (SamplingException $e) {
            Support::check($wantError && errorMatches($r[3], $e), $tag . ': ' . $e->getMessage());
        }
    }
    Support::check($count > 450, 'integers: only ' . $count . ' rows');
}

function vonMises(): void
{
    global $replayed;
    $draws = 20000;
    $bound = 5.0 * 0.71 / sqrt($draws);
    $rows = 0;
    foreach (Support::rows('tests/fixtures/von_mises.tsv') as $c) {
        $k = (float) $c[1];
        $mean = (float) $c[2];
        $rng = Support::splitMix64(11);
        $sum = 0.0;
        for ($i = 0; $i < $draws; $i++) {
            $x = Sampling::vonMises(0.0, $k, $rng);
            Support::check($x > -M_PI - 1e-12 && $x <= M_PI, 'k ' . $k . ': ' . $x . ' out of range');
            $sum += cos($x);
        }
        Support::check(abs($sum / $draws - $mean) < $bound, 'k ' . $k . ': mean cos ' . $sum / $draws . ' expected ' . $mean);
        $rows++;
    }
    $replayed['von_mises'] = true;
    Support::check($rows >= 5, 'only ' . $rows . ' von Mises rows');
}

floatFile('values.tsv', false);
floatFile('values_f32.tsv', true);
integers();
vonMises();

$header = (string) file_get_contents(Support::root() . '/capi/include/ricemath_sampling.h');
preg_match_all('/\brm_sampling_(\w+)\(/', $header, $found);
$without = [];
foreach (array_unique($found[1]) as $base) {
    $plain = str_ends_with($base, '_f32') ? substr($base, 0, -4) : $base;
    if (!isset($replayed[$plain]) && $plain !== 'next_u64') {
        $without[$plain] = true;
    }
}
echo 'no replay data (no rows in the fixture files of tests/fixtures/): ' . implode(', ', array_keys($without)) . "\n";
Support::finish('replay');
