<?php
declare(strict_types=1);
// DO NOT EDIT. tools/gen_php.py writes this file.
require_once __DIR__ . '/Support.php';

namespace RiceMath\Interp;

/** Static calls of the C library. */
final class Interp
{
    private function __construct()
    {
    }

    /** x/y/d/work: n each. */
    public static function cubicSplineSlopes(array $x, array $y, End $end): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $endC = $mem->end(false, $end);
        $work = (int) ($n);
        $bWork = $mem->buffer('double', $work);
        $d = (int) ($n);
        $bD = $mem->buffer('double', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_spline_slopes(
            $bX,
            $bY,
            $n,
            $endC,
            $bWork,
            $bD,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each; work: 2*n. */
    public static function periodicSplineSlopes(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $work = (int) (2 * $n);
        $bWork = $mem->buffer('double', $work);
        $d = (int) ($n);
        $bD = $mem->buffer('double', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_periodic_spline_slopes($bX, $bY, $n, $bWork, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function pchipSlopes(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('double', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_slopes($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function akimaSlopes(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('double', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_slopes($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function makimaSlopes(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('double', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_makima_slopes($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d/work: n each. */
    public static function cubicSplineSlopesF32(array $x, array $y, End $end): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $endC = $mem->end(true, $end);
        $work = (int) ($n);
        $bWork = $mem->buffer('float', $work);
        $d = (int) ($n);
        $bD = $mem->buffer('float', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_spline_slopes_f32(
            $bX,
            $bY,
            $n,
            $endC,
            $bWork,
            $bD,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each; work: 2*n. */
    public static function periodicSplineSlopesF32(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $work = (int) (2 * $n);
        $bWork = $mem->buffer('float', $work);
        $d = (int) ($n);
        $bD = $mem->buffer('float', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_periodic_spline_slopes_f32(
            $bX,
            $bY,
            $n,
            $bWork,
            $bD,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function pchipSlopesF32(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('float', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_slopes_f32($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function akimaSlopesF32(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('float', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_slopes_f32($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x/y/d: n each. */
    public static function makimaSlopesF32(array $x, array $y): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $d = (int) ($n);
        $bD = $mem->buffer('float', $d);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_makima_slopes_f32($bX, $bY, $n, $bD, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bD, (int) $d);
    }

    /** x: n. */
    public static function checkGrid(array $x, int $minPoints): void
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $n = count($x);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_check_grid($bX, $n, $minPoints, \FFI::addr($detail));
        $mem->check($code, $detail);
    }

    /** v: n. */
    public static function checkValues(array $v): void
    {
        $mem = new Mem(Library::ffi());
        $bV = $mem->numbers('double', $v);
        $n = count($v);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_check_values($bV, $n, \FFI::addr($detail));
        $mem->check($code, $detail);
    }

    /** x: n; out: one interval index. */
    public static function findInterval(array $x, float $t): int
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $n = count($x);
        $bOut = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_find_interval($bX, $n, $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return (int) $bOut[0];
    }

    /** curve. */
    public static function linearEval(array $x, array $y, Extrapolate $ext, float $t): Eval2
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('double', 2);
        $code = $mem->ffi->rm_interp_linear_eval(\FFI::addr($curve), $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return new Eval2((float) $bOut[0], (float) $bOut[1]);
    }

    /** curve. */
    public static function linearIntegral(
        array $x,
        array $y,
        Extrapolate $ext,
        float $a,
        float $b,
    ): float
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('double', 1);
        $code = $mem->ffi->rm_interp_linear_integral(\FFI::addr($curve), $a, $b, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return (float) $bOut[0];
    }

    /** curve. */
    public static function cubicEval(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        float $t,
    ): Eval3
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('double', 3);
        $code = $mem->ffi->rm_interp_cubic_eval(\FFI::addr($curve), $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return new Eval3((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** curve. */
    public static function cubicIntegral(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        float $a,
        float $b,
    ): float
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('double', 1);
        $code = $mem->ffi->rm_interp_cubic_integral(\FFI::addr($curve), $a, $b, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return (float) $bOut[0];
    }

    /** x: n. */
    public static function checkGridF32(array $x, int $minPoints): void
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $n = count($x);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_check_grid_f32($bX, $n, $minPoints, \FFI::addr($detail));
        $mem->check($code, $detail);
    }

    /** v: n. */
    public static function checkValuesF32(array $v): void
    {
        $mem = new Mem(Library::ffi());
        $bV = $mem->numbers('float', $v);
        $n = count($v);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_check_values_f32($bV, $n, \FFI::addr($detail));
        $mem->check($code, $detail);
    }

    /** x: n; out: one interval index. */
    public static function findIntervalF32(array $x, float $t): int
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $n = count($x);
        $bOut = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_find_interval_f32($bX, $n, $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return (int) $bOut[0];
    }

    /** curve. */
    public static function linearEvalF32(array $x, array $y, Extrapolate $ext, float $t): Eval2
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('float', 2);
        $code = $mem->ffi->rm_interp_linear_eval_f32(\FFI::addr($curve), $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return new Eval2((float) $bOut[0], (float) $bOut[1]);
    }

    /** curve. */
    public static function linearIntegralF32(
        array $x,
        array $y,
        Extrapolate $ext,
        float $a,
        float $b,
    ): float
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('float', 1);
        $code = $mem->ffi->rm_interp_linear_integral_f32(
            \FFI::addr($curve),
            $a,
            $b,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return (float) $bOut[0];
    }

    /** curve. */
    public static function cubicEvalF32(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        float $t,
    ): Eval3
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('float', 3);
        $code = $mem->ffi->rm_interp_cubic_eval_f32(\FFI::addr($curve), $t, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return new Eval3((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** curve. */
    public static function cubicIntegralF32(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        float $a,
        float $b,
    ): float
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bOut = $mem->buffer('float', 1);
        $code = $mem->ffi->rm_interp_cubic_integral_f32(
            \FFI::addr($curve),
            $a,
            $b,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return (float) $bOut[0];
    }

    /** Error decoding and names; strings are static. */
    public static function errorKind(int $code): ErrorKind
    {
        $mem = new Mem(Library::ffi());
        return ErrorKind::fromCode((int) $mem->ffi->rm_interp_error_kind($code));
    }

    /** Call rm_interp_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        $mem = new Mem(Library::ffi());
        return \FFI::string($mem->ffi->rm_interp_error_kind_name($code));
    }

    /** Call rm_interp_status_name. */
    public static function statusName(int $status): string
    {
        $mem = new Mem(Library::ffi());
        return \FFI::string($mem->ffi->rm_interp_status_name($status));
    }

    /** Call rm_interp_version. */
    public static function version(): string
    {
        $mem = new Mem(Library::ffi());
        return \FFI::string($mem->ffi->rm_interp_version());
    }

    /** curve. */
    public static function linearValuesSorted(array $x, array $y, Extrapolate $ext, array $t): array
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bT = $mem->numbers('double', $t);
        $m = count($t);
        $bOut = $mem->buffer('double', $m);
        $code = $mem->ffi->rm_interp_linear_values_sorted(
            \FFI::addr($curve),
            $bT,
            $m,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $m);
    }

    /** curve. */
    public static function cubicValuesSorted(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        array $t,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(false, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bT = $mem->numbers('double', $t);
        $m = count($t);
        $bOut = $mem->buffer('double', $m);
        $code = $mem->ffi->rm_interp_cubic_values_sorted(
            \FFI::addr($curve),
            $bT,
            $m,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $m);
    }

    /** grid. */
    public static function bilinear(
        array $x,
        array $y,
        array $z,
        float $px,
        float $py,
        Extrapolate $ext,
    ): Surface
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(false, $x, $y, $z);
        $detail = $mem->detail();
        $bOut = $mem->buffer('double', 3);
        $code = $mem->ffi->rm_interp_bilinear(
            \FFI::addr($grid),
            $px,
            $py,
            $ext->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Surface((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** grid. */
    public static function bicubicSlopes(array $x, array $y, array $z): array
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(false, $x, $y, $z);
        $detail = $mem->detail();
        $nx = count($x);
        $ny = count($y);
        $lenWork = 3 * max($nx, $ny);
        $lenSlopes = 3 * $nx * $ny;
        $bWork = $mem->buffer('double', $lenWork);
        $bSlopes = $mem->buffer('double', $lenSlopes);
        $code = $mem->ffi->rm_interp_bicubic_slopes(
            \FFI::addr($grid),
            $bWork,
            $bSlopes,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bSlopes, $lenSlopes);
    }

    /** grid. */
    public static function bicubic(
        array $x,
        array $y,
        array $z,
        array $slopes,
        float $px,
        float $py,
        Extrapolate $ext,
    ): Surface
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(false, $x, $y, $z);
        $detail = $mem->detail();
        $bSlopes = $mem->numbers('double', $slopes);
        $bOut = $mem->buffer('double', 3);
        $code = $mem->ffi->rm_interp_bicubic(
            \FFI::addr($grid),
            $bSlopes,
            $px,
            $py,
            $ext->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Surface((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** curve. */
    public static function linearValuesSortedF32(
        array $x,
        array $y,
        Extrapolate $ext,
        array $t,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $d = null;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bT = $mem->numbers('float', $t);
        $m = count($t);
        $bOut = $mem->buffer('float', $m);
        $code = $mem->ffi->rm_interp_linear_values_sorted_f32(
            \FFI::addr($curve),
            $bT,
            $m,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $m);
    }

    /** curve. */
    public static function cubicValuesSortedF32(
        array $x,
        array $y,
        array $d,
        Extrapolate $ext,
        array $t,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $d = $d;
        $curve = $mem->curve(true, $x, $y, $d, $ext->value);
        $detail = $mem->detail();
        $bT = $mem->numbers('float', $t);
        $m = count($t);
        $bOut = $mem->buffer('float', $m);
        $code = $mem->ffi->rm_interp_cubic_values_sorted_f32(
            \FFI::addr($curve),
            $bT,
            $m,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $m);
    }

    /** grid. */
    public static function bilinearF32(
        array $x,
        array $y,
        array $z,
        float $px,
        float $py,
        Extrapolate $ext,
    ): Surface
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(true, $x, $y, $z);
        $detail = $mem->detail();
        $bOut = $mem->buffer('float', 3);
        $code = $mem->ffi->rm_interp_bilinear_f32(
            \FFI::addr($grid),
            $px,
            $py,
            $ext->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Surface((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** grid. */
    public static function bicubicSlopesF32(array $x, array $y, array $z): array
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(true, $x, $y, $z);
        $detail = $mem->detail();
        $nx = count($x);
        $ny = count($y);
        $lenWork = 3 * max($nx, $ny);
        $lenSlopes = 3 * $nx * $ny;
        $bWork = $mem->buffer('float', $lenWork);
        $bSlopes = $mem->buffer('float', $lenSlopes);
        $code = $mem->ffi->rm_interp_bicubic_slopes_f32(
            \FFI::addr($grid),
            $bWork,
            $bSlopes,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bSlopes, $lenSlopes);
    }

    /** grid. */
    public static function bicubicF32(
        array $x,
        array $y,
        array $z,
        array $slopes,
        float $px,
        float $py,
        Extrapolate $ext,
    ): Surface
    {
        $mem = new Mem(Library::ffi());
        if (count($z) !== count($x) * count($y)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', 'the length does not match');
        }
        $grid = $mem->grid(true, $x, $y, $z);
        $detail = $mem->detail();
        $bSlopes = $mem->numbers('float', $slopes);
        $bOut = $mem->buffer('float', 3);
        $code = $mem->ffi->rm_interp_bicubic_f32(
            \FFI::addr($grid),
            $bSlopes,
            $px,
            $py,
            $ext->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Surface((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);
    }

    /** Work lengths (no status). */
    public static function bsplineWorkLen(int $nCoef, int $k): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_bspline_work_len($nCoef, $k);
    }

    /** Call rm_interp_smoothing_spline_work_len. */
    public static function smoothingSplineWorkLen(int $n): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_smoothing_spline_work_len($n);
    }

    /** out: nout >= k+1; *span gets the span index. */
    public static function bsplineBasis(array $t, int $k, float $x): Basis
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $nout = (int) ($k + 1);
        $bOut = $mem->buffer('double', $nout);
        $bSpan = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_basis(
            $bT,
            $nt,
            $k,
            $x,
            $bOut,
            $nout,
            $bSpan,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Basis($mem->read($bOut, (int) $nout), (int) $bSpan[0]);
    }

    /** out: nout >= (order+1)*(k+1), rows by derivative order. */
    public static function bsplineBasisDerivs(array $t, int $k, float $x, int $order): Basis
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $nout = (int) ($nout >=);
        $bOut = $mem->buffer('double', $nout);
        $bSpan = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_basis_derivs(
            $bT,
            $nt,
            $k,
            $x,
            $order,
            $bOut,
            $nout,
            $bSpan,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Basis($mem->read($bOut, (int) $nout), (int) $bSpan[0]);
    }

    /** t: nt knots; c: nc = nt-k-1 coefficients; out: 1. */
    public static function bsplineValue(array $t, array $c, int $k, float $x): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bC = $mem->numbers('double', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_value($bT, $nt, $bC, $nc, $k, $x, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** extrapolate: 0 error, 1 end piece; out: 1. */
    public static function bsplineDerivative(
        array $t,
        array $c,
        int $k,
        float $x,
        int $order,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bC = $mem->numbers('double', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_derivative(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $x,
            $order,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** out: 1. */
    public static function bsplineIntegral(array $t, array $c, int $k, float $a, float $b): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bC = $mem->numbers('double', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_integral(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $a,
            $b,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** t_out: nt+1; c_out: nc+1. */
    public static function bsplineInsertKnot(array $t, array $c, int $k, float $x): Knots
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bC = $mem->numbers('double', $c);
        $nc = count($c);
        $ntOut = (int) ($nt + 1);
        $bTOut = $mem->buffer('double', $ntOut);
        $ncOut = (int) ($nc + 1);
        $bCOut = $mem->buffer('double', $ncOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_insert_knot(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $x,
            $bTOut,
            $ntOut,
            $bCOut,
            $ncOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bTOut, (int) $ntOut), $mem->read($bCOut, (int) $ncOut));
    }

    /** x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
    public static function bsplineInterpolateKnots(array $t, array $x, array $y, int $k): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nc = (int) ($nt - $k - 1);
        $bC = $mem->buffer('double', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('double', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate_knots(
            $bT,
            $nt,
            $bX,
            $bY,
            $n,
            $k,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bC, (int) $nc);
    }

    /** x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k). */
    public static function bsplineInterpolate(array $x, array $y, int $k): Knots
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nt = (int) ($n + $k + 1);
        $bT = $mem->buffer('double', $nt);
        $nc = (int) ($n);
        $bC = $mem->buffer('double', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($n, $k));
        $bWork = $mem->buffer('double', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate(
            $bX,
            $bY,
            $n,
            $k,
            $bT,
            $nt,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bT, (int) $nt), $mem->read($bC, (int) $nc));
    }

    /** end: 0 not-a-knot, 1 natural, 2 clamped (odd k). */
    public static function bsplineInterpolateEnd(
        array $x,
        array $y,
        int $k,
        int $end,
        array $left,
        array $right,
    ): Knots
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $bLeft = $mem->numbers('double', $left);
        $bRight = $mem->numbers('double', $right);
        $nend = count($left);
        if (count($right) !== $nend) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'right', 'the length does not match');
        }
        $nt = (int) ($end === 0 ? $n + $k + 1 : $n + (2 * $k));
        $bT = $mem->buffer('double', $nt);
        $nc = (int) ($end === 0 ? $n : $n + $k - 1);
        $bC = $mem->buffer('double', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('double', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate_end(
            $bX,
            $bY,
            $n,
            $k,
            $end,
            $bLeft,
            $bRight,
            $nend,
            $bT,
            $nt,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bT, (int) $nt), $mem->read($bC, (int) $nc));
    }

    /** x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
    public static function bsplineLeastSquares(array $t, array $x, array $y, int $k): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('double', $t);
        $nt = count($t);
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nc = (int) ($nt - $k - 1);
        $bC = $mem->buffer('double', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('double', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_least_squares(
            $bT,
            $nt,
            $bX,
            $bY,
            $n,
            $k,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bC, (int) $nc);
    }

    /** Call rm_interp_smoothing_spline_lambda. */
    public static function smoothingSplineLambda(
        array $x,
        array $y,
        ?array $w,
        float $lambda,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $bW = $w === null ? null : $mem->numbers('double', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('double', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('double', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('double', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('double', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_lambda(
            $bX,
            $bY,
            $bW,
            $n,
            $lambda,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** target: the weighted squared error to reach. */
    public static function smoothingSplineSse(
        array $x,
        array $y,
        ?array $w,
        float $target,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $bW = $w === null ? null : $mem->numbers('double', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('double', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('double', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('double', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('double', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_sse(
            $bX,
            $bY,
            $bW,
            $n,
            $target,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** The argument ignored is unused: lambda is chosen by generalized cross-validation. */
    public static function smoothingSplineGcv(
        array $x,
        array $y,
        ?array $w,
        float $ignored,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $bW = $w === null ? null : $mem->numbers('double', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('double', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('double', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('double', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('double', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_gcv(
            $bX,
            $bY,
            $bW,
            $n,
            $ignored,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** out: nout >= k+1; *span gets the span index. */
    public static function bsplineBasisF32(array $t, int $k, float $x): Basis
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $nout = (int) ($k + 1);
        $bOut = $mem->buffer('float', $nout);
        $bSpan = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_basis_f32(
            $bT,
            $nt,
            $k,
            $x,
            $bOut,
            $nout,
            $bSpan,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Basis($mem->read($bOut, (int) $nout), (int) $bSpan[0]);
    }

    /** out: nout >= (order+1)*(k+1), rows by derivative order. */
    public static function bsplineBasisDerivsF32(array $t, int $k, float $x, int $order): Basis
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $nout = (int) ($nout >=);
        $bOut = $mem->buffer('float', $nout);
        $bSpan = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_basis_derivs_f32(
            $bT,
            $nt,
            $k,
            $x,
            $order,
            $bOut,
            $nout,
            $bSpan,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Basis($mem->read($bOut, (int) $nout), (int) $bSpan[0]);
    }

    /** t: nt knots; c: nc = nt-k-1 coefficients; out: 1. */
    public static function bsplineValueF32(array $t, array $c, int $k, float $x): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bC = $mem->numbers('float', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_value_f32(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $x,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** extrapolate: 0 error, 1 end piece; out: 1. */
    public static function bsplineDerivativeF32(
        array $t,
        array $c,
        int $k,
        float $x,
        int $order,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bC = $mem->numbers('float', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_derivative_f32(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $x,
            $order,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** out: 1. */
    public static function bsplineIntegralF32(array $t, array $c, int $k, float $a, float $b): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bC = $mem->numbers('float', $c);
        $nc = count($c);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_integral_f32(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $a,
            $b,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** t_out: nt+1; c_out: nc+1. */
    public static function bsplineInsertKnotF32(array $t, array $c, int $k, float $x): Knots
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bC = $mem->numbers('float', $c);
        $nc = count($c);
        $ntOut = (int) ($nt + 1);
        $bTOut = $mem->buffer('float', $ntOut);
        $ncOut = (int) ($nc + 1);
        $bCOut = $mem->buffer('float', $ncOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_insert_knot_f32(
            $bT,
            $nt,
            $bC,
            $nc,
            $k,
            $x,
            $bTOut,
            $ntOut,
            $bCOut,
            $ncOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bTOut, (int) $ntOut), $mem->read($bCOut, (int) $ncOut));
    }

    /** x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
    public static function bsplineInterpolateKnotsF32(array $t, array $x, array $y, int $k): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nc = (int) ($nt - $k - 1);
        $bC = $mem->buffer('float', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('float', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate_knots_f32(
            $bT,
            $nt,
            $bX,
            $bY,
            $n,
            $k,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bC, (int) $nc);
    }

    /** x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k). */
    public static function bsplineInterpolateF32(array $x, array $y, int $k): Knots
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nt = (int) ($n + $k + 1);
        $bT = $mem->buffer('float', $nt);
        $nc = (int) ($n);
        $bC = $mem->buffer('float', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($n, $k));
        $bWork = $mem->buffer('float', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate_f32(
            $bX,
            $bY,
            $n,
            $k,
            $bT,
            $nt,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bT, (int) $nt), $mem->read($bC, (int) $nc));
    }

    /** end: 0 not-a-knot, 1 natural, 2 clamped (odd k). */
    public static function bsplineInterpolateEndF32(
        array $x,
        array $y,
        int $k,
        int $end,
        array $left,
        array $right,
    ): Knots
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $bLeft = $mem->numbers('float', $left);
        $bRight = $mem->numbers('float', $right);
        $nend = count($left);
        if (count($right) !== $nend) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'right', 'the length does not match');
        }
        $nt = (int) ($end === 0 ? $n + $k + 1 : $n + (2 * $k));
        $bT = $mem->buffer('float', $nt);
        $nc = (int) ($end === 0 ? $n : $n + $k - 1);
        $bC = $mem->buffer('float', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('float', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_interpolate_end_f32(
            $bX,
            $bY,
            $n,
            $k,
            $end,
            $bLeft,
            $bRight,
            $nend,
            $bT,
            $nt,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Knots($mem->read($bT, (int) $nt), $mem->read($bC, (int) $nc));
    }

    /** x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
    public static function bsplineLeastSquaresF32(array $t, array $x, array $y, int $k): array
    {
        $mem = new Mem(Library::ffi());
        $bT = $mem->numbers('float', $t);
        $nt = count($t);
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $nc = (int) ($nt - $k - 1);
        $bC = $mem->buffer('float', $nc);
        $nwork = (int) ($mem->ffi->rm_interp_bspline_work_len($nc, $k));
        $bWork = $mem->buffer('float', $nwork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_bspline_least_squares_f32(
            $bT,
            $nt,
            $bX,
            $bY,
            $n,
            $k,
            $bC,
            $nc,
            $bWork,
            $nwork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bC, (int) $nc);
    }

    /** Call rm_interp_smoothing_spline_lambda_f32. */
    public static function smoothingSplineLambdaF32(
        array $x,
        array $y,
        ?array $w,
        float $lambda,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $bW = $w === null ? null : $mem->numbers('float', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('float', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('float', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('float', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('float', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_lambda_f32(
            $bX,
            $bY,
            $bW,
            $n,
            $lambda,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** target: the weighted squared error to reach. */
    public static function smoothingSplineSseF32(
        array $x,
        array $y,
        ?array $w,
        float $target,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $bW = $w === null ? null : $mem->numbers('float', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('float', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('float', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('float', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('float', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_sse_f32(
            $bX,
            $bY,
            $bW,
            $n,
            $target,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** The argument ignored is unused: lambda is chosen by generalized cross-validation. */
    public static function smoothingSplineGcvF32(
        array $x,
        array $y,
        ?array $w,
        float $ignored,
    ): Smoothing
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $bW = $w === null ? null : $mem->numbers('float', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $fit = (int) ($n);
        $bFit = $mem->buffer('float', $fit);
        $slopes = (int) ($n);
        $bSlopes = $mem->buffer('float', $slopes);
        $nwork = (int) ($mem->ffi->rm_interp_smoothing_spline_work_len($n));
        $bWork = $mem->buffer('float', $nwork);
        $info = (int) (3);
        $bInfo = $mem->buffer('float', $info);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_smoothing_spline_gcv_f32(
            $bX,
            $bY,
            $bW,
            $n,
            $ignored,
            $bFit,
            $bSlopes,
            $bWork,
            $nwork,
            $bInfo,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $info = $mem->read($bInfo, 3);
        return new Smoothing($mem->read($bFit, (int) $fit), $mem->read($bSlopes, (int) $slopes), $info[0], $info[1], $info[2]);
    }

    /** AAA rational approximation. */
    public static function aaaWorkLen(int $n, int $maxDegree): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_aaa_work_len($n, $maxDegree);
    }

    /** Call rm_interp_aaa_fit. */
    public static function aaaFit(array $z, array $f, float $tolerance, int $maxDegree): array
    {
        $mem = new Mem(Library::ffi());
        $bZ = $mem->numbers('double', $z);
        $bF = $mem->numbers('double', $f);
        $n = count($z);
        if (count($f) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'f', 'the length does not match');
        }
        $nout = (int) (3 * $maxDegree);
        $bOut = $mem->buffer('double', $nout);
        $nwork = (int) ($mem->ffi->rm_interp_aaa_work_len($n, $maxDegree));
        $bWork = $mem->buffer('double', $nwork);
        $bM = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_aaa_fit(
            $bZ,
            $bF,
            $n,
            $tolerance,
            $maxDegree,
            $bOut,
            $nout,
            $bWork,
            $nwork,
            $bM,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $got = (int) $bM[0];
        return $mem->read($bOut, 3 * $got);
    }

    /** Call rm_interp_aaa_eval. */
    public static function aaaEval(array $fit, float $x): array
    {
        $mem = new Mem(Library::ffi());
        $bFit = $mem->numbers('double', $fit);
        $nfit = count($fit);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_aaa_eval($bFit, $nfit, $x, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_aaa_fit_f32. */
    public static function aaaFitF32(array $z, array $f, float $tolerance, int $maxDegree): array
    {
        $mem = new Mem(Library::ffi());
        $bZ = $mem->numbers('float', $z);
        $bF = $mem->numbers('float', $f);
        $n = count($z);
        if (count($f) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'f', 'the length does not match');
        }
        $nout = (int) (3 * $maxDegree);
        $bOut = $mem->buffer('float', $nout);
        $nwork = (int) ($mem->ffi->rm_interp_aaa_work_len($n, $maxDegree));
        $bWork = $mem->buffer('float', $nwork);
        $bM = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_aaa_fit_f32(
            $bZ,
            $bF,
            $n,
            $tolerance,
            $maxDegree,
            $bOut,
            $nout,
            $bWork,
            $nwork,
            $bM,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $got = (int) $bM[0];
        return $mem->read($bOut, 3 * $got);
    }

    /** Call rm_interp_aaa_eval_f32. */
    public static function aaaEvalF32(array $fit, float $x): array
    {
        $mem = new Mem(Library::ffi());
        $bFit = $mem->numbers('float', $fit);
        $nfit = count($fit);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_aaa_eval_f32($bFit, $nfit, $x, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_fd_weights. */
    public static function fdWeights(float $x0, array $nodes, int $derivativeOrder): array
    {
        $mem = new Mem(Library::ffi());
        $bNodes = $mem->numbers('double', $nodes);
        $nNodes = count($nodes);
        $nOut = (int) ($nNodes);
        $bOut = $mem->buffer('double', $nOut);
        $nWork = (int) ($nNodes);
        $bWork = $mem->buffer('double', $nWork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_weights(
            $x0,
            $bNodes,
            $nNodes,
            $derivativeOrder,
            $bOut,
            $nOut,
            $bWork,
            $nWork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Weights of all orders 0. */
    public static function fdWeightsAllOrders(float $x0, array $nodes, int $maxOrder): array
    {
        $mem = new Mem(Library::ffi());
        $bNodes = $mem->numbers('double', $nodes);
        $nNodes = count($nodes);
        $nOut = (int) (($maxOrder + 1) * $nNodes);
        $bOut = $mem->buffer('double', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_weights_all_orders(
            $x0,
            $bNodes,
            $nNodes,
            $maxOrder,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_fd_stencil_uniform. */
    public static function fdStencilUniform(
        int $derivativeOrder,
        int $accuracyOrder,
        int $kind,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $nOut = (int) ($derivativeOrder + $accuracyOrder + 2);
        $bOut = $mem->buffer('double', $nOut);
        $bCount = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_stencil_uniform(
            $derivativeOrder,
            $accuracyOrder,
            $kind,
            $bOut,
            $nOut,
            $bCount,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $count = (int) $bCount[0];
        return $mem->read($bOut, $count);
    }

    /** Derivative of sampled data at every sample: out has n_x values. */
    public static function derivativeSampled(
        array $x,
        array $y,
        int $derivativeOrder,
        int $points,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('double', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_sampled(
            $bX,
            $nX,
            $bY,
            $nY,
            $derivativeOrder,
            $points,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Derivative of sampled data at xq (inside the data); out: 1 value. */
    public static function derivativeAt(
        array $x,
        array $y,
        float $xq,
        int $derivativeOrder,
        int $points,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_at(
            $bX,
            $nX,
            $bY,
            $nY,
            $xq,
            $derivativeOrder,
            $points,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Derivative and its uncertainty at every sample: out and out_u have n_x values. */
    public static function derivativeSampledU(
        array $x,
        array $y,
        array $uY,
        int $derivativeOrder,
        int $points,
    ): Series
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('double', $nOut);
        $nOutU = (int) ($nX);
        $bOutU = $mem->buffer('double', $nOutU);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_sampled_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $derivativeOrder,
            $points,
            $bOut,
            $nOut,
            $bOutU,
            $nOutU,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Series($mem->read($bOut, (int) $nOut), $mem->read($bOutU, (int) $nOutU));
    }

    /** Derivative and its uncertainty at xq; out: 2 values (value, uncertainty). */
    public static function derivativeAtU(
        array $x,
        array $y,
        array $uY,
        float $xq,
        int $derivativeOrder,
        int $points,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_at_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $derivativeOrder,
            $points,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Noise gain sqrt(sum w^2) of a weight table; out: 1 value. */
    public static function noiseGain(array $weights): array
    {
        $mem = new Mem(Library::ffi());
        $bWeights = $mem->numbers('double', $weights);
        $nWeights = count($weights);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_noise_gain($bWeights, $nWeights, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Weights of the table values for linear interpolation at xq: out has n_x values. */
    public static function influenceWeightsLinear(array $x, float $xq): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('double', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_influence_weights_linear(
            $bX,
            $nX,
            $xq,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_influence_weights_cubic. */
    public static function influenceWeightsCubic(array $x, End $end, float $xq): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $endC = $mem->end(false, $end);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('double', $nOut);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_influence_weights_cubic(
            $bX,
            $nX,
            $endC,
            $xq,
            $bOut,
            $nOut,
            $bWork,
            $nWork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_linear_u. */
    public static function linearU(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_linear_u_cov. */
    public static function linearUCov(array $x, array $y, array $cov, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bCov = $mem->numbers('double', $cov);
        $nCov = count($cov);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u_cov(
            $bX,
            $nX,
            $bY,
            $nY,
            $bCov,
            $nCov,
            $xq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Linear interpolation with uncertainty of the table and of xq; out: 2 values. */
    public static function linearUXq(
        array $x,
        array $y,
        array $uY,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u_xq(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Covariance of the linear values at xq1 and xq2; out: 1 value. */
    public static function covarianceBetweenLinear(
        array $x,
        array $uY,
        float $xq1,
        float $xq2,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_covariance_between_linear(
            $bX,
            $nX,
            $bUY,
            $nUY,
            $xq1,
            $xq2,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values. */
    public static function cubicU(array $x, array $y, array $uY, End $end, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $endC = $mem->end(false, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $endC,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_cubic_u_cov. */
    public static function cubicUCov(array $x, array $y, array $cov, End $end, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bCov = $mem->numbers('double', $cov);
        $nCov = count($cov);
        $endC = $mem->end(false, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u_cov(
            $bX,
            $nX,
            $bY,
            $nY,
            $bCov,
            $nCov,
            $endC,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_cubic_u_xq. */
    public static function cubicUXq(
        array $x,
        array $y,
        array $uY,
        End $end,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $endC = $mem->end(false, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u_xq(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $endC,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value. */
    public static function covarianceBetweenCubic(
        array $x,
        array $uY,
        End $end,
        float $xq1,
        float $xq2,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $endC = $mem->end(false, $end);
        $nWork = (int) (5 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_covariance_between_cubic(
            $bX,
            $nX,
            $bUY,
            $nUY,
            $endC,
            $xq1,
            $xq2,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_pchip_u. */
    public static function pchipU(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_pchip_u_xq. */
    public static function pchipUXq(array $x, array $y, array $uY, float $xq, float $uXq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_u_xq(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_akima_u. */
    public static function akimaU(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_u(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_akima_u_xq. */
    public static function akimaUXq(array $x, array $y, array $uY, float $xq, float $uXq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nX = count($x);
        $bY = $mem->numbers('double', $y);
        $nY = count($y);
        $bUY = $mem->numbers('double', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('double', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('double', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_u_xq(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_fd_weights_f32. */
    public static function fdWeightsF32(float $x0, array $nodes, int $derivativeOrder): array
    {
        $mem = new Mem(Library::ffi());
        $bNodes = $mem->numbers('float', $nodes);
        $nNodes = count($nodes);
        $nOut = (int) ($nNodes);
        $bOut = $mem->buffer('float', $nOut);
        $nWork = (int) ($nNodes);
        $bWork = $mem->buffer('float', $nWork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_weights_f32(
            $x0,
            $bNodes,
            $nNodes,
            $derivativeOrder,
            $bOut,
            $nOut,
            $bWork,
            $nWork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Weights of all orders 0. */
    public static function fdWeightsAllOrdersF32(float $x0, array $nodes, int $maxOrder): array
    {
        $mem = new Mem(Library::ffi());
        $bNodes = $mem->numbers('float', $nodes);
        $nNodes = count($nodes);
        $nOut = (int) (($maxOrder + 1) * $nNodes);
        $bOut = $mem->buffer('float', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_weights_all_orders_f32(
            $x0,
            $bNodes,
            $nNodes,
            $maxOrder,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_fd_stencil_uniform_f32. */
    public static function fdStencilUniformF32(
        int $derivativeOrder,
        int $accuracyOrder,
        int $kind,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $nOut = (int) ($derivativeOrder + $accuracyOrder + 2);
        $bOut = $mem->buffer('float', $nOut);
        $bCount = $mem->scalar('size_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_fd_stencil_uniform_f32(
            $derivativeOrder,
            $accuracyOrder,
            $kind,
            $bOut,
            $nOut,
            $bCount,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $count = (int) $bCount[0];
        return $mem->read($bOut, $count);
    }

    /** Derivative of sampled data at every sample: out has n_x values. */
    public static function derivativeSampledF32(
        array $x,
        array $y,
        int $derivativeOrder,
        int $points,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('float', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_sampled_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $derivativeOrder,
            $points,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Derivative of sampled data at xq (inside the data); out: 1 value. */
    public static function derivativeAtF32(
        array $x,
        array $y,
        float $xq,
        int $derivativeOrder,
        int $points,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_at_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $xq,
            $derivativeOrder,
            $points,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Derivative and its uncertainty at every sample: out and out_u have n_x values. */
    public static function derivativeSampledUF32(
        array $x,
        array $y,
        array $uY,
        int $derivativeOrder,
        int $points,
    ): Series
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('float', $nOut);
        $nOutU = (int) ($nX);
        $bOutU = $mem->buffer('float', $nOutU);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_sampled_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $derivativeOrder,
            $points,
            $bOut,
            $nOut,
            $bOutU,
            $nOutU,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Series($mem->read($bOut, (int) $nOut), $mem->read($bOutU, (int) $nOutU));
    }

    /** Derivative and its uncertainty at xq; out: 2 values (value, uncertainty). */
    public static function derivativeAtUF32(
        array $x,
        array $y,
        array $uY,
        float $xq,
        int $derivativeOrder,
        int $points,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_derivative_at_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $derivativeOrder,
            $points,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Noise gain sqrt(sum w^2) of a weight table; out: 1 value. */
    public static function noiseGainF32(array $weights): array
    {
        $mem = new Mem(Library::ffi());
        $bWeights = $mem->numbers('float', $weights);
        $nWeights = count($weights);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_noise_gain_f32($bWeights, $nWeights, $bOut, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Weights of the table values for linear interpolation at xq: out has n_x values. */
    public static function influenceWeightsLinearF32(array $x, float $xq): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('float', $nOut);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_influence_weights_linear_f32(
            $bX,
            $nX,
            $xq,
            $bOut,
            $nOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_influence_weights_cubic_f32. */
    public static function influenceWeightsCubicF32(array $x, End $end, float $xq): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $endC = $mem->end(true, $end);
        $nOut = (int) ($nX);
        $bOut = $mem->buffer('float', $nOut);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_influence_weights_cubic_f32(
            $bX,
            $nX,
            $endC,
            $xq,
            $bOut,
            $nOut,
            $bWork,
            $nWork,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $nOut);
    }

    /** Call rm_interp_linear_u_f32. */
    public static function linearUF32(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_linear_u_cov_f32. */
    public static function linearUCovF32(array $x, array $y, array $cov, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bCov = $mem->numbers('float', $cov);
        $nCov = count($cov);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u_cov_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bCov,
            $nCov,
            $xq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Linear interpolation with uncertainty of the table and of xq; out: 2 values. */
    public static function linearUXqF32(
        array $x,
        array $y,
        array $uY,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_u_xq_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Covariance of the linear values at xq1 and xq2; out: 1 value. */
    public static function covarianceBetweenLinearF32(
        array $x,
        array $uY,
        float $xq1,
        float $xq2,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_covariance_between_linear_f32(
            $bX,
            $nX,
            $bUY,
            $nUY,
            $xq1,
            $xq2,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values. */
    public static function cubicUF32(array $x, array $y, array $uY, End $end, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $endC = $mem->end(true, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $endC,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_cubic_u_cov_f32. */
    public static function cubicUCovF32(
        array $x,
        array $y,
        array $cov,
        End $end,
        float $xq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bCov = $mem->numbers('float', $cov);
        $nCov = count($cov);
        $endC = $mem->end(true, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u_cov_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bCov,
            $nCov,
            $endC,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Call rm_interp_cubic_u_xq_f32. */
    public static function cubicUXqF32(
        array $x,
        array $y,
        array $uY,
        End $end,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $endC = $mem->end(true, $end);
        $nWork = (int) (4 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_cubic_u_xq_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $endC,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Uncertain((float) $bOut[0], (float) $bOut[1], 'This result has no slope-rule note.');
    }

    /** Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value. */
    public static function covarianceBetweenCubicF32(
        array $x,
        array $uY,
        End $end,
        float $xq1,
        float $xq2,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $endC = $mem->end(true, $end);
        $nWork = (int) (5 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_covariance_between_cubic_f32(
            $bX,
            $nX,
            $bUY,
            $nUY,
            $endC,
            $xq1,
            $xq2,
            $bWork,
            $nWork,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_pchip_u_f32. */
    public static function pchipUF32(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_pchip_u_xq_f32. */
    public static function pchipUXqF32(
        array $x,
        array $y,
        array $uY,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_pchip_u_xq_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_akima_u_f32. */
    public static function akimaUF32(array $x, array $y, array $uY, float $xq): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_u_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** Call rm_interp_akima_u_xq_f32. */
    public static function akimaUXqF32(
        array $x,
        array $y,
        array $uY,
        float $xq,
        float $uXq,
    ): Uncertain
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nX = count($x);
        $bY = $mem->numbers('float', $y);
        $nY = count($y);
        $bUY = $mem->numbers('float', $uY);
        $nUY = count($uY);
        $nWork = (int) (3 * $nX);
        $bWork = $mem->buffer('float', $nWork);
        $out = (int) (2);
        $bOut = $mem->buffer('float', $out);
        $bRuleSwitch = $mem->scalar('int32_t');
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_akima_u_xq_f32(
            $bX,
            $nX,
            $bY,
            $nY,
            $bUY,
            $nUY,
            $xq,
            $uXq,
            $bWork,
            $nWork,
            $bOut,
            $bRuleSwitch,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        $flag = (int) $bRuleSwitch[0];
        $note = $flag === 0
            ? 'The slope rule does not switch.'
            : 'The slope rule switches.';
        return new Uncertain((float) $bOut[0], (float) $bOut[1], $note);
    }

    /** x: n; w: n (output); d: blending degree, d <= n-1. */
    public static function floaterHormannWeights(array $x, int $d): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $n = count($x);
        $w = (int) ($n);
        $bW = $mem->buffer('double', $w);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_floater_hormann_weights($bX, $n, $d, $bW, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bW, (int) $w);
    }

    /** x/y/w: n each; out: 1. */
    public static function barycentricRationalEval(
        array $x,
        array $y,
        ?array $w,
        float $t,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $bW = $w === null ? null : $mem->numbers('double', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_barycentric_rational_eval(
            $bX,
            $bY,
            $bW,
            $n,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** x/y/w: n each; out: 1 (first derivative). */
    public static function barycentricRationalDerivative(
        array $x,
        array $y,
        ?array $w,
        float $t,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $bW = $w === null ? null : $mem->numbers('double', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_barycentric_rational_derivative(
            $bX,
            $bY,
            $bW,
            $n,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** x/y: n each; w: n (work, receives the weights); out: 1. */
    public static function floaterHormann(
        array $x,
        array $y,
        int $d,
        float $t,
        Extrapolate $extrapolate,
    ): Parts
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $bY = $mem->numbers('double', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $w = (int) ($n);
        $bW = $mem->buffer('double', $w);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_floater_hormann(
            $bX,
            $bY,
            $n,
            $d,
            $bW,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Parts(['w' => $mem->read($bW, (int) $w), 'out' => $mem->read($bOut, (int) $out)]);
    }

    /** x: n; w: n (output); d: blending degree, d <= n-1. */
    public static function floaterHormannWeightsF32(array $x, int $d): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $n = count($x);
        $w = (int) ($n);
        $bW = $mem->buffer('float', $w);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_floater_hormann_weights_f32($bX, $n, $d, $bW, \FFI::addr($detail));
        $mem->check($code, $detail);
        return $mem->read($bW, (int) $w);
    }

    /** x/y/w: n each; out: 1. */
    public static function barycentricRationalEvalF32(
        array $x,
        array $y,
        ?array $w,
        float $t,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $bW = $w === null ? null : $mem->numbers('float', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_barycentric_rational_eval_f32(
            $bX,
            $bY,
            $bW,
            $n,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** x/y/w: n each; out: 1 (first derivative). */
    public static function barycentricRationalDerivativeF32(
        array $x,
        array $y,
        ?array $w,
        float $t,
        Extrapolate $extrapolate,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $bW = $w === null ? null : $mem->numbers('float', $w);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($w !== null && count($w) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'w', 'the length does not match');
        }
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_barycentric_rational_derivative_f32(
            $bX,
            $bY,
            $bW,
            $n,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** x/y: n each; w: n (work, receives the weights); out: 1. */
    public static function floaterHormannF32(
        array $x,
        array $y,
        int $d,
        float $t,
        Extrapolate $extrapolate,
    ): Parts
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $bY = $mem->numbers('float', $y);
        $n = count($x);
        if (count($y) !== $n) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        $w = (int) ($n);
        $bW = $mem->buffer('float', $w);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_floater_hormann_f32(
            $bX,
            $bY,
            $n,
            $d,
            $bW,
            $t,
            $extrapolate->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Parts(['w' => $mem->read($bW, (int) $w), 'out' => $mem->read($bOut, (int) $out)]);
    }

    /** Call rm_interp_tricubic_slopes_len. */
    public static function tricubicSlopesLen(int $nx, int $ny, int $nw): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_tricubic_slopes_len($nx, $ny, $nw);
    }

    /** Call rm_interp_rbf_tail_len. */
    public static function rbfTailLen(int $kernel, int $dim): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_rbf_tail_len($kernel, $dim);
    }

    /** Call rm_interp_rbf_coef_len. */
    public static function rbfCoefLen(int $kernel, int $dim, int $n): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_rbf_coef_len($kernel, $dim, $n);
    }

    /** Call rm_interp_rbf_work_len. */
    public static function rbfWorkLen(int $kernel, int $dim, int $n): int
    {
        $mem = new Mem(Library::ffi());
        return (int) $mem->ffi->rm_interp_rbf_work_len($kernel, $dim, $n);
    }

    /** Call rm_interp_linear_nd. */
    public static function linearNd(array $axes, array $z, array $p, Outside $outside): array
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('double', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $bP = $mem->numbers('double', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_nd(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives. */
    public static function linearNdGrad(array $axes, array $z, array $p, Outside $outside): Gradient
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('double', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $bP = $mem->numbers('double', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $ngrad = (int) ($ngrad = $ndim $partial $derivatives);
        $bGrad = $mem->buffer('double', $ngrad);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_nd_grad(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            $bGrad,
            $ngrad,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Gradient((float) $bOut[0], $mem->read($bGrad, (int) $ngrad));
    }

    /** p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
    public static function linear3(
        array $x,
        array $y,
        array $w,
        array $z,
        array $p,
        Outside $outside,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nx = count($x);
        $bY = $mem->numbers('double', $y);
        $ny = count($y);
        $bW = $mem->numbers('double', $w);
        $nw = count($w);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $bP = $mem->numbers('double', $p);
        $out = (int) (4);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear3(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bP,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Value of the nearest knot; out: 1. */
    public static function nearestNd(array $axes, array $z, array $p, Outside $outside): array
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('double', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $bP = $mem->numbers('double', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_nearest_nd(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_tricubic_slopes. */
    public static function tricubicSlopes(array $x, array $y, array $w, array $z): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nx = count($x);
        $bY = $mem->numbers('double', $y);
        $ny = count($y);
        $bW = $mem->numbers('double', $w);
        $nw = count($w);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $nwork = (int) (3 * max($nx, $ny, $nw));
        $bWork = $mem->buffer('double', $nwork);
        $nslopes = (int) ($mem->ffi->rm_interp_tricubic_slopes_len($nx, $ny, $nw));
        $bSlopes = $mem->buffer('double', $nslopes);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_tricubic_slopes(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bWork,
            $nwork,
            $bSlopes,
            $nslopes,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bSlopes, (int) $nslopes);
    }

    /** p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
    public static function tricubic(
        array $x,
        array $y,
        array $w,
        array $z,
        array $slopes,
        array $p,
        Outside $outside,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('double', $x);
        $nx = count($x);
        $bY = $mem->numbers('double', $y);
        $ny = count($y);
        $bW = $mem->numbers('double', $w);
        $nw = count($w);
        $bZ = $mem->numbers('double', $z);
        $nz = count($z);
        $bSlopes = $mem->numbers('double', $slopes);
        $nslopes = count($slopes);
        $bP = $mem->numbers('double', $p);
        $out = (int) (4);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_tricubic(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bSlopes,
            $nslopes,
            $bP,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_rbf_fit. */
    public static function rbfFit(
        int $kernel,
        int $dim,
        array $pts,
        array $y,
        float $shape,
        float $smoothing,
    ): RbfModel
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('double', $pts);
        $bY = $mem->numbers('double', $y);
        $n = count($y);
        if (count($pts) !== $n * $dim) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'pts', 'the length does not match');
        }
        $nwork = (int) ($mem->ffi->rm_interp_rbf_work_len($kernel, $dim, $n));
        $bWork = $mem->buffer('double', $nwork);
        $ncoef = (int) ($mem->ffi->rm_interp_rbf_coef_len($kernel, $dim, $n));
        $bCoef = $mem->buffer('double', $ncoef);
        $cond = (int) (1);
        $bCond = $mem->buffer('double', $cond);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_rbf_fit(
            $kernel,
            $dim,
            $bPts,
            $bY,
            $n,
            $shape,
            $smoothing,
            $bWork,
            $nwork,
            $bCoef,
            $ncoef,
            $bCond,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new RbfModel($mem->read($bCoef, (int) $ncoef), (float) $bCond[0]);
    }

    /** coef from rm_interp_rbf_fit; p: dim values; out: 1. */
    public static function rbfValue(
        int $kernel,
        int $dim,
        array $pts,
        array $coef,
        float $shape,
        array $p,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('double', $pts);
        $n = count($pts);
        $bCoef = $mem->numbers('double', $coef);
        $ncoef = count($coef);
        $bP = $mem->numbers('double', $p);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_rbf_value(
            $kernel,
            $dim,
            $bPts,
            $n,
            $bCoef,
            $ncoef,
            $shape,
            $bP,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Inverse-distance weighting; power: 1 or more; out: 1. */
    public static function idwValue(int $dim, array $pts, array $y, int $power, array $p): array
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('double', $pts);
        $bY = $mem->numbers('double', $y);
        $n = count($y);
        if (count($pts) !== $n * $dim) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'pts', 'the length does not match');
        }
        $bP = $mem->numbers('double', $p);
        $out = (int) (1);
        $bOut = $mem->buffer('double', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_idw_value(
            $dim,
            $bPts,
            $bY,
            $n,
            $power,
            $bP,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_linear_nd_f32. */
    public static function linearNdF32(array $axes, array $z, array $p, Outside $outside): array
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('float', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $bP = $mem->numbers('float', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_nd_f32(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives. */
    public static function linearNdGradF32(
        array $axes,
        array $z,
        array $p,
        Outside $outside,
    ): Gradient
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('float', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $bP = $mem->numbers('float', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $ngrad = (int) ($ngrad = $ndim $partial $derivatives);
        $bGrad = $mem->buffer('float', $ngrad);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear_nd_grad_f32(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            $bGrad,
            $ngrad,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new Gradient((float) $bOut[0], $mem->read($bGrad, (int) $ngrad));
    }

    /** p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
    public static function linear3F32(
        array $x,
        array $y,
        array $w,
        array $z,
        array $p,
        Outside $outside,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nx = count($x);
        $bY = $mem->numbers('float', $y);
        $ny = count($y);
        $bW = $mem->numbers('float', $w);
        $nw = count($w);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $bP = $mem->numbers('float', $p);
        $out = (int) (4);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_linear3_f32(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bP,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Value of the nearest knot; out: 1. */
    public static function nearestNdF32(array $axes, array $z, array $p, Outside $outside): array
    {
        $mem = new Mem(Library::ffi());
        $flat = [];
        $lens = [];
        foreach ($axes as $axis) {
            foreach ($axis as $value) {
                $flat[] = $value;
            }
            $lens[] = count($axis);
        }
        $bAxes = $mem->numbers('float', $flat);
        $bAxisLen = $mem->numbers('size_t', $lens);
        $ndim = count($axes);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $bP = $mem->numbers('float', $p);
        $np = count($p);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_nearest_nd_f32(
            $bAxes,
            $bAxisLen,
            $ndim,
            $bZ,
            $nz,
            $bP,
            $np,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_tricubic_slopes_f32. */
    public static function tricubicSlopesF32(array $x, array $y, array $w, array $z): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nx = count($x);
        $bY = $mem->numbers('float', $y);
        $ny = count($y);
        $bW = $mem->numbers('float', $w);
        $nw = count($w);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $nwork = (int) (3 * max($nx, $ny, $nw));
        $bWork = $mem->buffer('float', $nwork);
        $nslopes = (int) ($mem->ffi->rm_interp_tricubic_slopes_len($nx, $ny, $nw));
        $bSlopes = $mem->buffer('float', $nslopes);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_tricubic_slopes_f32(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bWork,
            $nwork,
            $bSlopes,
            $nslopes,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bSlopes, (int) $nslopes);
    }

    /** p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
    public static function tricubicF32(
        array $x,
        array $y,
        array $w,
        array $z,
        array $slopes,
        array $p,
        Outside $outside,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bX = $mem->numbers('float', $x);
        $nx = count($x);
        $bY = $mem->numbers('float', $y);
        $ny = count($y);
        $bW = $mem->numbers('float', $w);
        $nw = count($w);
        $bZ = $mem->numbers('float', $z);
        $nz = count($z);
        $bSlopes = $mem->numbers('float', $slopes);
        $nslopes = count($slopes);
        $bP = $mem->numbers('float', $p);
        $out = (int) (4);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_tricubic_f32(
            $bX,
            $nx,
            $bY,
            $ny,
            $bW,
            $nw,
            $bZ,
            $nz,
            $bSlopes,
            $nslopes,
            $bP,
            $outside->value,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Call rm_interp_rbf_fit_f32. */
    public static function rbfFitF32(
        int $kernel,
        int $dim,
        array $pts,
        array $y,
        float $shape,
        float $smoothing,
    ): RbfModel
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('float', $pts);
        $bY = $mem->numbers('float', $y);
        $n = count($y);
        if (count($pts) !== $n * $dim) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'pts', 'the length does not match');
        }
        $nwork = (int) ($mem->ffi->rm_interp_rbf_work_len($kernel, $dim, $n));
        $bWork = $mem->buffer('float', $nwork);
        $ncoef = (int) ($mem->ffi->rm_interp_rbf_coef_len($kernel, $dim, $n));
        $bCoef = $mem->buffer('float', $ncoef);
        $cond = (int) (1);
        $bCond = $mem->buffer('float', $cond);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_rbf_fit_f32(
            $kernel,
            $dim,
            $bPts,
            $bY,
            $n,
            $shape,
            $smoothing,
            $bWork,
            $nwork,
            $bCoef,
            $ncoef,
            $bCond,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return new RbfModel($mem->read($bCoef, (int) $ncoef), (float) $bCond[0]);
    }

    /** coef from rm_interp_rbf_fit; p: dim values; out: 1. */
    public static function rbfValueF32(
        int $kernel,
        int $dim,
        array $pts,
        array $coef,
        float $shape,
        array $p,
    ): array
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('float', $pts);
        $n = count($pts);
        $bCoef = $mem->numbers('float', $coef);
        $ncoef = count($coef);
        $bP = $mem->numbers('float', $p);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_rbf_value_f32(
            $kernel,
            $dim,
            $bPts,
            $n,
            $bCoef,
            $ncoef,
            $shape,
            $bP,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }

    /** Inverse-distance weighting; power: 1 or more; out: 1. */
    public static function idwValueF32(int $dim, array $pts, array $y, int $power, array $p): array
    {
        $mem = new Mem(Library::ffi());
        $bPts = $mem->numbers('float', $pts);
        $bY = $mem->numbers('float', $y);
        $n = count($y);
        if (count($pts) !== $n * $dim) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'pts', 'the length does not match');
        }
        $bP = $mem->numbers('float', $p);
        $out = (int) (1);
        $bOut = $mem->buffer('float', $out);
        $detail = $mem->detail();
        $code = $mem->ffi->rm_interp_idw_value_f32(
            $dim,
            $bPts,
            $bY,
            $n,
            $power,
            $bP,
            $bOut,
            \FFI::addr($detail),
        );
        $mem->check($code, $detail);
        return $mem->read($bOut, (int) $out);
    }
}
