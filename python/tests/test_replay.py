"""Replay native fixture traces through the Python package with identical result bits."""

from __future__ import annotations

import os
import re
import struct
from pathlib import Path
from typing import TYPE_CHECKING, Any, NamedTuple

import pyrmathinterp as rm

if TYPE_CHECKING:
    from collections.abc import Callable

# Trace function -> (package function, positions of integer arguments in the packed input).
FUNCTIONS = {
    "check_grid": ("check_grid", (0,)),
    "check_values": ("check_values", ()),
    "find_interval": ("find_interval", ()),
    "linear_eval": ("linear_eval", (1,)),
    "linear_integral": ("linear_integral", (2,)),
    "cubic_eval": ("cubic_eval", (1,)),
    "cubic_integral": ("cubic_integral", (2,)),
    "cubic_spline_slopes": ("cubic_spline_slopes", (2,)),
    "periodic_spline_slopes": ("periodic_spline_slopes", (0,)),
    "pchip_slopes": ("pchip_slopes", (0,)),
    "akima_slopes": ("akima_slopes", (0,)),
    "makima_slopes": ("makima_slopes", (0,)),
    "linear_values_sorted": ("linear_values_sorted", (0,)),
    "cubic_values_sorted": ("cubic_values_sorted", (0,)),
    "bilinear": ("bilinear", (2, 3)),
    "bicubic_slopes": ("bicubic_slopes", (0, 1)),
    "bicubic": ("bicubic", (2, 3)),
}
_HEX = re.compile(r"[0-9a-f]{16}")


class Row(NamedTuple):
    """One native call, with f32 inputs and outputs widened to f64 in the trace."""

    precision: str
    file: str
    case: str
    name: str
    rule: int
    args: tuple[float, ...]
    status: int
    results: tuple[str, ...]
    field: str


def decode_bits(text: str) -> tuple[float, ...]:
    """Decode the big-endian hex representation of IEEE 754 double bits."""
    if text == "-":
        return ()
    cells = text.split(",")
    assert all(_HEX.fullmatch(cell) for cell in cells), "invalid trace bits"
    return tuple(struct.unpack(">d", bytes.fromhex(cell))[0] for cell in cells)


def decode_line(line: str) -> Row:
    """Decode a call using the format emitted by fixture_results.rs."""
    cells = line.split("\t")
    assert len(cells) == 10, "trace must have ten columns"
    tag, precision, file, case, name, rule, args, status, results, field = cells
    # The checked-in generator emits C; accept R for the packet's named format too.
    assert tag in {"C", "R"}, "invalid call tag"
    assert precision in {"f64", "f32"}, "invalid precision"
    decode_bits(results)
    return Row(
        precision,
        file,
        case,
        name,
        int(rule),
        decode_bits(args),
        int(status),
        () if results == "-" else tuple(results.split(",")),
        "" if field == "-" else field,
    )


def read_rows() -> tuple[list[Row], int]:
    """Read the required trace, checking that its count terminator is last."""
    path = os.environ.get("RICEMATH_INTERP_RESULTS")
    assert path, "RICEMATH_INTERP_RESULTS must name the native fixture trace"
    rows = []
    end = None
    for line in Path(path).read_text(encoding="ascii").splitlines():
        assert end is None, "END must be the last line"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), "invalid END count"
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    assert rows, "fixture trace must contain calls"
    return rows, end


def package_name(row: Row) -> str:
    """Return the mapped public function name for the row's precision."""
    return FUNCTIONS[row.name][0] + ("_f32" if row.precision == "f32" else "")


def grid_arguments(row: Row, head: list, x: list, rest: list) -> tuple:
    """Split a 2-D grid's remaining axes, values and optional slopes."""
    ny = head[-1]
    y, rest = rest[:ny], rest[ny:]
    if row.name == "bicubic_slopes":
        return x, y, rest
    if row.name == "bilinear":
        return x, y, rest, head[:2], row.rule
    nodes = len(x) * ny
    return x, y, rest[:nodes], rest[nodes:], head[:2], row.rule


def curve_arguments(row: Row, head: list, x: list, rest: list) -> tuple:
    """Split a 1-D curve and its evaluation or integration arguments."""
    nx = len(x)
    y, rest = rest[:nx], rest[nx:]
    prefix = (x, y)
    if row.name.startswith("cubic"):
        prefix += (rest[:nx],)
        rest = rest[nx:]
    if row.name.endswith("values_sorted"):
        return (*prefix, rest, row.rule)
    if row.name.endswith("integral"):
        return (*prefix, head[0], head[1], row.rule)
    return (*prefix, head[0], row.rule)


