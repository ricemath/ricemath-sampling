<?php

declare(strict_types=1);

use RiceMath\Sampling\ErrorKind;
use RiceMath\Sampling\Library;
use RiceMath\Sampling\Sampling;
use RiceMath\Sampling\SamplingException;
use RiceMath\Sampling\Tests\Support;

require __DIR__ . '/Support.php';

$list = Library::candidates('/x/variable.so', '/x/lib');
Support::check($list[0] === '/x/variable.so', 'the variable is not first');
Support::check($list[1] === '/x/lib/' . Library::fileName(), 'the folder lib is not second');
Support::check($list[2] === Library::fileName(), 'the system search is not last');
Support::check(count(Library::candidates('', '/x/lib')) === 2, 'an empty variable is used');

try {
    Library::load(['/no/such/dir/lib.so', '/no/such/other.so']);
    Support::check(false, 'a missing library gave no error');
} catch (SamplingException $e) {
    Support::check($e->kind === ErrorKind::Library, 'kind ' . $e->kind->name);
    Support::check(
        str_contains($e->getMessage(), '/no/such/dir/lib.so') && str_contains($e->getMessage(), '/no/such/other.so'),
        'the message does not name what was tried: ' . $e->getMessage(),
    );
}
Support::check(preg_match('/^\d+\.\d+\.\d+/', Sampling::version()) === 1, 'version ' . Sampling::version());
Support::finish('loader');
