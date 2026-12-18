"""Turn the tables of tests/fixtures into one binary file of fixed-size records for replay.cob.

Standard library only. Usage: python3 -I cobol/test/gen_cases.py <fixtures dir> <output file>
Every number is copied from a table by parsing it; none is typed here. Rows that the C call
cannot express (end codes that need a struct by value, a length that differs from n) are left out
and counted in the line it prints.
"""

import struct
import sys
from pathlib import Path

METHODS = {"spline_periodic": 1, "pchip": 2, "akima": 3, "makima": 4, "hermite": 5, "linear": 6,
           "bilinear": 7, "bicubic": 8}
KINDS = {"TooFewPoints": 1, "NotIncreasing": 2, "NotFinite": 3, "LengthMismatch": 4,
         "BufferTooShort": 5, "InvalidInput": 6, "OutsideGrid": 7, "OutOfRange": 8}
NX, NY, NZ = 9, 9, 30
# int32 x 8, then doubles: k, x[9], y[9], d[9], z[30], p1, p2, expv[3], exps[9], sc[3]
HEAD = struct.Struct("<8i")
BODY = struct.Struct("<" + "d" * (1 + NX + NY + 9 + NZ + 2 + 3 + 9 + 3))


def num(text: str) -> float:
    """Parse a table cell; a dash is zero."""
    return 0.0 if text == "-" else float(text)


def arr(text: str, size: int) -> tuple[list[float], list[float]]:
    """Parse a comma list; return it and a copy padded with zeros to size."""
    values = [] if text == "-" else [float(v) for v in text.split(",")]
    return values, values + [0.0] * (size - len(values))


def rows(path: Path | str) -> list[dict[str, str]]:
    """Read a tab-separated table into one dict per row."""
    lines = [ln.rstrip("\n").split("\t") for ln in Path(path).read_text().splitlines()
             if ln and not ln.startswith("#")]
    head = lines[0]
    return [dict(zip(head, ln, strict=False)) for ln in lines[1:]]


def record(kind: int, method: int, row: dict[str, str], prec: int) -> bytes:
    """Pack one table row into a fixed-size record."""
    err = row["error"]
    ek = 0 if err == "-" else KINDS[err.split(":")[0]]
    ext = 1 if row.get("ext", "end") == "end" else 0
    x, xp = arr(row["x"], NX)
    y, yp = arr(row["y"], NY)
    z, zp = arr(row.get("z", "-"), NZ)
    _d, dp = arr(row.get("extra", "-"), 9)
    exps = [0.0] * 9
    expv = [0.0] * 3
    sc = [0.0] * 3
    p = [0.0, 0.0]
    if kind == 1:
        exps = arr(row["slopes"], 9)[1]
        sc[0] = num(row["scale"])
    elif kind == 2:
        p[0] = num(row["t"])
        expv = [num(row["value"]), num(row["d1"]), -1.0 if row["d2"] == "-" else num(row["d2"])]
        sc = [num(row["s0"]), num(row["s1"]), num(row["s2"])]
    elif kind == 3:
        p = [num(row["a"]), num(row["b"])]
        expv[0] = num(row["integral"])
        sc[0] = num(row["scale"])
    else:
        p = [num(row["px"]), num(row["py"])]
        expv = [num(row["value"]), num(row["dx"]), num(row["dy"])]
        sc = [num(row["s0"]), num(row["sx"]), num(row["sy"])]
    k = num(row["k"]) if row["k"] != "-" else 0.0
    head = HEAD.pack(kind, method, ek, ext, len(x), len(y), len(z), prec)
    return head + BODY.pack(k, *xp, *yp, *dp, *zp, *p, *expv, *exps, *sc)


def main() -> None:
    """Read the tables and write the binary file."""
    fixtures, out = Path(sys.argv[1]), Path(sys.argv[2])
    data, kept, left = [], 0, 0
    for suffix, prec in (("", 64), ("_f32", 32)):
        for name, kind in (("slopes", 1), ("points", 2), ("integrals", 3), ("grid2d", 4)):
            for row in rows(fixtures / f"{name}{suffix}.tsv"):
                method = METHODS.get(row["item"])
                bad = method is None or "LengthMismatch" in row["error"]
                if bad:
                    left += 1
                    continue
                data.append(record(kind, method, row, prec))
                kept += 1
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(b"".join(data))
    print(f"gen_cases: {kept} records, {left} rows left out, {HEAD.size + BODY.size} bytes each")


main()
