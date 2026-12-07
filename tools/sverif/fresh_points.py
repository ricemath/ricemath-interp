"""Generate independent release probes; upstream paths supply packages, never source text."""

from __future__ import annotations

import argparse
import importlib
import sys
from datetime import UTC, datetime
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING, Protocol

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable
    from types import ModuleType
ROOT = Path(__file__).resolve().parents[2]


class _Upstream(Protocol):
    """Callable route X interpolator with an antiderivative operation."""

    __call__: Callable
    integrate: Callable


def upstream_value(
    oracle: ModuleType,
    upstream: _Upstream | None,
    kind: str,
    record: dict[str, str],
    x: list[float],
) -> str:
    """Return a route X value where the generator has a compatible interpolator."""
    if upstream is None or record["error"] != "-":
        return "-"
    if kind == "grid2d":
        return oracle.fmt(float(upstream(float(record["px"]), float(record["py"]))))
    if kind == "points":
        return oracle.fmt(float(upstream(float(record["t"]))))
    if kind == "integrals":
        return oracle.fmt(
            float(upstream.integrate(float(record["a"]), float(record["b"])))
        )
    return oracle.fmt_list(upstream(x, 1))

PROPS_COLUMNS = ["item", "case", "kind", "x", "y", "z", "extra", "pts", "expect", "scale", "k"]
PROPS_ITEMS = [
    "pchip",
    "akima",
    "makima",
    "spline_natural",
    "spline_clamped",
    "spline_second",
    "spline_not_a_knot",
    "spline_periodic",
]


def _fmt(values: Iterable[object]) -> str:
    """Format numbers as shortest round-trip text, comma separated."""
    return ",".join(repr(float(v)) for v in values)  # type: ignore[arg-type]


def _row(item: str, case: str, kind: str, **cols: object) -> str:
    """Join one row of slope_props.tsv; absent columns are a dash."""
    scale = float(cols.pop("scale", 1.0))  # type: ignore[arg-type]
    cells = [item, case, kind, *(str(cols.pop(c, "-")) for c in PROPS_COLUMNS[3:9])]
    assert not cols, cols
    return "\t".join([*cells, repr(scale), "64"])


def _end(item: str, extra: list[float]) -> tuple:
    """Return the end condition tuple of a spline item."""
    kind = {
        "spline_natural": "natural",
        "spline_clamped": "clamped",
        "spline_second": "second",
        "spline_not_a_knot": "not_a_knot",
    }[item]
    return (kind, *extra) if extra else (kind,)


def _mp_slopes(
    methods: ModuleType, item: str, x: list[float], y: list[float], extra: list[float]
) -> list:
    """Return route S slopes of one item at 60 digits."""
    mp = methods.mpmath
    xs, ys = [mp.mpf(v) for v in x], [mp.mpf(v) for v in y]
    if item == "pchip":
        return methods.pchip(xs, ys, mp.mpf)
    if item in ("akima", "makima"):
        return methods.akima(xs, ys, mp.mpf, modified=item == "makima")
    if item == "spline_periodic":
        return methods.periodic_mp(x, y)
    return methods.spline_mp(x, y, _end(item, extra))


def _c2_scales(methods: ModuleType, x: list[float], y: list[float], end: tuple) -> list[float]:
    """Return the largest first and second derivative at the knots."""
    d = methods.spline_mp(x, y, end)
    s1 = s2 = 1.0
    for t in x:
        _, v1, v2 = methods.hermite_basis_mp(x, y, d, t)
        s1, s2 = max(s1, abs(float(v1))), max(s2, abs(float(v2)))
    return [s1, s2]


def _quad_rows(methods: ModuleType, x: list[float], y: list[float], case: str) -> list[str]:
    """Return derivative quadrature rows for each piece of a not-a-knot spline."""
    mp = methods.mpmath
    d = methods.spline_mp(x, y, ("not_a_knot",))

    def deriv(t: object) -> object:
        return methods.hermite_basis_mp(x, y, d, t)[1]

    def value(t: object) -> object:
        return methods.hermite_basis_mp(x, y, d, t)[0]

    rows = []
    for i in range(len(x) - 1):
        a = mp.mpf(x[i]) + (x[i + 1] - x[i]) / 8
        b = mp.mpf(x[i + 1]) - (x[i + 1] - x[i]) / 4
        diff = value(b) - value(a)
        quad = mp.quad(deriv, [a, b])
        assert abs(diff - quad) < mp.mpf(10) ** -40
        rows.append(
            _row(
                "spline_not_a_knot",
                f"quad-{case}-{i}",
                "quad",
                x=_fmt(x),
                y=_fmt(y),
                pts=_fmt([a, b]),
                expect=_fmt([quad]),
                scale=max(1.0, abs(float(diff))),
            )
        )
    return rows


