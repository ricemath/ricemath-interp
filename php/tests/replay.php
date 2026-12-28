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

function norm(string $text): string
{
    return strtolower(str_replace('_', '', $text));
}

function num(string $text): float
{
    $lower = strtolower($text);
    if ($lower === 'nan') {
        return NAN;
    }
    if ($lower === 'inf' || $lower === '+inf') {
        return INF;
    }
    if ($lower === '-inf') {
        return -INF;
    }
    if (!is_numeric($text)) {
        throw new RuntimeException('unreadable number ' . $text);
    }

    return (float) $text;
}

/** @return list<float>|null */
function num_list(string $text): ?array
{
    if ($text === '-') {
        return null;
    }
    $out = [];
    foreach (explode(',', $text) as $part) {
        $out[] = num($part);
    }

    return $out;
}

/** @return list<array<string, string>> */
function read_rows(string $path): array
{
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail('cannot read ' . $path);
    }
    $header = null;
    $rows = [];
    foreach ($lines as $line) {
        if ($line === '' || str_starts_with($line, '#')) {
            continue;
        }
        $cells = explode("\t", $line);
        if ($header === null) {
            $header = $cells;
            continue;
        }
        $row = [];
        foreach ($header as $i => $name) {
            $row[$name] = $cells[$i] ?? '';
        }
        $rows[] = $row;
    }

    return $rows;
}

function near(string $what, float $got, float $want, float $k, float $eps, float $scale): void
{
    $tol = $k * $eps * $scale;
    if (!(abs($got - $want) <= $tol)) {
        fail($what . ': got ' . $got . ', want ' . $want . ', tolerance ' . $tol);
    }
}

/** @param array<string, string> $row */
function matches(string $what, string $err, InterpException $ex): void
{
    if ($err === '-') {
        fail($what . ': unexpected error ' . $ex->kind->name . ' ' . $ex->field);
    }
    $parts = explode(':', $err);
    if (norm($parts[0]) !== norm($ex->kind->name)) {
        fail($what . ': expected ' . $err . ', got ' . $ex->kind->name . ' ' . $ex->field);
    }
    if (count($parts) > 1 && $ex->field !== '' && $parts[1] !== $ex->field) {
        fail($what . ': expected field ' . $parts[1] . ', got ' . $ex->field);
    }
}

/** @param array<string, string> $row @param callable(): void $body */
function run_row(string $what, array $row, callable $body): bool
{
    try {
        $body();
    } catch (InterpException $ex) {
        matches($what, $row['error'], $ex);

        return false;
    } catch (RuntimeException $ex) {
        fail($what . ': unreadable row (' . $row['error'] . '): ' . $ex->getMessage());
    }
    if ($row['error'] !== '-') {
        fail($what . ': expected error ' . $row['error'] . ', got a value');
    }

    return true;
}

/** @param list<float>|null $extra */
function end_of(string $item, ?array $extra): End
{
    if ($item === 'spline_natural') {
        return End::natural();
    }
    if ($item === 'spline_clamped' || $item === 'spline_second') {
        if ($extra === null || count($extra) < 2) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'extra', 'the length does not match');
        }
        if ($item === 'spline_clamped') {
            return End::clamped($extra[0], $extra[1]);
        }

        return End::secondDerivative($extra[0], $extra[1]);
    }

    return End::notAKnot();
}

/**
 * @param list<float> $x
 * @param list<float> $y
 * @param list<float>|null $extra
 * @return list<float>
 */
function slopes(bool $f32, string $item, array $x, array $y, ?array $extra): array
{
    if ($item === 'hermite') {
        if ($extra === null || count($extra) !== count($x)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'extra', 'the length does not match');
        }

        return $extra;
    }
    if ($f32) {
        return match ($item) {
            'spline_periodic' => Interp::periodicSplineSlopesF32($x, $y),
            'pchip' => Interp::pchipSlopesF32($x, $y),
            'akima' => Interp::akimaSlopesF32($x, $y),
            'makima' => Interp::makimaSlopesF32($x, $y),
            default => Interp::cubicSplineSlopesF32($x, $y, end_of($item, $extra)),
        };
    }

    return match ($item) {
        'spline_periodic' => Interp::periodicSplineSlopes($x, $y),
        'pchip' => Interp::pchipSlopes($x, $y),
        'akima' => Interp::akimaSlopes($x, $y),
        'makima' => Interp::makimaSlopes($x, $y),
        default => Interp::cubicSplineSlopes($x, $y, end_of($item, $extra)),
    };
}

