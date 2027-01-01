<?php

declare(strict_types=1);

use RiceMath\Sampling\Tests\Support;

require __DIR__ . '/Support.php';

$page = (string) file_get_contents(Support::root() . '/php/README.md');
Support::check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
Support::check(str_contains($page, '## Release notes'), 'no release notes');

$header = (string) file_get_contents(Support::root() . '/capi/include/ricemath_sampling.h');
preg_match_all('/\brm_sampling_(\w+)\(/', $header, $found);
foreach (array_unique($found[1]) as $base) {
    $plain = str_ends_with($base, '_f32') ? substr($base, 0, -4) : $base;
    if ($plain === 'next_u64' || in_array($plain, ['error_kind', 'error_kind_name', 'version'], true)) {
        continue;
    }
    // The number forms of this language come with their own task.
    $formBase = preg_replace('/_(ratio|i64)$/', '', $plain);
    $parts = explode('_', (string) $formBase);
    $method = $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    if ($formBase !== $plain && method_exists(\RiceMath\Sampling\Sampling::class, $method)) {
        continue;
    }
    $parts = explode('_', $plain);
    $name = $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    Support::check(str_contains($page, '`' . $name . '`'), 'the table of the page has no line for ' . $name);
}

if (preg_match('/```php\n(.*?)\n```\n\nIt prints:\n\n```text\n(.*?)\n```/s', $page, $m) !== 1) {
    Support::check(false, 'the page has no example with its output');
    Support::finish('page');
}
$dir = Support::root() . '/target/php/example';
if (!is_dir($dir . '/vendor')) {
    mkdir($dir . '/vendor', 0777, true);
}
file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire " . var_export(Support::root() . '/php/src/autoload.php', true) . ";\n");
file_put_contents($dir . '/example.php', $m[1] . "\n");
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($dir . '/example.php') . ' 2>&1';
$output = shell_exec($cmd);
Support::check(rtrim((string) $output) === rtrim($m[2]), "the example prints:\n" . $output . "but the page says:\n" . $m[2]);
Support::finish('page');
