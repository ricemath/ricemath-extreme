<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/**
 * Helpers of the generated methods and the loader of the C library.
 *
 * @internal
 */
final class Support
{
    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** The file name of the C library on this system. */
    public static function libraryFile(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_extreme_capi.dylib',
            'Windows' => 'ricemath_extreme_capi.dll',
            default => 'libricemath_extreme_capi.so',
        };
    }

    /** The places to try, in order: RICEMATH_EXTREME_LIB, php/lib/, the system search. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_EXTREME_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR
            . self::libraryFile();
        $list[] = self::libraryFile();
        return $list;
    }

    /** Return the FFI object of the C library. Load it on the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    /** Forget the loaded library (for tests of the loader). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ExtremeException(
                ErrorKind::LibraryNotFound,
                'The PHP extension ffi is not loaded. Set ffi.enable=1 (or "preload") in php.ini.',
            );
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new ExtremeException(
            ErrorKind::LibraryNotFound,
            'The C library was not loaded. Tried: ' . implode('; ', $tried),
        );
    }

    /** Make a zeroed error detail struct (an array of one). */
    public static function detail(\FFI $ffi): \FFI\CData
    {
        return $ffi->new('rm_extreme_error_detail[1]');
    }

    /** Throw the exception of a C status when the status is not 0. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status !== 0) {
            throw ExtremeException::fromCall($status, $detail[0]);
        }
    }

    /** Check that a count is not negative. */
    public static function count(int $value, string $name): void
    {
        if ($value < 0) {
            throw ExtremeException::argument("`$name` must not be negative");
        }
    }

    /** Copy a list of numbers to a C array. The array has at least one element. */
    public static function array(
        \FFI $ffi,
        string $type,
        array $values,
        string $name,
        ?int $exact,
    ): \FFI\CData {
        $n = count($values);
        if ($exact !== null && $n !== $exact) {
            throw ExtremeException::argument("`$name` needs exactly $exact numbers, got $n");
        }
        $c = $ffi->new($type . '[' . max(1, $n) . ']');
        $i = 0;
        foreach ($values as $value) {
            if (!is_int($value) && !is_float($value)) {
                throw ExtremeException::argument("`$name` must hold only numbers");
            }
            $c[$i++] = (float) $value;
        }
        return $c;
    }

    /** Copy a square correlation matrix (a list of rows) to a C array, or return null. */
    public static function matrix(\FFI $ffi, string $type, ?array $rows, int $n): ?\FFI\CData
    {
        if ($rows === null) {
            return null;
        }
        if (count($rows) !== $n) {
            throw ExtremeException::argument("`correlation` must be square with $n rows");
        }
        $flat = [];
        foreach ($rows as $row) {
            if (!is_array($row) || count($row) !== $n) {
                throw ExtremeException::argument("`correlation` must be square with $n rows");
            }
            array_push($flat, ...array_values($row));
        }
        return self::array($ffi, $type, $flat, 'correlation', $n * $n);
    }

    /** Make a C measured number from a Measured object. */
    public static function measured(\FFI $ffi, string $type, Measured $m): \FFI\CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Read a C measured result. */
    public static function measuredOut(\FFI\CData $c): MeasuredOut
    {
        return new MeasuredOut($c->value, $c->std_dev, $c->note);
    }

    /** Read the first n numbers of a C array. */
    public static function list(\FFI\CData $c, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $c[$i];
        }
        return $out;
    }

    /** Read a C struct of fitted parameters. */
    public static function params(\FFI\CData $c): Params
    {
        return new Params($c->loc, $c->scale, $c->shape);
    }

    /** Read a C struct of L-moments. */
    public static function lMoments(\FFI\CData $c): LMoments
    {
        return new LMoments($c->l1, $c->l2, $c->l3, $c->t3);
    }
}