function ext_of(string $text): Extrapolate
{
    return $text === 'end' ? Extrapolate::EndPiece : Extrapolate::Error;
}

/** @param list<float> $want */
function near_list(string $what, array $got, array $want, float $k, float $eps, float $scale): void
{
    if (count($got) !== count($want)) {
        fail($what . ': length');
    }
    foreach ($want as $i => $value) {
        near($what . '[' . $i . ']', $got[$i], $value, $k, $eps, $scale);
    }
}

function slope_rows(string $dir, bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $file = $dir . ($f32 ? '/slopes_f32.tsv' : '/slopes.tsv');
    $count = 0;
    foreach (read_rows($file) as $row) {
        $what = 'slopes ' . ($f32 ? 'f32 ' : 'f64 ') . $row['item'] . ' ' . $row['case'];
        $count++;
        $ok = run_row($what, $row, static function () use ($what, $row, $f32, $eps): void {
            $x = num_list($row['x']);
            $y = num_list($row['y']);
            if ($x === null || $y === null) {
                throw new RuntimeException('missing x or y');
            }
            $got = slopes($f32, $row['item'], $x, $y, num_list($row['extra']));
            $want = num_list($row['slopes']);
            if ($want === null) {
                throw new RuntimeException('missing slopes');
            }
            near_list($what, $got, $want, num($row['k']), $eps, num($row['scale']));
        });
        if (!$ok) {
            continue;
        }
    }

    return $count;
}

function point_rows(string $dir, bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $file = $dir . ($f32 ? '/points_f32.tsv' : '/points.tsv');
    $count = 0;
    foreach (read_rows($file) as $row) {
        $item = $row['item'];
        $what = 'points ' . ($f32 ? 'f32 ' : 'f64 ') . $item . ' ' . $row['case'] . ' t=' . $row['t'];
        $count++;
        run_row($what, $row, static function () use ($what, $row, $item, $f32, $eps): void {
            $x = num_list($row['x']);
            $y = num_list($row['y']);
            if ($x === null || $y === null) {
                throw new RuntimeException('missing x or y');
            }
            $t = num($row['t']);
            $ext = ext_of($row['ext']);
            if ($item === 'linear') {
                $eval = $f32
                    ? Interp::linearEvalF32($x, $y, $ext, $t)
                    : Interp::linearEval($x, $y, $ext, $t);
                $value = $eval->value;
                $d1 = $eval->derivative;
                $d2 = null;
            } else {
                $d = slopes($f32, $item, $x, $y, num_list($row['extra']));
                $eval = $f32
                    ? Interp::cubicEvalF32($x, $y, $d, $ext, $t)
                    : Interp::cubicEval($x, $y, $d, $ext, $t);
                $value = $eval->value;
                $d1 = $eval->derivative;
                $d2 = $eval->secondDerivative;
            }
            $k = num($row['k']);
            near($what . ' value', $value, num($row['value']), $k, $eps, num($row['s0']));
            near($what . ' d1', $d1, num($row['d1']), $k, $eps, num($row['s1']));
            if ($row['d2'] !== '-') {
                if ($d2 === null) {
                    fail($what . ': d2');
                }
                near($what . ' d2', $d2, num($row['d2']), $k, $eps, num($row['s2']));
            }
        });
    }

    return $count;
}

function integral_rows(string $dir, bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $file = $dir . ($f32 ? '/integrals_f32.tsv' : '/integrals.tsv');
    $count = 0;
    foreach (read_rows($file) as $row) {
        $item = $row['item'];
        $what = 'integrals ' . ($f32 ? 'f32 ' : 'f64 ') . $item . ' ' . $row['case'];
        $what .= ' ' . $row['a'] . '..' . $row['b'];
        $count++;
        run_row($what, $row, static function () use ($what, $row, $item, $f32, $eps): void {
            $x = num_list($row['x']);
            $y = num_list($row['y']);
            if ($x === null || $y === null) {
                throw new RuntimeException('missing x or y');
            }
            $a = num($row['a']);
            $b = num($row['b']);
            $ext = ext_of($row['ext']);
            if ($item === 'linear') {
                $got = $f32
                    ? Interp::linearIntegralF32($x, $y, $ext, $a, $b)
                    : Interp::linearIntegral($x, $y, $ext, $a, $b);
            } else {
                $d = slopes($f32, $item, $x, $y, num_list($row['extra']));
                $got = $f32
                    ? Interp::cubicIntegralF32($x, $y, $d, $ext, $a, $b)
                    : Interp::cubicIntegral($x, $y, $d, $ext, $a, $b);
            }
            near($what, $got, num($row['integral']), num($row['k']), $eps, num($row['scale']));
        });
    }

    return $count;
}

