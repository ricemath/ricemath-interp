<?php

declare(strict_types=1);

namespace RiceMath\Interp;

/** Reason codes of the C library. The names match the C status names. */
enum ErrorKind: int
{
    case OK = 0;
    case TOO_FEW_POINTS = 1;
    case NOT_INCREASING = 2;
    case NOT_FINITE = 3;
    case LENGTH_MISMATCH = 4;
    case BUFFER_TOO_SHORT = 5;
    case INVALID_INPUT = 6;
    case OUTSIDE_GRID = 7;
    case OUT_OF_RANGE = 8;
    case NULL_POINTER = 9;
    case PANIC = 10;
    case UNKNOWN_ERROR = 11;

    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::UNKNOWN_ERROR;
    }
}

/** What to do when a point is outside the knots. */
enum Extrapolate: int
{
    case Error = 0;
    case EndPiece = 1;
}

/** What to do when a point is outside a grid of several axes. */
enum Outside: int
{
    case Error = 0;
    case Edge = 1;
    case Extend = 2;
}

/** End condition of a cubic spline. */
readonly class End
{
    public function __construct(
        public int $kind,
        public float $left,
        public float $right,
    ) {
    }

    public static function notAKnot(): self
    {
        return new self(0, 0.0, 0.0);
    }

    public static function natural(): self
    {
        return new self(1, 0.0, 0.0);
    }

    public static function clamped(float $left, float $right): self
    {
        return new self(2, $left, $right);
    }

    public static function secondDerivative(float $left, float $right): self
    {
        return new self(3, $left, $right);
    }
}

/** Value and first derivative. */
readonly class Eval2
{
    public function __construct(
        public float $value,
        public float $derivative,
    ) {
    }
}

/** Value, first derivative and second derivative. */
readonly class Eval3
{
    public function __construct(
        public float $value,
        public float $derivative,
        public float $secondDerivative,
    ) {
    }
}

/** Value and the two first partial derivatives of a surface. */
readonly class Surface
{
    public function __construct(
        public float $value,
        public float $dx,
        public float $dy,
    ) {
    }
}

/**
 * A value, its standard deviation, and a note.
 * The note says whether a slope rule switches, or that the call has no such flag.
 */
readonly class Uncertain
{
    public function __construct(
        public float $value,
        public float $standardDeviation,
        public string $note,
    ) {
    }
}

/** Knots and coefficients of a B-spline. */
readonly class Knots
{
    /** @param list<float> $knots @param list<float> $coefficients */
    public function __construct(
        public array $knots,
        public array $coefficients,
    ) {
    }
}

/** B-spline basis values and the span index. */
readonly class Basis
{
    /** @param list<float> $values */
    public function __construct(
        public array $values,
        public int $span,
    ) {
    }
}

/** Fitted values, slopes and the three info numbers of a smoothing spline. */
readonly class Smoothing
{
    /** @param list<float> $fit @param list<float> $slopes */
    public function __construct(
        public array $fit,
        public array $slopes,
        public float $lambda,
        public float $edf,
        public float $sse,
    ) {
    }
}

/** Coefficients and the condition estimate of a radial-basis fit. */
readonly class RbfModel
{
    /** @param list<float> $coefficients */
    public function __construct(
        public array $coefficients,
        public float $condition,
    ) {
    }
}

/** A value and one partial derivative for each axis. */
readonly class Gradient
{
    /** @param list<float> $partials */
    public function __construct(
        public float $value,
        public array $partials,
    ) {
    }
}

/** Sampled values and the standard deviation at each sample. */
readonly class Series
{
    /** @param list<float> $values @param list<float> $uncertainty */
    public function __construct(
        public array $values,
        public array $uncertainty,
    ) {
    }
}

/** Named parts of a call that returns more than one array. */
readonly class Parts
{
    /** @param array<string, list<float>|float|int> $parts */
    public function __construct(public array $parts)
    {
    }
}

/**
 * The error of one call. The kind is an enum. The other fields are the C error detail.
 */
final class InterpException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $code,
        public readonly int $position,
        public readonly int $set,
        public readonly int $expected,
        public readonly int $found,
        public readonly int $index,
        public readonly float $expectedValue,
        public readonly float $foundValue,
        public readonly string $field,
        public readonly string $reason,
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ' (' . $field . ')';
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text);
    }

    public static function fromDetail(\FFI $ffi, int $code, \FFI\CData $detail): self
    {
        $kind = ErrorKind::fromCode($ffi->rm_interp_error_kind($code));
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);

        return new self(
            $kind,
            $code,
            ($code >> 8) - 1,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
            $field,
            $reason,
        );
    }

    public static function make(ErrorKind $kind, string $field, string $reason): self
    {
        return new self($kind, $kind->value, -1, 0, 0, 0, 0, 0.0, 0.0, $field, $reason);
    }
}

