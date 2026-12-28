<?php

declare(strict_types=1);

require_once dirname(__DIR__) . '/src/Interp.php';

use RiceMath\Interp\End;
use RiceMath\Interp\ErrorKind;
use RiceMath\Interp\Extrapolate;
use RiceMath\Interp\Interp;
use RiceMath\Interp\InterpException;

function fail(string $text): never
{
    fwrite(STDERR, $text . "\n");
    exit(1);
}

set_error_handler(static function (int $severity, string $message, string $file, int $line): never {
    fail($message . ' in ' . $file . ':' . $line);
});

/** @param callable(): mixed $body */
function expect(ErrorKind $kind, string $label, callable $body): InterpException
{
    try {
        $body();
    } catch (InterpException $ex) {
        if ($ex->kind !== $kind) {
            fail($label . ': expected ' . $kind->name . ', got ' . $ex->kind->name);
        }

        return $ex;
    }
    fail($label . ': expected ' . $kind->name . ', got a value');
}

$equal = expect(ErrorKind::NOT_INCREASING, 'equal knots', static function (): void {
    Interp::pchipSlopes([0.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0, 1.0]);
});
if ($equal->field !== 'x') {
    fail('field is x, got ' . $equal->field);
}
if ($equal->index !== 2) {
    fail('index 2, got ' . $equal->index);
}
if ($equal->position < 0) {
    fail('position ' . $equal->position);
}
if (!str_contains($equal->getMessage(), 'NOT_INCREASING')) {
    fail($equal->getMessage());
}

expect(ErrorKind::TOO_FEW_POINTS, 'one point', static function (): void {
    Interp::akimaSlopes([0.0], [1.0]);
});
expect(ErrorKind::NOT_FINITE, 'nan value', static function (): void {
    Interp::checkValues([1.0, NAN]);
});
expect(ErrorKind::NOT_FINITE, 'nan value f32', static function (): void {
    Interp::checkValuesF32([1.0, NAN]);
});
expect(ErrorKind::LENGTH_MISMATCH, 'short y', static function (): void {
    Interp::makimaSlopes([0.0, 1.0, 2.0], [1.0, 2.0]);
});
expect(ErrorKind::OUTSIDE_GRID, 'outside', static function (): void {
    Interp::linearEval([0.0, 1.0], [1.0, 3.0], Extrapolate::Error, 5.0);
});
expect(ErrorKind::LENGTH_MISMATCH, 'short z', static function (): void {
    Interp::bilinear([0.0, 1.0], [0.0, 1.0], [1.0, 2.0, 3.0], 0.5, 0.5, Extrapolate::Error);
});
expect(ErrorKind::INVALID_INPUT, 'nan point', static function (): void {
    Interp::linearEval([0.0, 1.0], [1.0, 3.0], Extrapolate::EndPiece, NAN);
});

$slopes = Interp::cubicSplineSlopes([0.0, 1.0, 2.0, 3.0], [0.0, 1.0, 4.0, 9.0], End::natural());
if (count($slopes) !== 4) {
    fail('good call after errors');
}
if (Interp::errorKind(3 + 256) !== ErrorKind::NOT_FINITE) {
    fail('errorKind decodes a code');
}
if (Interp::version() === '') {
    fail('version');
}
if (Interp::errorKindName(3) === '') {
    fail('errorKindName');
}
if (Interp::statusName(0) === '') {
    fail('statusName');
}
echo "errors ok\n";
