<?php

declare(strict_types=1);

require_once __DIR__ . '/../src/Interp.php';

use RiceMath\Interp\ErrorKind;
use RiceMath\Interp\Extrapolate;
use RiceMath\Interp\Interp;
use RiceMath\Interp\InterpException;

$x = [0.0, 1.0, 2.0, 3.0];
$y = [0.0, 1.0, 4.0, 9.0];
$d = Interp::pchipSlopes($x, $y);
$e = Interp::cubicEval($x, $y, $d, Extrapolate::Error, 1.5);
echo 'value at 1.5: ' . number_format($e->value, 4, '.', '') . "\n";
$area = Interp::cubicIntegral($x, $y, $d, Extrapolate::Error, 0.0, 3.0);
echo 'area from 0 to 3: ' . number_format($area, 4, '.', '') . "\n";
try {
    Interp::cubicEval($x, $y, $d, Extrapolate::Error, 5.0);
} catch (InterpException $ex) {
    echo 'kind: ' . $ex->kind->name . "\n";
    $flag = $ex->kind === ErrorKind::OUTSIDE_GRID ? 'true' : 'false';
    echo 'is outside grid: ' . $flag . "\n";
}