def _slope_rows(methods: ModuleType) -> list[str]:
    """Build node slope, C2 scale and quadrature rows for small and long grids."""
    rows: list[str] = []
    for seed in range(3):
        for n in (2, 3, 4, 7):
            x = [-1.5 + seed / 16 + i * (0.5 + i / 16 + seed / 32) for i in range(n)]
            y = [((i * 5 + seed * 3) % 11 - 5) / 8 for i in range(n)]
            ends = {
                "spline_clamped": [(seed + 3) / 8, -(seed + 7) / 8],
                "spline_second": [(seed + 5) / 16, -(seed + 2) / 8],
            }
            for item in PROPS_ITEMS:
                if item == "spline_periodic" and n < 3:
                    continue
                yy = [*y[:-1], y[0]] if item == "spline_periodic" else y
                extra = ends.get(item, [])
                d = _mp_slopes(methods, item, x, yy, extra)
                case = f"n{n}-s{seed}"
                common = {"x": _fmt(x), "y": _fmt(yy), "extra": _fmt(extra) if extra else "-"}
                scale = max([1.0, *(abs(float(v)) for v in d)])
                rows.append(
                    _row(item, case, "slopes", **common, expect=_fmt(d), scale=scale)
                )
                if n >= 4 and item.startswith("spline_") and item != "spline_periodic":
                    scales = _c2_scales(methods, x, yy, _end(item, extra))
                    rows.append(_row(item, case, "c2", **common, expect=_fmt(scales)))
                if n >= 4 and item == "spline_not_a_knot":
                    rows += _quad_rows(methods, x, yy, case)
    return rows


def _tensor_rows(methods: ModuleType) -> list[str]:
    """Build tensor node rows and central gradient rows."""
    mp = methods.mpmath
    rows: list[str] = []

    def slopes(lx: list, lv: list) -> list:
        return methods.spline_mp(lx, lv, ("not_a_knot",))

    for seed in range(3):
        for nx, ny in ((2, 2), (2, 3), (3, 2), (3, 3), (3, 4), (5, 4), (6, 6)):
            x = [-1.0 + seed / 16 + i * (0.5 + i / 16) for i in range(nx)]
            y = [0.25 - seed / 32 + j * (0.375 + j / 32) for j in range(ny)]
            z = [
                a * b / 4 + a * a / 8 - b / 4 + ((i * 3 + j * 5 + seed) % 7) / 16
                for i, a in enumerate(x)
                for j, b in enumerate(y)
            ]
            nodes = methods.bicubic_slopes(x, y, z, slopes, mp.mpf)
            flat = [v for part in nodes for v in part]
            scale = max([1.0, *(abs(float(v)) for v in flat)])
            case = f"{nx}x{ny}-s{seed}"
            grid = {"x": _fmt(x), "y": _fmt(y), "z": _fmt(z)}
            rows.append(
                _row("bicubic", case, "tensor", **grid, expect=_fmt(flat), scale=scale)
            )
            if nx >= 3 and ny >= 3:
                rows += _gradient_rows(methods, (x, y, z), case)
    return rows


def _gradient_rows(
    methods: ModuleType, grid: tuple[list[float], list[float], list[float]], case: str
) -> list[str]:
    """Return rows with the value and central differences of route S at two points."""
    mp = methods.mpmath
    x, y, z = grid
    h = mp.mpf(2) ** -40
    rows = []
    for fx, fy in ((0.3125, 0.40625), (0.6875, 0.8125)):
        px = mp.mpf(x[0]) + (x[-1] - x[0]) * fx
        py = mp.mpf(y[0]) + (y[-1] - y[0]) * fy

        def f(a: object, b: object) -> object:
            return methods.bicubic_nested_mp(x, y, z, a, b)[0]

        v = f(px, py)
        dx = (f(px + h, py) - f(px - h, py)) / (2 * h)
        dy = (f(px, py + h) - f(px, py - h)) / (2 * h)
        rows.append(
            _row(
                "bicubic",
                f"grad-{case}-{fx}",
                "grad",
                x=_fmt(x),
                y=_fmt(y),
                z=_fmt(z),
                pts=_fmt([px, py]),
                expect=_fmt([v, dx, dy]),
                scale=max(1.0, *(abs(float(t)) for t in (v, dx, dy))),
            )
        )
    return rows


