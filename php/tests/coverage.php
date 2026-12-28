<?php

declare(strict_types=1);

use RiceMath\Sampling\Sampling;
use RiceMath\Sampling\Tests\Support;

require __DIR__ . '/Support.php';

function camelName(string $snake): string
{
    $parts = explode('_', $snake);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

$header = (string) file_get_contents(Support::root() . '/capi/include/ricemath_sampling.h');
$reasons = [];
foreach (file(Support::root() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $cols = explode("\t", $line);
    if ($line !== '' && $line[0] !== '#' && count($cols) === 2 && strlen(trim($cols[1])) > 10) {
        $reasons[$cols[0]] = $cols[1];
    }
}
preg_match_all('/\b(rm_sampling_\w+)\(/', $header, $found);
$names = array_values(array_unique($found[1]));
Support::check(count($names) > 0, 'the header lists no function');
foreach ($names as $c) {
    if ($c === 'rm_sampling_next_u64') {
        continue;
    }
    $base = substr($c, strlen('rm_sampling_'));
    $name = str_ends_with($base, '_f32') ? camelName(substr($base, 0, -4)) . 'F32' : camelName($base);
    $has = method_exists(Sampling::class, $name);
    Support::check($has || isset($reasons[$c]), $c . ' has no PHP method ' . $name . ' and no line in php/not-in-this-package.tsv');
}
Support::finish('coverage');
