<?php

declare(strict_types=1);

// Given invalid input, when called, then the exception holds the kind and the C detail, and later
// calls work. Given measured inputs, when called, then the value is the value of the plain call.

require __DIR__ . '/common.php';

use RiceMath\Extreme\ErrorKind;
use RiceMath\Extreme\Extreme;
use RiceMath\Extreme\ExtremeException;
use RiceMath\Extreme\Measured;

function t_throws(callable $call): ExtremeException
{
    try {
        $call();
    } catch (ExtremeException $error) {
        return $error;
    }
    t_fail('the call did not throw');
}

$error = t_throws(static fn() => Extreme::gevPdf(NAN, 0.0, 1.0, 0.0));
t_check($error->kind === ErrorKind::InvalidInput && $error->position === 0, 'kind and C position');
t_check($error->field() === 'x' && $error->reason() !== '', 'field and reason');
t_check(str_contains($error->getMessage(), 'InvalidInput') && str_contains($error->getMessage(), '"x"'), 'message');
t_check(array_keys($error->detail) === ['code', 'set', 'expected', 'found', 'index', 'expectedValue', 'foundValue', 'field', 'reason'], 'detail fields');
t_check($error->detail['code'] === $error->status, 'detail code is the status');

$error = t_throws(static fn() => Extreme::gevLogLikelihood([1.0, NAN], 0.0, 1.0, 0.0));
t_check($error->field() === 'data' && $error->reason() !== '', 'sample field');

$error = t_throws(static fn() => Extreme::gevReturnLevelVariance(100.0, 0.0, 1.0, 0.0, array_fill(0, 8, 0.0)));
t_check($error->kind === ErrorKind::InvalidArgument && str_contains($error->getMessage(), 'cov'), 'short cov');

$error = t_throws(static fn() => Extreme::hillEstimator([1.0, 2.0, 3.0], -1));
t_check($error->kind === ErrorKind::InvalidArgument && str_contains($error->getMessage(), 'k'), 'negative count');

$error = t_throws(static fn() => Extreme::gevPdfU(new Measured(0.5, -1.0), new Measured(0.0), new Measured(1.0), new Measured(0.1)));
t_check($error->kind === ErrorKind::InvalidStdDev && $error->field() === 'std_dev', 'invalid std_dev');

t_check(Extreme::gevCdf(0.0, 0.0, 1.0, 0.0) > 0.0, 'the library works after an error');
t_check(Extreme::errorKind(257) === ErrorKind::InvalidInput, 'encoded kind');
t_check(Extreme::errorKind(255) === ErrorKind::UnknownError, 'unknown kind');
t_check(Extreme::errorKindName(1) !== '' && Extreme::version() !== '', 'static strings');

// An empty sample has a non-null pointer: the C library rejects it, the wrapper does not crash.
t_throws(static fn() => Extreme::gevLogLikelihood([], 0.0, 1.0, 0.0));

// A result with a standard deviation, and its note.
$out = Extreme::gevPdfU(new Measured(0.5, 0.01), new Measured(0.0, 0.02), new Measured(1.0, 0.03), new Measured(0.1, 0.01));
t_check($out->value === Extreme::gevPdf(0.5, 0.0, 1.0, 0.1), 'value equals the plain call');
t_check($out->stdDev > 0.0 && is_finite($out->stdDev) && $out->isAvailable() && $out->note === 0, 'std_dev');
$prop = Extreme::gevPdfPropagate([0.5, 0.0, 1.0, 0.1], [0.01, 0.02, 0.03, 0.01]);
t_check(abs($prop->outputs[0]->stdDev - $out->stdDev) <= 1e-12, 'propagate equals the measured call');
$var = 0.0;
$sd = [0.01, 0.02, 0.03, 0.01];
foreach ($sd as $i => $s) {
    $var += $prop->partial(0, $i) ** 2 * $s ** 2;
}
t_check(abs(sqrt($var) - $prop->outputs[0]->stdDev) <= 1e-12 * $out->stdDev, 'gradient rule');
$corr = Extreme::gevPdfPropagate([0.5, 0.0, 1.0, 0.1], $sd, [[1, 0.5, 0, 0], [0.5, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]);
t_check($corr->outputs[0]->stdDev !== $prop->outputs[0]->stdDev, 'correlation changes std_dev');
t_throws(static fn() => Extreme::gevPdfPropagate([0.5, 0.0, 1.0, 0.1], $sd, [[1]]));

// Every measured form with exact inputs gives the value of the plain call.
$sample = ['x' => 0.5, 'loc' => 0.0, 'scale' => 1.0, 'shape' => 0.1, 'p' => 0.5, 'period' => 100.0,
    'rate' => 0.5, 'threshold' => 0.0, 'level' => 2.0];
$header = t_headers();
$compared = 0;
foreach ($header as $name => $params) {
    if (!str_ends_with($name, '_u')) {
        continue;
    }
    $plain = substr($name, 0, -2);
    $inputs = array_values(array_filter($params, static fn($p) => str_starts_with($p[0], 'rm_measured') && !str_contains($p[0], '*')));
    $values = array_map(static fn($p) => $sample[$p[1]], $inputs);
    if ($plain === 'gev_return_period' || $plain === 'gpd_return_period') {
        $values[0] = 15.0;
    }
    try {
        $want = Extreme::{t_camel($plain)}(...$values);
    } catch (ExtremeException) {
        continue;
    }
    $got = Extreme::{t_camel($name)}(...array_map(static fn($v) => Measured::exact($v), $values));
    $got2 = Extreme::{t_camel($plain . '_propagate')}($values, array_fill(0, count($values), 0.0));
    $wantList = is_float($want) ? [$want] : array_values(is_array($want) ? $want : get_object_vars($want));
    $gotList = is_array($got) ? array_values($got) : [$got];
    $wantList = array_slice($wantList, 0, count($gotList)); // L-moments: t3 has no measured form
    t_check(count($wantList) === count($gotList) && count($gotList) === count($got2->outputs), "outputs of $name");
    foreach ($wantList as $i => $w) {
        t_check(t_same_bits((float) $w, $gotList[$i]->value), "measured value of $name component $i");
        t_check(t_same_bits((float) $w, $got2->outputs[$i]->value), "propagate value of $name component $i");
        t_check($gotList[$i]->stdDev === 0.0 || is_nan($gotList[$i]->stdDev), "exact input gives std_dev 0: $name");
    }
    $compared++;
}
t_check($compared > 20, "too few measured forms compared: $compared");
t_check(Extreme::noteText(1) !== '' && Extreme::noteText(2) !== '', 'note text');
echo "errors: detail fields, recovery and $compared measured forms passed\n";
