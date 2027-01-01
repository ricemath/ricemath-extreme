<?php

declare(strict_types=1);

// Given the replay data of the Java tests, when replayed, then each result has the same bits.
// Usage: php replay.php <replay data file>

require __DIR__ . '/common.php';

use RiceMath\Extreme\Extreme;
use RiceMath\Extreme\ExtremeException;

$file = $argv[1] ?? t_fail('usage: replay.php <replay data file>');
$catalog = (string) file_get_contents(t_root() . '/wasm/src/lib.rs');
$catalog = explode('];', explode('pub const FUNCTION_NAMES:', $catalog, 2)[1], 2)[0];
preg_match_all('/c"(\w+)"/', $catalog, $found);
$names = $found[1];
$header = t_headers();

/** Map the stream values to the arguments of a call: numbers and cov first, data last. */
function t_arguments(array $params, array $values, bool $narrow): array
{
    $args = [];
    $data = null;
    $offset = 0;
    foreach ($params as [$type, $name]) {
        if (str_starts_with($name, 'out') || $name === 'detail' || $name === 'data_len') {
            continue;
        }
        if ($name === 'data') {
            $args[] = null;
            $data = count($args) - 1;
        } elseif ($name === 'cov') {
            $args[] = array_slice($values, $offset, 9);
            $offset += 9;
        } else {
            $args[] = $type === 'size_t' ? (int) $values[$offset++] : (float) $values[$offset++];
        }
    }
    if ($data !== null) {
        $args[$data] = array_slice($values, $offset);
    } else {
        t_check($offset === count($values), 'unused stream values');
    }
    return $args;
}

/** Flatten a result to a list of floats. */
function t_flatten(mixed $value): array
{
    if (is_int($value) || is_float($value)) {
        return [(float) $value];
    }
    if (is_array($value)) {
        return array_map('floatval', array_values($value));
    }
    return array_map('floatval', array_values(get_object_vars($value)));
}

$seen = [];
$count = 0;
$end = -1;
foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
    t_check($end === -1, 'row after END');
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
        continue;
    }
    $fields = explode("\t", $line);
    t_check(count($fields) === 8 && $fields[0] === 'R', 'invalid replay row');
    $narrow = $fields[1] === 'f32';
    t_check($narrow || $fields[1] === 'f64', 'bad width');
    $base = $names[(int) $fields[2]] . ($narrow ? '_f32' : '');
    t_check(isset($header[$base]), "the header has no function $base");
    $method = t_camel($base);
    t_check(method_exists(Extreme::class, $method), "no method $method");
    $seen[$base] = true;
    $status = (int) $fields[6];
    try {
        $actual = t_flatten(Extreme::$method(...t_arguments($header[$base], t_decode($fields[4]), $narrow)));
        t_check($status === 0, "an error was expected: $line");
        $expected = t_decode($fields[5]);
        t_check(count($actual) === count($expected), "result length: $base {$fields[3]}");
        foreach ($expected as $i => $want) {
            t_check(t_same_bits($actual[$i], $want), "result bits: $base {$fields[3]} component $i");
        }
    } catch (ExtremeException $error) {
        t_check($status !== 0, "unexpected error for $base {$fields[3]}: " . $error->getMessage());
        t_check($error->status === $status, "status $base {$fields[3]}: got {$error->status}, want $status");
        $field = $error->field() === '' ? '-' : $error->field();
        t_check($field === $fields[7], "field $base {$fields[3]}: got $field, want {$fields[7]}");
        t_check($error->reason() !== '', 'missing reason');
    }
    $count++;
}
t_check($end === $count && $count > 1000, "missing or wrong END ($end, $count rows)");
foreach ($names as $name) {
    t_check(isset($seen[$name]) && isset($seen[$name . '_f32']), "replay must cover both widths of $name");
}
// A function with no replay data is named here with the reason. It is not a failure.
$none = [];
$reasons = t_not_in_package();
foreach (array_keys($header) as $name) {
    // The number forms of this language come with their own task.
    if (isset($reasons[$name])) {
        continue;
    }
    if (!isset($seen[$name]) && !in_array($name, ['version', 'error_kind', 'error_kind_name', 'note_text'], true)) {
        $none[] = $name;
    }
}
if ($none !== []) {
    echo 'NO-REPLAY-DATA: the replay data has no row for these ' . count($none)
        . " functions (measured forms: errors.php compares them with the plain calls): "
        . implode(' ', $none) . "\n";
}
echo "replay: $count rows, equal bits\n";