def arguments(row: Row) -> tuple:
    """Unpack the native ABI's flat arrays into the public Python arguments."""
    name, a, rule = row.name, list(row.args), row.rule
    positions = FUNCTIONS[name][1]
    for pos in positions:
        assert a[pos] >= 0, "negative integer argument"
        assert a[pos].is_integer(), "fractional integer argument"
        a[pos] = int(a[pos])
    if name == "check_grid":
        return a[1:], a[0]
    if name == "check_values":
        return (a,)
    if name == "find_interval":
        return a[1:], a[0]
    fixed = positions[-1] + 1
    head, tail = a[:fixed], a[fixed:]
    nx = head[positions[0]]
    x, rest = tail[:nx], tail[nx:]
    if name in {"bilinear", "bicubic", "bicubic_slopes"}:
        return grid_arguments(row, head, x, rest)
    if name.endswith("slopes"):
        return (x, rest, (rule, head[0], head[1])) if name == "cubic_spline_slopes" else (x, rest)
    return curve_arguments(row, head, x, rest)


def compare_call(row: Row) -> None:
    """Check one public call's status, result bits and error detail field."""
    function = getattr(rm, package_name(row))
    output = None
    error = None
    try:
        output = function(*arguments(row))
    except rm.InterpError as caught:
        error = caught
    if error is not None:
        assert (error.status & 255, error.name) == (row.status, row.field), "error status/detail"
        assert not row.results, "error row has results"
        return
    assert row.status == 0, f"expected error status {row.status}"
    assert not row.field, "success row has error detail"
    if isinstance(output, rm.Gradient):
        output = (output.value, output.dx, output.dy)
    elif output is None:
        output = ()
    elif isinstance(output, (int, float)):
        output = (output,)
    actual = tuple(struct.pack(">d", float(value)).hex() for value in output)
    assert actual == row.results, f"result bits {actual} != {row.results}"


def check_coverage(rows: list[Row], end: int) -> None:
    """Require complete mappings and callable public functions before replay."""
    assert len(rows) == end, f"call count {len(rows)} != END {end}"
    unknown = {row.name for row in rows} - FUNCTIONS.keys()
    assert not unknown, f"unmapped trace functions: {sorted(unknown)}"
    missing = {
        package_name(row) for row in rows if not callable(getattr(rm, package_name(row), None))
    }
    assert not missing, f"missing Python package functions: {sorted(missing)}"


def test_fixture_rows_replay() -> None:
    """Given a native trace, when replayed, then every call has equal status and bits."""
    rows, end = read_rows()
    check_coverage(rows, end)
    differences = []
    count = 0
    for row in rows:
        try:
            compare_call(row)
        except (AssertionError, AttributeError, TypeError, ValueError) as error:
            count += 1
            if len(differences) < 10:
                differences.append(f"{row.precision} {row.file} {row.case} {row.name}: {error}")
    assert not count, f"{count} replay differences (first ten):\n" + "\n".join(differences)


def test_backend_in_use() -> None:
    """Given PYRMATHINTERP_EXPECT_BACKEND, when the package is imported, then that layer is in use."""
    want = os.environ.get("PYRMATHINTERP_EXPECT_BACKEND")
    if want:
        backend = vars(rm)["_BACKEND"]
        assert want == backend, f"backend {backend}, want {want}"


def test_every_function_covered() -> None:
    """Given a trace, when checked, then every function is mapped and END matches."""
    rows, end = read_rows()
    check_coverage(rows, end)


FRESH = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
_VALUES = {
    "points": (("value", "s0"), ("d1", "s1"), ("d2", "s2")),
    "integrals": (("integral", "scale"),),
    "grid2d": (("value", "s0"), ("dx", "sx"), ("dy", "sy")),
    "slopes": (("slopes", "scale"),),
}
_SLOPES = {
    "pchip": "pchip_slopes",
    "akima": "akima_slopes",
    "makima": "makima_slopes",
    "spline_periodic": "periodic_spline_slopes",
}
_ENDS = {"spline_not_a_knot": rm.EndKind.NOT_A_KNOT, "spline_natural": rm.EndKind.NATURAL}


def fresh_rows() -> list[dict[str, str]]:
    """Read the generated fresh cases as dictionaries keyed by column."""
    lines = [ln for ln in FRESH.read_text(encoding="ascii").splitlines() if not ln.startswith("#")]
    names = lines[0].split("\t")
    return [dict(zip(names, ln.split("\t"), strict=True)) for ln in lines[1:]]


def numbers(row: dict[str, str], key: str) -> list[float]:
    """Parse a comma list of decimal numbers; a dash is the empty list."""
    return [] if row[key] in {"", "-"} else [float(v) for v in row[key].split(",")]


def _fn(row: dict[str, str], name: str) -> Callable[..., Any]:
    """Return the package function of the row's precision."""
    return getattr(rm, name + ("_f32" if row["type"] == "f32" else ""))


