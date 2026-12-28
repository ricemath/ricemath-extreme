<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. A failed check ends the program with exit code 1.

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    // Any warning, notice or deprecation is a failure: the package must run with no message.
    throw new ErrorException($message, 0, $level, $file, $line);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Extreme\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

function t_root(): string
{
    return dirname(__DIR__, 2);
}

function t_fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

function t_check(bool $condition, string $message): void
{
    if (!$condition) {
        t_fail($message);
    }
}

function t_camel(string $snake): string
{
    $parts = explode('_', $snake);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

/**
 * The functions of the C header text: name (without the prefix) => list of [type, name].
 *
 * @return array<string, list<array{string, string}>>
 */
function t_header_functions(string $text): array
{
    $found = [];
    foreach (explode("\n", $text) as $line) {
        if (preg_match('/^(?:int32_t |const char \*)rm_extreme_(\w+)\((.*)\);$/', $line, $m) !== 1) {
            continue;
        }
        $params = [];
        if (trim($m[2]) !== '' && trim($m[2]) !== 'void') {
            foreach (explode(', ', $m[2]) as $argument) {
                preg_match('/^(.*?)(\w+)$/', trim($argument), $p);
                $params[] = [trim($p[1]), $p[2]];
            }
        }
        $found[$m[1]] = $params;
    }
    return $found;
}

/** @return array<string, list<array{string, string}>> */
function t_headers(): array
{
    $all = [];
    foreach (['ricemath_extreme.h', 'ricemath_extreme_uncertain.h'] as $file) {
        $path = t_root() . '/capi/include/' . $file;
        $all += t_header_functions((string) file_get_contents($path));
    }
    return $all;
}

/** The names that the wrapper does not cover on purpose: name => reason. */
function t_not_in_package(): array
{
    $path = dirname(__DIR__) . '/not-in-this-package.tsv';
    $list = [];
    foreach (is_file($path) ? file($path, FILE_IGNORE_NEW_LINES) : [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $fields = explode("\t", $line, 2);
        t_check(count($fields) === 2 && trim($fields[1]) !== '', "not-in-this-package.tsv: no reason: $line");
        $list[$fields[0]] = $fields[1];
    }
    return $list;
}

/** Decode a comma-separated list of 64-bit hex words to doubles. */
function t_decode(string $text): array
{
    if ($text === '') {
        return [];
    }
    return array_map(
        static fn(string $w): float => unpack('E', hex2bin(str_pad($w, 16, '0', STR_PAD_LEFT)))[1],
        explode(',', $text),
    );
}

function t_same_bits(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('d', $a) === pack('d', $b);
}
