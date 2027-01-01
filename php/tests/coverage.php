<?php

declare(strict_types=1);

// Given the C headers, when read now, then each function has a wrapper call or a line in
// not-in-this-package.tsv. The names come from the headers when the test runs.

require __DIR__ . '/common.php';

use RiceMath\Extreme\Extreme;

/**
 * Return the names that have no call in the source and no reason line.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function t_uncovered(array $names, string $source, array $reasons): array
{
    $missing = [];
    foreach ($names as $name) {
        if (!str_contains($source, '->rm_extreme_' . $name . '(') && !isset($reasons[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = array_keys(t_headers());
t_check($names !== [], 'the headers hold no function');

// A header with a function that has no PHP call must fail and name the function.
$fake = t_uncovered(['gev_pdf', 'gev_new_call'], "Support::check(\$ffi->rm_extreme_gev_pdf(\$x), \$d);", []);
t_check($fake === ['gev_new_call'], 'the coverage check must name a function without a call');
t_check(t_uncovered(['gev_new_call'], '', ['gev_new_call' => 'reason']) === [], 'a reason line covers');

$source = (string) file_get_contents(dirname(__DIR__) . '/src/Extreme.php');
$reasons = t_not_in_package();
foreach (array_keys($reasons) as $name) {
    t_check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
    if (preg_match('/_(ratio|i64)$/', $name) === 1) {
        // The number forms of this language come with their own task.
        $plain = (string) preg_replace('/_(ratio|i64)$/', '', $name);
        t_check(in_array($plain, $names, true) && str_contains($source, '->rm_extreme_' . $plain . '('),
            "number form $name has no plain PHP call");
    }
}
$missing = t_uncovered($names, $source, $reasons);
t_check($missing === [], 'no PHP call and no reason line for: ' . implode(', ', $missing));

$declarations = (string) file_get_contents(dirname(__DIR__) . '/src/declarations.h');
foreach ($names as $name) {
    if (isset($reasons[$name])) {
        continue;
    }
    t_check(str_contains($declarations, "rm_extreme_$name("), "declarations.h lacks $name");
    t_check(method_exists(Extreme::class, t_camel($name)), "Extreme has no method " . t_camel($name));
}
echo 'coverage: ' . count($names) . ' header functions, ' . count($reasons) . " with a reason line\n";