def _one(row: dict[str, str], key: str) -> float:
    """Return the first number of a column, or zero when it is empty."""
    return (numbers(row, key) or [0.0])[0]


def _fresh_grid(
    row: dict[str, str], x: list[float], y: list[float], z: list[float], ext: rm.Extrapolate
) -> list[float]:
    """Run one fresh two-dimensional grid case."""
    p = [_one(row, "px"), _one(row, "py")]
    if row["item"] == "bilinear":
        g = _fn(row, "bilinear")(x, y, z, p, ext)
    else:
        g = _fn(row, "bicubic")(x, y, z, _fn(row, "bicubic_slopes")(x, y, z), p, ext)
    return [g.value, g.dx, g.dy]


def _fresh_slopes(
    row: dict[str, str], x: list[float], y: list[float], extra: list[float]
) -> list[float]:
    """Compute the slopes of one fresh one-dimensional cubic case."""
    item = row["item"]
    ends = {"spline_clamped": rm.EndKind.CLAMPED, "spline_second": rm.EndKind.SECOND_DERIVATIVE}
    if item == "hermite":
        return extra
    if item in _SLOPES:
        return _fn(row, _SLOPES[item])(x, y)
    if item in ends:
        return _fn(row, "cubic_spline_slopes")(x, y, (int(ends[item]), extra[0], extra[1]))
    return _fn(row, "cubic_spline_slopes")(x, y, _ENDS[item])


def fresh_call(row: dict[str, str]) -> list[float]:
    """Run one fresh case through the package function of its precision."""
    x, y, z, extra = (numbers(row, k) for k in ("x", "y", "z", "extra"))
    ext = rm.Extrapolate.ERROR if row["ext"] == "error" else rm.Extrapolate.END_PIECE
    item, kind = row["item"], row["kind"]
    if kind == "grid2d":
        return _fresh_grid(row, x, y, z, ext)
    if item == "linear":
        if kind == "integrals":
            return [_fn(row, "linear_integral")(x, y, _one(row, "a"), _one(row, "b"), ext)]
        return list(_fn(row, "linear_eval")(x, y, _one(row, "t"), ext))
    d = _fresh_slopes(row, x, y, extra)
    if kind == "slopes":
        return d.copy()
    if kind == "integrals":
        return [_fn(row, "cubic_integral")(x, y, d, _one(row, "a"), _one(row, "b"), ext)]
    return list(_fn(row, "cubic_eval")(x, y, d, _one(row, "t"), ext))


def test_fresh_rows_replay() -> None:
    """Given fresh cases in both precisions, when replayed, then values and errors agree."""
    failures: list[str] = []
    counts: dict[tuple[str, str], int] = {}
    for row in fresh_rows():
        eps = 2.0**-23 if row["type"] == "f32" else 2.0**-52
        counts[row["type"], row["kind"]] = counts.get((row["type"], row["kind"]), 0) + 1
        try:
            got, error = fresh_call(row), None
        except rm.InterpError as caught:
            got, error = [], caught
        if row["error"] != "-":
            if error is None or type(error).__name__ != row["error"] + "Error" or error.kind != 7:
                failures.append(f"{row['case']} {row['item']}: error {error!r} want {row['error']}")
            continue
        if error is not None:
            failures.append(f"{row['case']} {row['item']}: unexpected {error!r}")
            continue
        for j, v in enumerate(got):
            col = _VALUES[row["kind"]][min(j, len(_VALUES[row["kind"]]) - 1)]
            want = numbers(row, col[0])
            if not want:
                continue
            bound = float(row["k"]) * eps * float(row[col[1]])
            if not abs(v - want[min(j, len(want) - 1)]) <= bound:
                failures.append(f"{row['case']} {row['item']} {col[0]}[{j}]: {v} vs {want}")
    assert len(counts) == 8, f"expected 4 kinds in two precisions, got {sorted(counts)}"
    assert not failures, f"{len(failures)} fresh failures (first ten):\n" + "\n".join(failures[:10])


def _probe(failures: list[str], label: str, kind: str, call: object) -> None:
    """Call `call`; record a failure unless it raises the error of C kind name `kind`."""
    try:
        call()  # type: ignore[operator]
    except rm.InterpError as error:
        if error.kind_name != kind:
            failures.append(f"{label}: {error.kind_name} ({error}), want {kind}")
    except TypeError as error:
        if kind != "TypeError":
            failures.append(f"{label}: TypeError ({error}), want {kind}")
    else:
        failures.append(f"{label}: no error, want {kind}")