function grid_rows(string $dir, bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $file = $dir . ($f32 ? '/grid2d_f32.tsv' : '/grid2d.tsv');
    $count = 0;
    foreach (read_rows($file) as $row) {
        $what = 'grid2d ' . ($f32 ? 'f32 ' : 'f64 ') . $row['item'] . ' ' . $row['case'];
        $what .= ' ' . $row['px'] . ',' . $row['py'];
        $count++;
        run_row($what, $row, static function () use ($what, $row, $f32, $eps): void {
            $x = num_list($row['x']);
            $y = num_list($row['y']);
            $z = num_list($row['z']);
            if ($x === null || $y === null || $z === null) {
                throw new RuntimeException('missing grid');
            }
            $px = num($row['px']);
            $py = num($row['py']);
            $ext = ext_of($row['ext']);
            if ($row['item'] === 'bilinear') {
                $surface = $f32
                    ? Interp::bilinearF32($x, $y, $z, $px, $py, $ext)
                    : Interp::bilinear($x, $y, $z, $px, $py, $ext);
            } elseif ($f32) {
                $slopes = Interp::bicubicSlopesF32($x, $y, $z);
                $surface = Interp::bicubicF32($x, $y, $z, $slopes, $px, $py, $ext);
            } else {
                $slopes = Interp::bicubicSlopes($x, $y, $z);
                $surface = Interp::bicubic($x, $y, $z, $slopes, $px, $py, $ext);
            }
            $k = num($row['k']);
            near($what . ' value', $surface->value, num($row['value']), $k, $eps, num($row['s0']));
            near($what . ' dx', $surface->dx, num($row['dx']), $k, $eps, num($row['sx']));
            near($what . ' dy', $surface->dy, num($row['dy']), $k, $eps, num($row['sy']));
        });
    }

    return $count;
}

/** Names the Java replay actually calls. Float forms are included. */
function replayed_names(): array
{
    $stems = [
        'cubic_spline_slopes',
        'periodic_spline_slopes',
        'pchip_slopes',
        'akima_slopes',
        'makima_slopes',
        'linear_eval',
        'cubic_eval',
        'linear_integral',
        'cubic_integral',
        'bilinear',
        'bicubic_slopes',
        'bicubic',
    ];
    $names = [];
    foreach ($stems as $stem) {
        $names[] = 'rm_interp_' . $stem;
        $names[] = 'rm_interp_' . $stem . '_f32';
    }

    return $names;
}

function report_uncovered(string $header): void
{
    $pattern = '/^(?:int32_t|size_t|const char \*)\s*(rm_interp_[A-Za-z0-9_]+)\s*\(/m';
    preg_match_all($pattern, $header, $found);
    $have = array_fill_keys(replayed_names(), true);
    foreach (array_unique($found[1] ?? []) as $name) {
        if (isset($have[$name])) {
            continue;
        }
        echo 'no replay data: ' . $name . ": the Java replay files have no row for this function\n";
    }
}

$dir = $argv[1] ?? dirname(__DIR__, 2) . '/tests/fixtures';
$rows = 0;
foreach ([false, true] as $f32) {
    $rows += slope_rows($dir, $f32);
    $rows += point_rows($dir, $f32);
    $rows += integral_rows($dir, $f32);
    $rows += grid_rows($dir, $f32);
}
if ($rows <= 4000) {
    fail('rows replayed: ' . $rows);
}
echo 'replayed ' . $rows . " rows\n";
$headerPath = dirname(__DIR__, 2) . '/capi/include/ricemath_interp.h';
$header = file_get_contents($headerPath);
if ($header === false) {
    fail('cannot read the header');
}
report_uncovered($header);
