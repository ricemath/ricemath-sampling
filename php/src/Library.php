<?php

declare(strict_types=1);

namespace RiceMath\Sampling;

use FFI;

/** Loads the C library and turns its error codes into exceptions. */
final class Library
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the name of the library file for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_sampling_capi.dll',
            'Darwin' => 'libricemath_sampling_capi.dylib',
            default => 'libricemath_sampling_capi.so',
        };
    }

    /**
     * Return the places to try, in order: the variable RICEMATH_SAMPLING_LIB, the folder lib/
     * of the package, then the name alone (the search of the system).
     *
     * @return list<string>
     */
    public static function candidates(?string $variable = null, ?string $libDir = null): array
    {
        $variable ??= getenv('RICEMATH_SAMPLING_LIB') ?: '';
        $libDir ??= dirname(__DIR__) . '/lib';
        $list = [];
        if ($variable !== '') {
            $list[] = $variable;
        }
        $list[] = $libDir . '/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load(self::candidates());
    }

    /**
     * Load the first library of the list that works.
     *
     * @param list<string> $candidates
     */
    public static function load(array $candidates): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new SamplingException(ErrorKind::Library, 'the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach ($candidates as $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new SamplingException(
            ErrorKind::Library,
            'the C library was not found; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_SAMPLING_LIB to the full path of the file, and set ffi.enable.',
        );
    }

    /** Copy a PHP list to a new C array; an empty list gives an array of 1 so the pointer is not null. */
    public static function toC(FFI $ffi, string $type, array $values): \FFI\CData
    {
        $n = count($values);
        $c = $ffi->new($type . '[' . max($n, 1) . ']');
        $i = 0;
        foreach ($values as $v) {
            $c[$i++] = $v;
        }
        return $c;
    }

    /** Copy a C array of n values to a PHP list. */
    public static function fromC(\FFI\CData $c, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $c[$i];
        }
        return $out;
    }

    /** Throw the exception of the source, or the error of the library, when the call failed. */
    public static function finish(int $code, \FFI\CData $detail, ?SourceState $state): void
    {
        if ($state !== null && $state->error !== null) {
            throw $state->error;
        }
        if ($code === 0) {
            return;
        }
        $ffi = self::ffi();
        $set = $detail->set;
        $info = new ErrorDetail(
            $code,
            FFI::string($detail->field),
            FFI::string($detail->reason),
            ($set & 1) !== 0 ? $detail->expected : null,
            ($set & 2) !== 0 ? $detail->found : null,
            ($set & 4) !== 0 ? $detail->index : null,
            ($set & 8) !== 0 ? $detail->expected_value : null,
            ($set & 16) !== 0 ? $detail->found_value : null,
        );
        $kind = ErrorKind::fromNumber($ffi->rm_sampling_error_kind($code));
        $text = FFI::string($ffi->rm_sampling_error_kind_name($code));
        $message = $text . ($info->field !== '' ? ' in ' . $info->field : '') . ': ' . $info->reason;
        throw new SamplingException($kind, $message, $info);
    }
}