def slope_props(methods: ModuleType) -> list[str]:
    """Build every row of slope_props.tsv from route S at 60 digits."""
    methods.mpmath.mp.dps = 60
    return [*_slope_rows(methods), *_tensor_rows(methods)]


def main() -> None:
    """Replay new grids through the existing O/S/X generator stages."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path, action="append", default=[])
    args = parser.parse_args()
    sys.path[:0] = [str(p) for p in args.upstream_src]
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    oracle = importlib.import_module("gen_fixtures")
    methods = importlib.import_module("methods")
    columns = list(dict.fromkeys(chain.from_iterable(oracle.COLUMNS.values())))
    columns.remove("k")
    columns += ["kind", "type", "upstream", "k"]
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
            f"mpmath {oracle.mpmath.__version__} upstream {oracle.scipy.__version__}"
        ),
        "\t".join(columns),
    ]
    stats = oracle.Stats()
    for precision in ("f64", "f32"):
        old_grids = set()
        suffix = "_f32" if precision == "f32" else ""
        for kind in oracle.COLUMNS:
            text = (ROOT / f"tests/fixtures/{kind}{suffix}.tsv").read_text()
            rows = [
                line.split("\t")
                for line in text.splitlines()
                if not line.startswith("#")
            ]
            old_grids.update(tuple(map(float, r[2].split(","))) for r in rows[1:])
        for seed in range(6):
            x = [-1.8125 + seed / 64 + i * (0.6875 + i / 32) for i in range(6)]
            assert tuple(oracle.rnd(v, precision) for v in x) not in old_grids
            y = [((i * 7 + seed * 3) % 13 - 6) / 8 for i in range(6)]
            case = {
                "case": f"fresh-{seed}",
                "x": x,
                "y": y,
                "d": y,
                "clamp": (0.375, -0.875),
                "second": (0.625, -0.25),
            }
            for item in oracle.ITEMS_1D:
                current = case.copy()
                if item == "spline_periodic":
                    current["y"] = [*y[:-1], y[0]]
                groups = vars(oracle)["_OneDCase"](
                    precision, stats, item, current, 2
                ).run()[:3]
                extra = oracle.end_of(item, current)
                upstream = oracle.scipy_1d(item, x, current["y"], extra)
                for kind, rows in zip(
                    ("slopes", "points", "integrals"), groups, strict=True
                ):
                    for row in rows:
                        record = dict(zip(oracle.COLUMNS[kind], row, strict=True))
                        record.update(kind=kind, type=precision, upstream="-")
                        record["upstream"] = upstream_value(
                            oracle, upstream, kind, record, x
                        )
                        lines.append(
                            "\t".join(str(record.get(c, "-")) for c in columns)
                        )
            gy = [v + 0.09375 for v in x]
            z = [a * b / 8 + a * a / 16 - b / 4 for a in x for b in gy]
            for item in oracle.ITEMS_2D:
                grid = {"case": f"fresh-{seed}", "x": x, "y": gy, "z": z}
                runner = vars(oracle)["_TwoDCase"](precision, stats, item, grid)
                for row in runner.run():
                    record = dict(zip(oracle.COLUMNS["grid2d"], row, strict=True))
                    record.update(kind="grid2d", type=precision, upstream="-")
                    record["upstream"] = upstream_value(
                        oracle, vars(runner).get("sp"), "grid2d", record, x
                    )
                    lines.append("\t".join(str(record.get(c, "-")) for c in columns))
            assert methods.find_interval(x, x[-1]) == len(x) - 2
    assert not stats.x_differ, stats.x_differ
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")
    props = ROOT / "tests/sverif/generated/slope_props.tsv"
    version = oracle.mpmath.__version__
    head = f"# generator: tools/sverif/fresh_points.py slope_props mpmath {version}"
    body = "\n".join([head, "\t".join(PROPS_COLUMNS), *slope_props(methods)])
    props.write_text(body + "\n")
    print(f"fresh rows: {len(lines) - 2}; X checks: {stats.x_checked}")


if __name__ == "__main__":
    main()
