<?php

declare(strict_types=1);

// Given the loader order (RICEMATH_EXTREME_LIB, php/lib/, the system search), when a place fails,
// then the next place is tried and the exception names each place. Runs child PHP processes.

require __DIR__ . '/common.php';

$library = getenv('RICEMATH_EXTREME_LIB');
t_check(is_string($library) && is_file($library), 'RICEMATH_EXTREME_LIB must name the built library');
$child = static function (array $env, string $code): array {
    $script = 'require ' . var_export(__DIR__ . '/common.php', true) . '; ' . $code;
    $line = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($script) . ' 2>&1';
    $names = ['RICEMATH_EXTREME_LIB', 'LD_LIBRARY_PATH'];
    $saved = array_map('getenv', $names);
    foreach ($names as $name) {
        isset($env[$name]) ? putenv("$name={$env[$name]}") : putenv($name);
    }
    exec($line, $output, $code);
    foreach ($names as $i => $name) {
        $saved[$i] === false ? putenv($name) : putenv("$name={$saved[$i]}");
    }
    return [$code, implode("\n", $output)];
};
$try = 'echo RiceMath\Extreme\Extreme::version();';

[$code, $text] = $child(['RICEMATH_EXTREME_LIB' => $library], $try);
t_check($code === 0 && preg_match('/^\d+\.\d+\.\d+/', $text) === 1, "the variable is used first: $text");

$bogus = '/nonexistent/folder/libricemath_extreme_capi.so';
[$code, $text] = $child(['RICEMATH_EXTREME_LIB' => $bogus, 'LD_LIBRARY_PATH' => dirname($library)], $try);
t_check($code === 0 && preg_match('/^\d+\.\d+\.\d+/', $text) === 1, "the system search is the last place: $text");

[$code, $text] = $child(['RICEMATH_EXTREME_LIB' => $bogus], $try);
t_check($code !== 0, 'the load must fail when no place has the library');
t_check(str_contains($text, 'Tried:') && str_contains($text, $bogus), 'the exception names the variable path');
t_check(str_contains($text, 'php/lib/libricemath_extreme_capi.so') || str_contains($text, 'php\\lib\\'), 'the exception names php/lib');
t_check(substr_count($text, 'libricemath_extreme_capi.so') >= 3, 'the exception names all three places');
echo "loader: order and error text passed\n";