def test_null_and_length_status() -> None:
    """Given empty, mismatched and None inputs, when called, then the C kind name is raised.

    The Python API takes sequences and passes their lengths itself, so a C null pointer with a
    non-zero length cannot be expressed and null_pointer is unreachable. None where a sequence is
    expected fails in the package before the C call with TypeError, not an InterpError (finding
    F3-P1 in docs/sverif/report.md); the probe records that and that the library stays usable.
    """
    failures: list[str] = []
    x, y, d = [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 0.0, 2.0, 1.0], [0.0] * 5
    gx, gy, z, s = [0.0, 1.0], [0.0, 2.0], [2.0, 8.0, 1.0, 7.0], [0.0] * 12
    for sfx in ("", "_f32"):
        f = {name: getattr(rm, name + sfx) for name in FUNCTIONS}
        curves = {
            "cubic_spline_slopes": lambda x, y, _d, f=f: f["cubic_spline_slopes"](x, y, 0),
            "periodic_spline_slopes": lambda x, y, _d, f=f: f["periodic_spline_slopes"](x, y),
            "pchip_slopes": lambda x, y, _d, f=f: f["pchip_slopes"](x, y),
            "akima_slopes": lambda x, y, _d, f=f: f["akima_slopes"](x, y),
            "makima_slopes": lambda x, y, _d, f=f: f["makima_slopes"](x, y),
            "linear_eval": lambda x, y, _d, f=f: f["linear_eval"](x, y, 0.5),
            "linear_integral": lambda x, y, _d, f=f: f["linear_integral"](x, y, 0.5, 1.0),
            "cubic_eval": lambda x, y, d, f=f: f["cubic_eval"](x, y, d, 0.5),
            "cubic_integral": lambda x, y, d, f=f: f["cubic_integral"](x, y, d, 0.5, 1.0),
            "linear_values_sorted": lambda x, y, _d, f=f: f["linear_values_sorted"](x, y, [0.5]),
            "cubic_values_sorted": lambda x, y, d, f=f: f["cubic_values_sorted"](x, y, d, [0.5]),
        }
        for name, call in curves.items():
            label = name + sfx
            _probe(failures, f"{label} empty", "too_few_points", lambda c=call: c([], [], []))
            _probe(failures, f"{label} short y", "length_mismatch", lambda c=call: c(x, y[:4], d))
            _probe(
                failures, f"{label} long y", "length_mismatch", lambda c=call: c(x, [*y, 1.0], d)
            )
            _probe(failures, f"{label} None y", "TypeError", lambda c=call: c(x, None, d))
        for name in ("cubic_eval", "cubic_integral", "cubic_values_sorted"):
            label, call = name + sfx, curves[name]
            _probe(failures, f"{label} empty d", "length_mismatch", lambda c=call: c(x, y, []))
            _probe(failures, f"{label} None d", "TypeError", lambda c=call: c(x, y, None))
        assert f["linear_values_sorted"](x, y, []) == [], f"empty t is valid{sfx}"
        probes = {
            "check_grid empty": ("too_few_points", lambda f=f: f["check_grid"]([], 2)),
            "check_grid None": ("TypeError", lambda f=f: f["check_grid"](None, 2)),
            "check_values None": ("TypeError", lambda f=f: f["check_values"](None)),
            "find_interval empty": ("too_few_points", lambda f=f: f["find_interval"]([], 0.5)),
            "bilinear empty": ("too_few_points", lambda f=f: f["bilinear"]([], [], [], (0.5, 1.0))),
            "bilinear short z": (
                "length_mismatch",
                lambda f=f: f["bilinear"](gx, gy, z[:3], (0.5, 1.0)),
            ),
            "bilinear None z": ("TypeError", lambda f=f: f["bilinear"](gx, gy, None, (0.5, 1.0))),
            "bicubic_slopes empty": ("too_few_points", lambda f=f: f["bicubic_slopes"]([], [], [])),
            "bicubic_slopes short z": (
                "length_mismatch",
                lambda f=f: f["bicubic_slopes"](gx, gy, z[:3]),
            ),
            "bicubic empty slopes": (
                "length_mismatch",
                lambda f=f: f["bicubic"](gx, gy, z, [], (0.5, 1.0)),
            ),
            "bicubic short slopes": (
                "length_mismatch",
                lambda f=f: f["bicubic"](gx, gy, z, s[1:], (0.5, 1.0)),
            ),
            "bicubic None slopes": (
                "TypeError",
                lambda f=f: f["bicubic"](gx, gy, z, None, (0.5, 1.0)),
            ),
        }
        for label, (kind, call) in probes.items():
            _probe(failures, label + sfx, kind, call)
        # The library stays usable after every failed call.
        assert f["pchip_slopes"]([0.0, 1.0, 2.0], [0.0, 1.0, 2.0]) == [1.0, 1.0, 1.0]
    assert not failures, f"{len(failures)} probe failures:\n" + "\n".join(failures)
