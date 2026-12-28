<?php

declare(strict_types=1);

namespace RiceMath\Sampling\Tests;

require_once dirname(__DIR__) . '/src/autoload.php';

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new \ErrorException($text, 0, $no, $file, $line);
});

/** Helpers of the plain PHP tests: the test generator, the table reader and the failure list. */
final class Support
{
    /** @var list<string> */
    public static array $failures = [];

    public static function root(): string
    {
        return dirname(__DIR__, 2);
    }

    public static function check(bool $condition, string $message): void
    {
        if (!$condition) {
            self::$failures[] = $message;
        }
    }

    public static function finish(string $name): never
    {
        if (self::$failures === []) {
            echo $name, ": ok\n";
            exit(0);
        }
        echo $name, ': ', count(self::$failures), " failures\n";
        foreach (array_slice(self::$failures, 0, 20) as $line) {
            echo $line, "\n";
        }
        exit(1);
    }

    /** @return list<list<string>> The rows of a table file, without comments and header. */
    public static function rows(string $relative): array
    {
        $out = [];
        foreach (file(self::root() . '/' . $relative, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
            if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function' . "\t")) {
                continue;
            }
            $out[] = explode("\t", $line);
        }
        return $out;
    }

    /** Read an unsigned 64-bit number; a value above PHP_INT_MAX wraps to a negative int. */
    public static function u64(string $text): int
    {
        $v = 0;
        foreach (str_split($text) as $ch) {
            $lo = ($v & 0xFFFFFFFF) * 10 + (int) $ch;
            $hi = ((($v >> 32) & 0xFFFFFFFF) * 10 + ($lo >> 32)) & 0xFFFFFFFF;
            $v = ($hi << 32) | ($lo & 0xFFFFFFFF);
        }
        return $v;
    }

    public static function number(string $text): float
    {
        return match ($text) {
            'nan' => NAN,
            'inf' => INF,
            '-inf' => -INF,
            default => (float) $text,
        };
    }

    /** @return list<float> */
    public static function doubles(string $list): array
    {
        return ($list === '-' || $list === '') ? [] : array_map(self::number(...), explode(',', $list));
    }

    /** @return list<int> */
    public static function longs(string $list): array
    {
        return ($list === '-' || $list === '') ? [] : array_map(self::u64(...), explode(',', $list));
    }

    /** Return the number after the letter of a variant part, for example 7 for "s7". */
    public static function part(string $variant, string $letter, int $fallback): int
    {
        foreach (explode('/', $variant) as $p) {
            if (strlen($p) > 1 && $p[0] === $letter && ctype_digit(substr($p, 1))) {
                return self::u64(substr($p, 1));
            }
        }
        return $fallback;
    }

    /** Add two 64-bit numbers and wrap. */
    public static function add64(int $a, int $b): int
    {
        $lo = ($a & 0xFFFFFFFF) + ($b & 0xFFFFFFFF);
        $hi = (($a >> 32) & 0xFFFFFFFF) + (($b >> 32) & 0xFFFFFFFF) + ($lo >> 32);
        return (($hi & 0xFFFFFFFF) << 32) | ($lo & 0xFFFFFFFF);
    }

    private static function mul32lo(int $x, int $y): int
    {
        $low = ($x & 0xFFFF) * $y;
        $high = (((($x >> 16) & 0xFFFF) * $y) & 0xFFFF) << 16;
        return ($low + $high) & 0xFFFFFFFF;
    }

    /** Multiply two 64-bit numbers and wrap. */
    public static function mul64(int $a, int $b): int
    {
        $al = $a & 0xFFFFFFFF;
        $ah = ($a >> 32) & 0xFFFFFFFF;
        $bl = $b & 0xFFFFFFFF;
        $bh = ($b >> 32) & 0xFFFFFFFF;
        $low = self::add64((($al >> 16) * $bl) << 16, ($al & 0xFFFF) * $bl);
        $cross = (self::mul32lo($ah, $bl) + self::mul32lo($al, $bh)) & 0xFFFFFFFF;
        return self::add64($low, $cross << 32);
    }

    /** The SplitMix64 generator that the fixtures of this repository use. */
    public static function splitMix64(int $seed): \Closure
    {
        $state = $seed;
        return static function () use (&$state): int {
            $state = self::add64($state, self::u64('11400714819323198485'));
            $z = $state;
            $z = self::mul64($z ^ (($z >> 30) & 0x3FFFFFFFF), self::u64('13787848793156543929'));
            $z = self::mul64($z ^ (($z >> 27) & 0x1FFFFFFFFF), self::u64('10723151780598845931'));
            return $z ^ (($z >> 31) & 0x1FFFFFFFF);
        };
    }
}