/** Loads the C library. Order: RICEMATH_INTERP_LIB, then php/lib/, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** @var list<string> */
    private const NAMES = [
        'libricemath_interp_capi.so',
        'libricemath_interp_capi.dylib',
        'ricemath_interp_capi.dll',
    ];

    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::open();
        }

        return self::$ffi;
    }

    public static function open(): \FFI
    {
        $path = __DIR__ . '/declarations.h';
        $decl = file_get_contents($path);
        if ($decl === false) {
            throw InterpException::make(ErrorKind::UNKNOWN_ERROR, 'library', 'declarations.h is missing');
        }
        $tried = [];
        $env = getenv('RICEMATH_INTERP_LIB');
        if ($env === false || $env === '') {
            $tried[] = 'RICEMATH_INTERP_LIB is unset';
        } else {
            $tried[] = 'RICEMATH_INTERP_LIB=' . $env;
            if (is_file($env)) {
                return \FFI::cdef($decl, $env);
            }
            $tried[] = 'not a file: ' . $env;
        }
        $dir = dirname(__DIR__) . '/lib';
        foreach (self::NAMES as $name) {
            $file = $dir . '/' . $name;
            $tried[] = $file;
            if (is_file($file)) {
                return \FFI::cdef($decl, $file);
            }
        }
        foreach (self::NAMES as $name) {
            $tried[] = 'system search ' . $name;
            set_error_handler(static function (int $severity, string $message) use (&$tried, $name): bool {
                $tried[] = 'system search failed for ' . $name . ': ' . $message;

                return true;
            });
            try {
                return \FFI::cdef($decl, $name);
            } catch (\Throwable $error) {
                $tried[] = 'system search failed for ' . $name . ': ' . $error->getMessage();
            } finally {
                restore_error_handler();
            }
        }
        $text = 'Could not load the ricemath-interp C library. Tried: ' . implode('; ', $tried);
        throw InterpException::make(ErrorKind::UNKNOWN_ERROR, 'library', $text);
    }
}

/** Keeps FFI buffers alive until the C call returns. */
final class Mem
{
    /** @var list<\FFI\CData> */
    public array $keep = [];

    public function __construct(public \FFI $ffi)
    {
    }

    /** @param list<int|float> $values */
    public function numbers(string $ctype, array $values): \FFI\CData
    {
        $count = max(count($values), 1);
        $buf = $this->ffi->new($ctype . '[' . $count . ']');
        foreach ($values as $i => $value) {
            $buf[$i] = $value;
        }
        $this->keep[] = $buf;

        return $buf;
    }

    public function buffer(string $ctype, int $n): \FFI\CData
    {
        $count = max($n, 1);
        $buf = $this->ffi->new($ctype . '[' . $count . ']');
        $this->keep[] = $buf;

        return $buf;
    }

    public function scalar(string $ctype): \FFI\CData
    {
        $buf = $this->ffi->new($ctype . '[1]');
        $this->keep[] = $buf;

        return $buf;
    }

    public function detail(): \FFI\CData
    {
        $buf = $this->ffi->new('rm_interp_error_detail');
        $this->keep[] = $buf;

        return $buf;
    }

    public function ptr(string $ctype, \FFI\CData $buf): \FFI\CData
    {
        return $this->ffi->cast($ctype, \FFI::addr($buf[0]));
    }

    public function end(bool $wide, End $end): \FFI\CData
    {
        $type = $wide ? 'rm_interp_end_f32' : 'rm_interp_end';
        $buf = $this->ffi->new($type);
        $buf->kind = $end->kind;
        $buf->left = $end->left;
        $buf->right = $end->right;
        $this->keep[] = $buf;

        return $buf;
    }

    /** @param list<float> $x @param list<float> $y @param list<float>|null $d */
    public function curve(bool $wide, array $x, array $y, ?array $d, int $extrapolate): \FFI\CData
    {
        if (count($y) !== count($x)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'y', 'the length does not match');
        }
        if ($d !== null && count($d) !== count($x)) {
            throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'd', 'the length does not match');
        }
        $num = $wide ? 'float' : 'double';
        $type = $wide ? 'rm_interp_curve_f32' : 'rm_interp_curve';
        $cptr = $wide ? 'const float*' : 'const double*';
        $buf = $this->ffi->new($type);
        $buf->x = $this->ptr($cptr, $this->numbers($num, $x));
        $buf->y = $this->ptr($cptr, $this->numbers($num, $y));
        if ($d === null) {
            $buf->d = null;
        } else {
            $buf->d = $this->ptr($cptr, $this->numbers($num, $d));
        }
        $buf->n = count($x);
        $buf->extrapolate = $extrapolate;
        $this->keep[] = $buf;

        return $buf;
    }

    /** @param list<float> $x @param list<float> $y @param list<float> $z */
    public function grid(bool $wide, array $x, array $y, array $z): \FFI\CData
    {
        $num = $wide ? 'float' : 'double';
        $type = $wide ? 'rm_interp_grid2_f32' : 'rm_interp_grid2';
        $cptr = $wide ? 'const float*' : 'const double*';
        $buf = $this->ffi->new($type);
        $buf->x = $this->ptr($cptr, $this->numbers($num, $x));
        $buf->nx = count($x);
        $buf->y = $this->ptr($cptr, $this->numbers($num, $y));
        $buf->ny = count($y);
        $buf->z = $this->ptr($cptr, $this->numbers($num, $z));
        $this->keep[] = $buf;

        return $buf;
    }

    public function check(int $code, \FFI\CData $detail): void
    {
        if ($code !== 0) {
            throw InterpException::fromDetail($this->ffi, $code, $detail);
        }
    }

    /** @return list<float> */
    public function read(\FFI\CData $buf, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $buf[$i];
        }

        return $out;
    }
}
