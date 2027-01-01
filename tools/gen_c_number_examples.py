"""Replay every bound f32 example in the shared list against its plain C form."""

from __future__ import annotations

import asyncio
import csv
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMS = runpy.run_path(str(ROOT / "tools/gen_number_forms.py"))
FORMAT = runpy.run_path(str(ROOT / "tools/gen_c_number_forms.py"))["format_source"]
TARGET = ROOT / "capi/tests/generated_number_forms.rs"


def declarations(
    function: object, example: str, precision: str
) -> tuple[list[str], dict]:
    """Turn the Rust example's literals into storage owned by the C caller."""
    args = FORMS["split_top"](example)
    types, lines = {}, []
    for param, arg in zip(function.params, args, strict=True):
        name = (
            "fit" if function.name == "aaa_eval" and param.name == "out" else param.name
        )
        if name in {"name", "len"}:
            continue
        if name == "axes":
            axes = FORMS["split_top"](arg[2:-1])
            values = [v for axis in axes for v in FORMS["items_of"](axis)]
            lines += [
                f"let axis_len = [{', '.join(str(len(FORMS['items_of'](a))) for a in axes)}_usize];"
            ]
            arg = "&[" + ", ".join(values) + "]"
        if arg.startswith(("&[", "&mut [", "[")):
            arg = arg.removeprefix("&mut ").removeprefix("&")
            arg = re.sub(r"_(?:f32|f64)", "", arg)
            kind = "array"
            mutable = "mut " if param.kind == "out" else ""
            lines.append(f"let {mutable}{name}: [{precision}; _] = {arg};")
        elif arg in {"None", "EndCondition::Natural", "BsplineEnd::NotAKnot"}:
            kind = "special"
        else:
            kind = "scalar"
            if param.kind == "real":
                lines.append(f"let {name}: {precision} = {arg};")
            elif "::" not in arg:
                lines.append(f"let {name} = {arg};")
            else:
                kind = "special"
        types[name] = (kind, param.kind, arg)
    return lines, types


def argument(param: str, types: dict, precision: str) -> str:
    """Map a C argument to the example storage, lengths or documented enum code."""
    name = param.rsplit(maxsplit=1)[-1].lstrip("*")
    if name == "detail":
        return "core::ptr::null_mut()"
    if name == "grid":
        return "&raw const grid"
    if "rm_interp_end" in param:
        return f"c::RmInterpEnd::<{precision}> {{ kind: 1, left: 0., right: 0. }}"
    if name in {"left", "right"}:
        return "core::ptr::null()"
    if name in {"nend", "extrapolate", "outside", "end", "ignored"}:
        return "0"
    if name == "kernel":
        return "1"
    if name == "axis_len":
        return "axis_len.as_ptr()"
    if name == "ndim":
        return "axis_len.len()"
    if name == "n":
        source = next(
            (n for n in ("x", "z", "pts", "v") if types.get(n, (None,))[0] == "array"),
            "",
        )
        return f"{source}.len()" + (" / dim" if source == "pts" else "")
    if name.startswith("n") and name not in types:
        return name[1:].lstrip("_") + ".len()"
    if "*" in param:
        if name in types and types[name][2] == "None":
            return "core::ptr::null()"
        if name in types and types[name][0] == "array":
            return f"{name}.as_" + (
                "ptr()" if param.startswith("const ") else "mut_ptr()"
            )
        return (
            f"&raw mut {name}"
            if "size_t" in param or name == "rule_switch"
            else f"{name}.as_mut_ptr()"
        )
    return name


def example_call(function: object, row: dict, params: list[str], precision: str) -> str:
    """Return one precision's call and all observable numeric outputs."""
    lines, types = declarations(function, row["example"], precision)
    suffix = "_f32" if precision == "f32" else ""
    if any("*grid" in p for p in params):
        lines.append(
            f"let grid = c::RmInterpGrid2::<{precision}> {{ x: x.as_ptr(), nx: x.len(), y: y.as_ptr(), ny: y.len(), z: z.as_ptr() }};"
        )
    if any(p.endswith(" px") for p in params):
        lines += ["let px = p[0];", "let py = p[1];"]
    outputs, counts = [], []
    for param in params:
        if "*" not in param or param.startswith("const "):
            continue
        name = param.split()[-1].lstrip("*")
        if name == "detail":
            continue
        if "size_t" in param or name == "rule_switch":
            lines.append(f"let mut {name} = 0;")
            counts.append(name)
        else:
            if name not in types:
                size = "2" if "Result<(" in function.result else "1"
                array = re.search(r"Result<\[f64; (\d+)\]", function.result)
                size = array[1] if array else size
                size = "8" if name == "info" else size
                lines.append(f"let mut {name} = [0_{precision}; {size}];")
            if name != "work":
                outputs.append(name)
    call = ", ".join(argument(p, types, precision) for p in params)
    lines += [
        "// SAFETY: arrays are live and aligned; writable storage is disjoint.",
        f"assert_eq!(unsafe {{ c::rm_interp_{function.name}{suffix}({call}) }}, 0);",
        "let " + ("mut " if outputs else "") + "values = Vec::<f64>::new();",
    ]
    for name in outputs:
        convert = ".map(f64::from)" if precision == "f32" else ""
        lines.append(f"values.extend({name}.into_iter(){convert});")
    # Counts and flags in these small examples all fit i32 exactly.
    lines.append(
        "(values, vec!["
        + ", ".join(
            n if n == "rule_switch" else f"i32::try_from({n}).unwrap()" for n in counts
        )
        + "])"
    )
    return "\n".join(lines)


def generate() -> str:
    """Generate one f32/plain comparison for each applicable shared-list row."""
    with (ROOT / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    header = (ROOT / "capi/include/ricemath_interp.h").read_text()
    tests = [
        "//! @generated by tools/gen_c_number_examples.py. Do not edit.",
        "use ricemath_interp_capi as c;",
    ]
    for module in sorted({row["module"] for row in rows}):
        for function in FORMS["read_module"](module):
            row = next(
                r
                for r in rows
                if r["module"] == module and r["function"] == function.name
            )
            match = re.search(
                r"rm_interp_" + function.name + r"_f32\(([^)]*)\)", header
            )
            if row["f64"] == "-" or row["f32"] == "-" or not match:
                continue
            params = match[1].split(", ")
            single = example_call(function, row, params, "f32")
            double = example_call(function, row, params, "f64")
            tests += [
                f"#[test]\nfn {function.name}_shared_example() {{",
                f"let (single, single_counts): (Vec<f64>, Vec<i32>) = {{ {single} }};",
                f"let (double, double_counts): (Vec<f64>, Vec<i32>) = {{ {double} }};",
                "assert_eq!(single_counts, double_counts);",
                "assert_eq!(single.len(), double.len());",
                "for (single, double) in single.into_iter().zip(double) {",
                "assert!((single-double).abs() <= 1e-4 * double.abs().max(1.),",
                '"single={single}, double={double}");',
                "}",
                "}",
            ]
    return asyncio.run(FORMAT("\n".join(tests) + "\n"))


def main() -> int:
    """Write example tests, or compare them with --check."""
    expected = generate()
    if "--check" in sys.argv:
        if not TARGET.exists() or TARGET.read_text() != expected:
            print("C number examples are stale")
            return 1
    else:
        TARGET.write_text(expected)
    print("C number examples are current")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
