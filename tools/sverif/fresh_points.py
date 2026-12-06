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
    from collections.abc import Callable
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
    print(f"fresh rows: {len(lines) - 2}; X checks: {stats.x_checked}")


if __name__ == "__main__":
    main()
