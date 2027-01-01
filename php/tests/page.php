<?php

declare(strict_types=1);

// Given php/README.md, when checked, then the package is not "in preparation", the table has a
// line for each function of the headers, and no claim names a package index.
// With the argument "extract <folder>" it writes the example and its output from the page.

require __DIR__ . '/common.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');

if (($argv[1] ?? '') === 'extract') {
    $folder = $argv[2] ?? t_fail('usage: page.php extract <folder>');
    t_check(preg_match('/```php\n(.*?)```/s', $page, $code) === 1, 'the page has no php example');
    t_check(preg_match('/```text\n(.*?)```/s', $page, $text) === 1, 'the page has no output block');
    file_put_contents("$folder/example.php", $code[1]);
    file_put_contents("$folder/example.expected", $text[1]);
    exit(0);
}

t_check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
foreach (['## Install', '## Read an error', '## Release notes', 'ffi.enable', 'preload', '## Functions'] as $needle) {
    t_check(str_contains($page, $needle), "the page lacks: $needle");
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $banned) {
    t_check(!str_contains($page, $banned), "the page must not name: $banned");
}
$start = strpos($page, '<!-- BEGIN GENERATED function table');
$stop = strpos($page, '<!-- END GENERATED function table -->');
t_check($start !== false && $stop !== false && $start < $stop, 'the page lacks the function table');
$table = substr($page, $start, $stop - $start);
$stems = [];
foreach (array_keys(t_headers()) as $name) {
    $stem = $name;
    while (preg_match('/_(propagate|u|f32)$/', $stem) === 1 && !in_array($stem, ['error_kind_name'], true)) {
        $stem = (string) preg_replace('/_(propagate|u|f32)$/', '', $stem);
    }
    $stems[$stem] = true;
}
$reasons = t_not_in_package();
foreach (array_keys($stems) as $stem) {
    if (in_array($stem, ['version', 'error_kind', 'error_kind_name', 'note_text'], true)) {
        continue;
    }
    $cell = '| `' . t_camel($stem) . '` |';
    t_check(str_contains($table, $cell) || isset($reasons[$stem]), "the table has no line for $stem");
}
foreach (array_keys(t_headers()) as $name) {
    // The number forms of this language come with their own task.
    if (!isset($reasons[$name]) && !in_array($name, ['version', 'error_kind', 'error_kind_name', 'note_text'], true)) {
        t_check(str_contains($table, '`' . t_camel($name) . '`'), "the table does not name " . t_camel($name));
    }
}
echo 'page: table with ' . count($stems) . " lines\n";
