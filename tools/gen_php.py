"""Generate the PHP FFI declarations, wrappers and the function table.

Run: python3 -I tools/gen_php.py
Check: python3 -I tools/gen_php.py --check
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_interp.h"
DECL = ROOT / "php" / "src" / "declarations.h"
INTERP = ROOT / "php" / "src" / "Interp.php"
PAGE = ROOT / "php" / "README.md"

NUMS = frozenset({"double", "float", "size_t", "int32_t", "uint32_t", "uint64_t"})
CURVES = frozenset({"rm_interp_curve", "rm_interp_curve_f32"})
GRIDS = frozenset({"rm_interp_grid2", "rm_interp_grid2_f32"})
ENDS = frozenset({"rm_interp_end", "rm_interp_end_f32"})
CURVE_STEMS = frozenset(
    {
        "linear_eval",
        "linear_integral",
        "cubic_eval",
        "cubic_integral",
        "linear_values_sorted",
        "cubic_values_sorted",
    }
)
GRID_STEMS = frozenset({"bilinear", "bicubic_slopes", "bicubic"})
TOKEN = re.compile(r"rm_interp_[A-Za-z0-9_]+|[A-Za-z_][A-Za-z0-9_]*|\d+|.")
PROTO = re.compile(
    r"((?:const\s+char\s*\*|size_t|int32_t)\s*rm_interp_\w+\s*\([^;]*\);)",
    re.DOTALL,
)
PARAM_RE = re.compile(
    r"^(?P<const>const\s+)?(?P<base>[A-Za-z_]\w*)\s*(?P<ptr>\*+)?\s*(?P<name>[A-Za-z_]\w*)$"
)


@dataclass
class Param:
    """One C parameter."""

    base: str
    const: bool
    ptr: bool
    name: str


@dataclass
class Fn:
    """One C function."""

    name: str
    ret: str
    params: list[Param]
    comment: str
    proto: str


@dataclass
class Out:
    """One value the PHP method returns."""

    name: str
    var: str
    length: str
    kind: str


def die(text: str) -> None:
    """Stop with text on stderr."""
    print(text, file=sys.stderr)
    raise SystemExit(1)


def camel(stem: str) -> str:
    """Join stem words in camel case."""
    parts = stem.split("_")
    return parts[0] + "".join(part[:1].upper() + part[1:] for part in parts[1:])


def php_var(name: str) -> str:
    """Turn a C name into a PHP variable name without the dollar sign."""
    return camel(name)


def method_of(c_name: str) -> tuple[str, str, bool]:
    """Return the stem, the PHP method name and whether the call is float."""
    raw = c_name.removeprefix("rm_interp_")
    wide = raw.endswith("_f32")
    stem = raw[:-4] if wide else raw
    method = camel(stem) + ("F32" if wide else "")
    return stem, method, wide


def norm(name: str) -> str:
    """Lower-case a name and drop every sign that is not a letter or a digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    match = PARAM_RE.match(" ".join(text.split()))
    if match is None:
        die(f"bad parameter: {text}")
    return Param(
        base=match.group("base"),
        const=bool(match.group("const")),
        ptr=bool(match.group("ptr")),
        name=match.group("name"),
    )


def split_params(src: str) -> list[str]:
    """Split a parameter list on commas that are not inside parentheses."""
    if src.strip() in ("", "void"):
        return []
    parts: list[str] = []
    depth = 0
    cur: list[str] = []
    for char in src:
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        if char == "," and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(char)
    tail = "".join(cur).strip()
    if tail:
        parts.append(tail)
    return parts


def preceding_comment(text: str, start: int) -> str:
    """Return the comment that ends immediately before start."""
    index = start
    while index > 0 and text[index - 1] in " \t\r\n":
        index -= 1
    if index < 2 or text[index - 2 : index] != "*/":
        return ""
    begin = text.rfind("/*", 0, index)
    if begin < 0:
        return ""
    raw = text[begin + 2 : index - 2]
    lines = [re.sub(r"^\s*\*", "", line).strip() for line in raw.splitlines()]
    return " ".join(line for line in lines if line)


def split_head(head: str) -> tuple[str, str]:
    """Split a return type and a function name."""
    match = re.search(r"(rm_interp_\w+)\s*$", head)
    if match is None:
        text = f"bad function head: {head}"
        die(text)
    name = match.group(1)
    return head[: match.start()].strip(), name


def parse_header(text: str) -> tuple[list[str], list[Fn]]:
    """Read struct typedefs and function prototypes from the C header."""
    bare = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    kept = [
        line
        for line in bare.splitlines()
        if not line.startswith("#") and 'extern "C"' not in line
    ]
    structs: list[str] = []
    seen: set[str] = set()
    struct_re = r"typedef struct \w+ \{.*?\}\s*(?:\w+\s*)?;"
    for block in re.findall(struct_re, "\n".join(kept), flags=re.DOTALL):
        name = re.search(r"typedef struct (\w+)", block)
        if name is None or name.group(1) in seen:
            continue
        seen.add(name.group(1))
        structs.append(" ".join(block.split()))
    functions: list[Fn] = []
    for match in PROTO.finditer(text):
        proto = " ".join(match.group(1).split())
        head, params_src = proto.split("(", 1)
        params_src = params_src.removesuffix(";").removesuffix(")").strip()
        ret, name = split_head(head)
        functions.append(
            Fn(
                name=name,
                ret=" ".join(ret.split()),
                params=[parse_param(part) for part in split_params(params_src)],
                comment=preceding_comment(text, match.start()),
                proto=proto,
            )
        )
    if not functions:
        die("the header has no function")
    return structs, functions


def declarations(structs: list[str], functions: list[Fn]) -> str:
    """Build the C text that FFI::cdef loads. No preprocessor lines."""
    lines = [
        "/* DO NOT EDIT. tools/gen_php.py writes this file. */",
        "/* Declarations for FFI. Each type is here one time. */",
        "",
    ]
    lines.extend(structs)
    lines.append("")
    lines.extend(fn.proto for fn in functions)
    lines.append("")
    return "\n".join(lines)


def clean_phrase(phrase: str) -> str:
    """Keep the length part of a comment phrase."""
    text = phrase.strip()
    if " (" in text:
        text = text.split(" (", 1)[0].strip()
    if text.endswith(" each"):
        text = text[: -len(" each")].strip()
    text = re.sub(r"\s+values?$", "", text)
    return text.strip()


def comment_lengths(comment: str) -> dict[str, str]:
    """Map a buffer name to the length phrase in the comment."""
    text = re.sub(r"\s+", " ", comment)
    found: dict[str, str] = {}
    for match in re.finditer(r"(?:^|;)\s*([A-Za-z0-9_.* /]+):\s*([^.;]+)", text):
        phrase = clean_phrase(match.group(2))
        for name in re.split(r"[ /]+", match.group(1).strip()):
            short = name.strip().lstrip("*")
            if "." in short:
                short = short.split(".")[-1]
            if short:
                found[short] = phrase
    work = re.search(r"work needs ([^.;]+)", text)
    if work:
        found["work"] = clean_phrase(work.group(1))
    both = re.search(r"out and out_u have ([^.;]+?) values", text)
    if both:
        found["out"] = clean_phrase(both.group(1))
        found["out_u"] = clean_phrase(both.group(1))
    one = re.search(r"out has ([^.;]+?) values", text)
    if one:
        found["out"] = clean_phrase(one.group(1))
    return found


def compile_expr(phrase: str) -> str:
    """Turn a C length phrase into a PHP expression."""
    text = phrase.strip().rstrip(".")
    for prefix in ("nout >= ", "nwork >= ", "nslopes >= ", "ncoef >= ", "nc = ", "nt = ", ">= "):
        if text.startswith(prefix):
            text = text[len(prefix) :].strip()
    parts: list[str] = []
    for tok in TOKEN.findall(text):
        if tok.startswith("rm_interp_") or tok == "max":
            parts.append(tok)
        elif re.fullmatch(r"[A-Za-z_]\w*", tok):
            parts.append("$" + php_var(tok))
        elif tok in "+-*/":
            parts.append(f" {tok} ")
        else:
            parts.append(tok)
    compiled = "".join(parts)
    compiled = re.sub(
        r"rm_interp_[A-Za-z0-9_]+\(",
        lambda match: "$mem->ffi->" + match.group(0),
        compiled,
    )
    return re.sub(r"\s+", " ", compiled).strip()


def special_length(stem: str, name: str) -> str | None:
    """Return a length expression that the comment does not state."""
    table = {
        ("fd_weights", "work"): "$nNodes",
        ("fd_stencil_uniform", "out"): "$derivativeOrder + $accuracyOrder + 2",
        ("bspline_basis_derivs", "out"): "($order + 1) * ($k + 1)",
        ("linear_nd_grad", "grad"): "$ndim",
        ("pchip_u_xq", "work"): "3 * $nX",
        ("akima_u_xq", "work"): "3 * $nX",
        ("tricubic_slopes", "work"): "3 * max($nx, $ny, $nw)",
        ("tricubic_slopes", "slopes"): "$mem->ffi->rm_interp_tricubic_slopes_len($nx, $ny, $nw)",
        ("rbf_fit", "work"): "$mem->ffi->rm_interp_rbf_work_len($kernel, $dim, $n)",
        ("rbf_fit", "coef"): "$mem->ffi->rm_interp_rbf_coef_len($kernel, $dim, $n)",
        ("bspline_interpolate_end", "t"): "$end === 0 ? $n + $k + 1 : $n + (2 * $k)",
        ("bspline_interpolate_end", "c"): "$end === 0 ? $n : $n + $k - 1",
        ("bspline_interpolate_end", "work"): "$mem->ffi->rm_interp_bspline_work_len($nc, $k)",
        ("smoothing_spline_lambda", "work"): "$mem->ffi->rm_interp_smoothing_spline_work_len($n)",
        ("smoothing_spline_sse", "work"): "$mem->ffi->rm_interp_smoothing_spline_work_len($n)",
        ("smoothing_spline_gcv", "work"): "$mem->ffi->rm_interp_smoothing_spline_work_len($n)",
        ("aaa_fit", "out"): "3 * $maxDegree",
        ("aaa_fit", "work"): "$mem->ffi->rm_interp_aaa_work_len($n, $maxDegree)",
    }
    return table.get((stem, name))


def length_of(stem: str, name: str, lengths: dict[str, str]) -> str:
    """Return the PHP length of one buffer."""
    chosen = special_length(stem, name)
    if chosen is None and name in lengths:
        try:
            chosen = compile_expr(lengths[name])
        except re.error:
            chosen = "MISSING"
    if chosen is None and stem.startswith("smoothing_spline_") and name in {"fit", "slopes"}:
        chosen = "$n"
    if chosen is None and name == "info":
        chosen = "3"
    if chosen is None and name == "out":
        chosen = "1"
    if chosen is None:
        chosen = "MISSING"
    return chosen


def is_work(name: str, phrase: str) -> bool:
    """Say whether a writable buffer is scratch space."""
    if name == "work":
        return True
    return "work" in phrase.lower() and "output" not in phrase.lower()


def count_source(size_name: str, pending: list[Param]) -> str:
    """Choose which array's count is the C size argument."""
    named = {
        "n_x": "x",
        "nx": "x",
        "n_y": "y",
        "ny": "y",
        "n_u_y": "u_y",
        "n_nodes": "nodes",
        "n_weights": "weights",
        "n_out": "out",
        "nout": "out",
        "nend": "left",
        "nfit": "fit",
        "ncoef": "coef",
        "nslopes": "slopes",
        "nwork": "work",
        "ndim": "axes",
        "ngrad": "grad",
        "np": "p",
        "nt": "t",
        "nc": "c",
        "nz": "z",
        "nw": "w",
    }
    names = {param.name for param in pending}
    if size_name in named and named[size_name] in names:
        return named[size_name]
    if size_name.startswith("n_") and size_name[2:] in names:
        return size_name[2:]
    for name in ("x", "y", "z", "nodes", "t", "v", "f"):
        if name in names:
            return name
    for param in reversed(pending):
        if param.name not in ("pts", "w"):
            return param.name
    return pending[0].name


def bvar(name: str) -> str:
    """Return the PHP name of a C buffer."""
    text = php_var(name)
    return "$b" + text[:1].upper() + text[1:]


def lenvar(name: str) -> str:
    """Return the PHP name of a C length."""
    return "$" + php_var(name)


def mismatch(field: str, test: str) -> list[str]:
    """Return PHP lines that reject a bad length."""
    call = (
        "throw InterpException::make(ErrorKind::LENGTH_MISMATCH, "
        f"'{field}', 'the length does not match');"
    )
    return [f"if ({test}) {{", f"    {call}", "}"]


def doc_line(fn: Fn) -> str:
    """Return a one-line PHP doc comment."""
    text = fn.comment.split(".")[0].strip()
    text = re.sub(r"\s+", " ", text)
    if not text or len(text) > 90:
        text = f"Call {fn.name}"
    return f"    /** {text}. */"


def signature(method: str, php_params: list[str], ret: str) -> list[str]:
    """Return the PHP signature lines."""
    joined = ", ".join(php_params)
    one = f"    public static function {method}({joined}): {ret}"
    if len(one) <= 100:
        return [one]
    lines = [f"    public static function {method}("]
    lines.extend(f"        {param}," for param in php_params)
    lines.append(f"    ): {ret}")
    return lines


def call_lines(fn: Fn, args: list[str], *, has_detail: bool) -> list[str]:
    """Return the lines that call the C function."""
    packed = ", ".join(args)
    call = f"$mem->ffi->{fn.name}({packed})"
    if not has_detail and fn.ret == "size_t":
        return [f"return (int) {call};"]
    if not has_detail and fn.ret.startswith("const char"):
        # PHP FFI already returns a const char * as a string.
        return [f"return {call};"]
    if fn.name == "rm_interp_error_kind":
        return [f"return ErrorKind::fromCode((int) {call});"]
    if len(call) <= 92:
        lines = [f"$code = {call};"]
    else:
        lines = [f"$code = $mem->ffi->{fn.name}("]
        lines.extend(f"    {arg}," for arg in args)
        lines.append(");")
    if has_detail:
        lines.append("$mem->check($code, $detail);")
    return lines


def shape_fixed(fn: Fn, outs: list[Out]) -> tuple[str, list[str]] | None:
    """Return the PHP shape of a call that has no output buffer."""
    if fn.ret == "size_t" and not outs:
        return "int", []
    if fn.ret.startswith("const char"):
        return "string", []
    if fn.name.endswith("error_kind") and not outs:
        return "ErrorKind", []
    return None


def shape_surface(stem: str, by: dict[str, Out]) -> tuple[str, list[str]] | None:
    """Return the PHP shape of an evaluation that fills one small buffer."""
    if stem == "linear_eval":
        var = by["out"].var
        text = f"return new Eval2((float) {var}[0], (float) {var}[1]);"
        return "Eval2", [text]
    if stem == "cubic_eval":
        var = by["out"].var
        text = f"return new Eval3((float) {var}[0], (float) {var}[1], (float) {var}[2]);"
        return "Eval3", [text]
    if stem in ("bilinear", "bicubic"):
        var = by["out"].var
        text = f"return new Surface((float) {var}[0], (float) {var}[1], (float) {var}[2]);"
        return "Surface", [text]
    return None


def uncertain_lines(by: dict[str, Out], names: set[str]) -> list[str]:
    """Return the lines that build an Uncertain value."""
    var = by["out"].var
    if "rule_switch" not in names:
        text = (
            "return new Uncertain((float) "
            f"{var}[0], (float) {var}[1], 'This result has no slope-rule note.');"
        )
        return [text]
    flag = by["rule_switch"].var
    return [
        f"$flag = (int) {flag}[0];",
        "$note = $flag === 0",
        "    ? 'The slope rule does not switch.'",
        "    : 'The slope rule switches.';",
        f"return new Uncertain((float) {var}[0], (float) {var}[1], $note);",
    ]


def shape_series(
    stem: str, by: dict[str, Out], names: set[str]
) -> tuple[str, list[str]] | None:
    """Return the PHP shape of a series or an uncertain value."""
    if stem == "derivative_sampled_u":
        out = by["out"]
        other = by["out_u"]
        text = (
            "return new Series("
            f"$mem->read({out.var}, (int) {out.length}), "
            f"$mem->read({other.var}, (int) {other.length}));"
        )
        return "Series", [text]
    uncertain = stem.endswith(("_u", "_u_xq", "_u_cov")) or stem == "derivative_at_u"
    if uncertain:
        return "Uncertain", uncertain_lines(by, names)
    return None


def shape_spline(stem: str, by: dict[str, Out], names: set[str]) -> tuple[str, list[str]] | None:
    """Return the PHP shape of a B-spline or smoothing result."""
    if stem in {"bspline_basis", "bspline_basis_derivs"}:
        out = by["out"]
        span = by["span"].var
        text = (
            "return new Basis("
            f"$mem->read({out.var}, (int) {out.length}), "
            f"(int) {span}[0]);"
        )
        return "Basis", [text]
    if stem in ("bspline_insert_knot", "bspline_interpolate", "bspline_interpolate_end"):
        knot = "t_out" if "t_out" in names else "t"
        coef = "c_out" if "c_out" in names else "c"
        text = (
            "return new Knots("
            f"$mem->read({by[knot].var}, (int) {by[knot].length}), "
            f"$mem->read({by[coef].var}, (int) {by[coef].length}));"
        )
        return "Knots", [text]
    if stem.startswith("smoothing_spline_"):
        info = by["info"].var
        fit = by["fit"]
        slopes = by["slopes"]
        text = (
            "return new Smoothing("
            f"$mem->read({fit.var}, (int) {fit.length}), "
            f"$mem->read({slopes.var}, (int) {slopes.length}), "
            "$info[0], $info[1], $info[2]);"
        )
        return "Smoothing", [f"$info = $mem->read({info}, 3);", text]
    return None


def shape_fit(stem: str, by: dict[str, Out]) -> tuple[str, list[str]] | None:
    """Return the PHP shape of a fit, a gradient or a counted buffer."""
    if stem == "rbf_fit":
        coef = by["coef"]
        text = (
            "return new RbfModel("
            f"$mem->read({coef.var}, (int) {coef.length}), "
            f"(float) {by['cond'].var}[0]);"
        )
        return "RbfModel", [text]
    if stem == "linear_nd_grad":
        text = (
            "return new Gradient((float) "
            f"{by['out'].var}[0], $mem->read({by['grad'].var}, (int) {by['grad'].length}));"
        )
        return "Gradient", [text]
    if stem == "fd_stencil_uniform":
        return "array", [
            f"$count = (int) {by['count'].var}[0];",
            f"return $mem->read({by['out'].var}, $count);",
        ]
    if stem == "aaa_fit":
        return "array", [
            f"$got = (int) {by['m'].var}[0];",
            f"return $mem->read({by['out'].var}, 3 * $got);",
        ]
    return None


def shape_outs(outs: list[Out]) -> tuple[str, list[str]]:
    """Return the PHP shape of the remaining output buffers."""
    if not outs:
        return "void", []
    if len(outs) == 1 and outs[0].kind == "size":
        return "int", [f"return (int) {outs[0].var}[0];"]
    if len(outs) == 1 and outs[0].length in {"1", "(1)"}:
        return "float", [f"return (float) {outs[0].var}[0];"]
    if len(outs) == 1:
        out = outs[0]
        return "array", [f"return $mem->read({out.var}, (int) {out.length});"]
    parts = ", ".join(f"'{out.name}' => $mem->read({out.var}, (int) {out.length})" for out in outs)
    return "Parts", [f"return new Parts([{parts}]);"]


def return_shape(stem: str, outs: list[Out], fn: Fn) -> tuple[str, list[str]]:
    """Return the PHP type and the lines that build the result."""
    by = {out.name: out for out in outs}
    names = set(by)
    found = shape_fixed(fn, outs)
    if found is None:
        found = shape_surface(stem, by)
    if found is None:
        found = shape_series(stem, by, names)
    if found is None:
        found = shape_spline(stem, by, names)
    if found is None:
        found = shape_fit(stem, by)
    if found is None:
        return shape_outs(outs)
    return found


def emit_curve(fn: Fn, stem: str, method: str, *, wide: bool) -> str:
    """Build a PHP method for a curve call."""
    num = "float" if wide else "double"
    flag = "true" if wide else "false"
    params = ["array $x", "array $y"]
    prep = [
        "$mem = new Mem(Library::ffi());",
        f"$curve = $mem->curve({flag}, $x, $y, $d, $ext->value);",
        "$detail = $mem->detail();",
    ]
    if stem in ("cubic_eval", "cubic_integral", "cubic_values_sorted"):
        params.append("array $d")
        prep.insert(1, "$d = $d;")
    else:
        prep.insert(1, "$d = null;")
    params.append("Extrapolate $ext")
    if stem in ("linear_values_sorted", "cubic_values_sorted"):
        params.append("array $t")
        ret = "array"
        prep.extend(
            [
                f"$bT = $mem->numbers('{num}', $t);",
                "$m = count($t);",
                f"$bOut = $mem->buffer('{num}', $m);",
            ]
        )
        args = ["\\FFI::addr($curve)", "$bT", "$m", "$bOut", "\\FFI::addr($detail)"]
        outs = [Out("out", "$bOut", "$m", "array")]
    elif stem in ("linear_integral", "cubic_integral"):
        params.extend(["float $a", "float $b"])
        ret = "float"
        prep.append(f"$bOut = $mem->buffer('{num}', 1);")
        args = ["\\FFI::addr($curve)", "$a", "$b", "$bOut", "\\FFI::addr($detail)"]
        outs = [Out("out", "$bOut", "1", "array")]
    else:
        params.append("float $t")
        ret = "Eval2" if stem == "linear_eval" else "Eval3"
        nout = 2 if stem == "linear_eval" else 3
        prep.append(f"$bOut = $mem->buffer('{num}', {nout});")
        args = ["\\FFI::addr($curve)", "$t", "$bOut", "\\FFI::addr($detail)"]
        outs = [Out("out", "$bOut", str(nout), "array")]
    _ret, tail = return_shape(stem, outs, fn)
    lines = [doc_line(fn), *signature(method, params, ret), "    {"]
    lines.extend(f"        {line}" for line in prep)
    lines.extend(f"        {line}" for line in call_lines(fn, args, has_detail=True))
    lines.extend(f"        {line}" for line in tail)
    lines.append("    }")
    return "\n".join(lines)


def emit_grid(fn: Fn, stem: str, method: str, *, wide: bool) -> str:
    """Build a PHP method for a 2-D grid call."""
    num = "float" if wide else "double"
    flag = "true" if wide else "false"
    params = ["array $x", "array $y", "array $z"]
    prep = [
        "$mem = new Mem(Library::ffi());",
        "if (count($z) !== count($x) * count($y)) {",
        (
            "    throw InterpException::make(ErrorKind::LENGTH_MISMATCH, 'z', "
            "'the length does not match');"
        ),
        "}",
        f"$grid = $mem->grid({flag}, $x, $y, $z);",
        "$detail = $mem->detail();",
    ]
    if stem == "bicubic_slopes":
        ret = "array"
        prep.extend(
            [
                "$nx = count($x);",
                "$ny = count($y);",
                "$lenWork = 3 * max($nx, $ny);",
                "$lenSlopes = 3 * $nx * $ny;",
                f"$bWork = $mem->buffer('{num}', $lenWork);",
                f"$bSlopes = $mem->buffer('{num}', $lenSlopes);",
            ]
        )
        args = ["\\FFI::addr($grid)", "$bWork", "$bSlopes", "\\FFI::addr($detail)"]
        tail = ["return $mem->read($bSlopes, $lenSlopes);"]
    else:
        params.extend(["float $px", "float $py", "Extrapolate $ext"])
        ret = "Surface"
        if stem == "bicubic":
            params.insert(3, "array $slopes")
            prep.append(f"$bSlopes = $mem->numbers('{num}', $slopes);")
            args = [
                "\\FFI::addr($grid)",
                "$bSlopes",
                "$px",
                "$py",
                "$ext->value",
                "$bOut",
                "\\FFI::addr($detail)",
            ]
        else:
            args = [
                "\\FFI::addr($grid)",
                "$px",
                "$py",
                "$ext->value",
                "$bOut",
                "\\FFI::addr($detail)",
            ]
        prep.append(f"$bOut = $mem->buffer('{num}', 3);")
        tail = ["return new Surface((float) $bOut[0], (float) $bOut[1], (float) $bOut[2]);"]
    lines = [doc_line(fn), *signature(method, params, ret), "    {"]
    lines.extend(f"        {line}" for line in prep)
    lines.extend(f"        {line}" for line in call_lines(fn, args, has_detail=True))
    lines.extend(f"        {line}" for line in tail)
    lines.append("    }")
    return "\n".join(lines)


def emit_input_group(
    pending: list[Param],
    size: Param,
    sink: tuple[list[str], list[str], list[str]],
    comment: str,
) -> None:
    """Emit PHP for const arrays that share one size argument."""
    body, args, php_params = sink
    source = count_source(size.name, pending)
    source_var = "$" + php_var(source)
    size_var = lenvar(size.name)
    # Smoothing weights may be null. A grid axis named w is a real array.
    allow_null = "NULL" in comment or (size.name == "n")
    for param in pending:
        var = "$" + php_var(param.name)
        is_null = allow_null and param.name == "w"
        php_type = "?array" if is_null else "array"
        php_params.append(f"{php_type} {var}")
        buf = bvar(param.name)
        if is_null:
            body.append(f"{buf} = {var} === null ? null : $mem->numbers('{param.base}', {var});")
        else:
            body.append(f"{buf} = $mem->numbers('{param.base}', {var});")
        args.append(buf)
    body.append(f"{size_var} = count({source_var});")
    for param in pending:
        var = "$" + php_var(param.name)
        if param.name == source:
            continue
        if param.name == "pts":
            body.extend(mismatch("pts", f"count({var}) !== {size_var} * $dim"))
            continue
        if allow_null and param.name == "w":
            body.extend(mismatch("w", f"{var} !== null && count({var}) !== {size_var}"))
            continue
        body.extend(mismatch(param.name, f"count({var}) !== {size_var}"))
    args.append(size_var)


def const_number_ptr(param: Param) -> bool:
    """Say whether the parameter is a const array of numbers."""
    return param.const and param.ptr and param.base in NUMS


class GenericBuild:
    """The PHP pieces of one generic C function."""

    def __init__(self, fn: Fn) -> None:
        """Store the function and the empty PHP lists."""
        self.fn = fn
        self.stem, self.method, _wide = method_of(fn.name)
        self.lengths = comment_lengths(fn.comment)
        self.phrases = dict(self.lengths)
        self.php_params: list[str] = []
        self.body: list[str] = ["$mem = new Mem(Library::ffi());"]
        self.args: list[str] = []
        self.outs: list[Out] = []
        self.index = 0

    def current(self) -> Param:
        """Return the parameter at the cursor."""
        return self.fn.params[self.index]

    def skip_named(self, name: str) -> None:
        """Move past a parameter that the previous step already used."""
        if self.index < len(self.fn.params) and self.fn.params[self.index].name == name:
            self.index += 1

    def take_detail(self) -> bool:
        """Take an error-detail pointer."""
        if self.current().name != "detail":
            return False
        self.body.append("$detail = $mem->detail();")
        self.args.append("\\FFI::addr($detail)")
        self.index += 1
        return True

    def take_end(self) -> bool:
        """Take an end-condition struct."""
        param = self.current()
        if param.base not in ENDS or param.ptr:
            return False
        self.php_params.append("End $end")
        wide = "true" if "f32" in param.base else "false"
        self.body.append(f"$endC = $mem->end({wide}, $end);")
        self.args.append("$endC")
        self.index += 1
        return True

    def take_axes(self) -> bool:
        """Take the flattened axes of an n-dimensional grid."""
        param = self.current()
        if param.name != "axes" or not param.ptr:
            return False
        self.php_params.append("array $axes")
        ctype = param.base
        self.body.extend(
            [
                "$flat = [];",
                "$lens = [];",
                "foreach ($axes as $axis) {",
                "    foreach ($axis as $value) {",
                "        $flat[] = $value;",
                "    }",
                "    $lens[] = count($axis);",
                "}",
                f"$bAxes = $mem->numbers('{ctype}', $flat);",
                "$bAxisLen = $mem->numbers('size_t', $lens);",
                "$ndim = count($axes);",
            ]
        )
        self.args.extend(["$bAxes", "$bAxisLen", "$ndim"])
        self.index += 1
        self.skip_named("axis_len")
        self.skip_named("ndim")
        return True

    def take_mode(self, name: str, php_type: str) -> bool:
        """Take one integer mode argument."""
        param = self.current()
        if param.name != name or param.ptr:
            return False
        var = "$" + name
        self.php_params.append(f"{php_type} {var}")
        self.args.append(f"{var}->value")
        self.index += 1
        return True

    def const_group(self) -> tuple[list[Param], int]:
        """Collect consecutive const number arrays and the index after them."""
        params = self.fn.params
        group = [params[self.index]]
        nxt = self.index + 1
        while nxt < len(params) and const_number_ptr(params[nxt]):
            group.append(params[nxt])
            nxt += 1
        return group, nxt

    def take_const_arrays(self) -> bool:
        """Take const number arrays, with their shared size when it is present."""
        if not const_number_ptr(self.current()):
            return False
        group, nxt = self.const_group()
        params = self.fn.params
        sized = nxt < len(params) and not params[nxt].ptr and params[nxt].base == "size_t"
        if sized:
            sink = (self.body, self.args, self.php_params)
            emit_input_group(group, params[nxt], sink, self.fn.comment)
            self.index = nxt + 1
            return True
        param = self.current()
        var = "$" + php_var(param.name)
        self.php_params.append(f"array {var}")
        buf = bvar(param.name)
        self.body.append(f"{buf} = $mem->numbers('{param.base}', {var});")
        self.args.append(buf)
        self.index += 1
        return True

    def following_size(self) -> bool:
        """Say whether the next parameter is a size_t length."""
        nxt = self.index + 1
        if nxt >= len(self.fn.params):
            return False
        param = self.fn.params[nxt]
        return (not param.ptr) and param.base == "size_t"

    def take_scalar_out(self, param: Param) -> None:
        """Take a writable size or int32 that the library fills."""
        var = bvar(param.name)
        self.body.append(f"{var} = $mem->scalar('{param.base}');")
        self.args.append(var)
        kind = "size" if param.base == "size_t" else "i32"
        self.outs.append(Out(param.name, var, "", kind))
        self.index += 1

    def take_buffer(self, param: Param) -> None:
        """Take a writable number buffer and its length."""
        following = self.following_size()
        length = length_of(self.stem, param.name, self.lengths)
        if length == "MISSING":
            die(f"{self.fn.name}: no length for {param.name}")
        size_param = self.fn.params[self.index + 1] if following else param
        size_name = size_param.name if following else param.name
        size_var = lenvar(size_name)
        var = bvar(param.name)
        self.body.append(f"{size_var} = (int) ({length});")
        self.body.append(f"{var} = $mem->buffer('{param.base}', {size_var});")
        self.args.append(var)
        if following:
            self.args.append(size_var)
        phrase = self.phrases.get(param.name, "")
        if not is_work(param.name, phrase):
            self.outs.append(Out(param.name, var, size_var, "array"))
        self.index += 2 if following else 1

    def take_writable(self) -> bool:
        """Take a writable number pointer."""
        param = self.current()
        if not param.ptr or param.base not in NUMS:
            return False
        if param.base in {"size_t", "int32_t"}:
            self.take_scalar_out(param)
            return True
        self.take_buffer(param)
        return True

    def take_number(self) -> bool:
        """Take one number that is passed by value."""
        param = self.current()
        if param.ptr or param.base not in NUMS:
            return False
        var = "$" + php_var(param.name)
        php_type = "int" if param.base not in {"double", "float"} else "float"
        self.php_params.append(f"{php_type} {var}")
        self.args.append(var)
        self.index += 1
        return True

    def step(self) -> None:
        """Consume one parameter, or a group that shares a size."""
        handlers = (
            self.take_detail,
            self.take_end,
            self.take_axes,
            self.take_const_arrays,
            self.take_writable,
        )
        for handler in handlers:
            if handler():
                return
        if self.take_mode("extrapolate", "Extrapolate"):
            return
        if self.take_mode("outside", "Outside"):
            return
        if self.take_number():
            return
        die(f"{self.fn.name}: unsupported parameter {self.current().name}")

    def finish(self) -> str:
        """Join the PHP method."""
        has_detail = any(param.name == "detail" for param in self.fn.params)
        ret, tail = return_shape(self.stem, self.outs, self.fn)
        lines = [doc_line(self.fn), *signature(self.method, self.php_params, ret), "    {"]
        lines.extend(f"        {line}" for line in self.body)
        called = call_lines(self.fn, self.args, has_detail=has_detail)
        lines.extend(f"        {line}" for line in called)
        lines.extend(f"        {line}" for line in tail)
        lines.append("    }")
        text = "\n".join(lines)
        if "MISSING" in text:
            die(f"{self.fn.name}: generated text still has MISSING")
        return text


def emit_generic(fn: Fn) -> str:
    """Build a PHP method from the C parameter list."""
    build = GenericBuild(fn)
    while build.index < len(build.fn.params):
        build.step()
    return build.finish()


def emit_method(fn: Fn) -> str:
    """Build the PHP method of one C function."""
    stem, method, wide = method_of(fn.name)
    if stem in CURVE_STEMS:
        return emit_curve(fn, stem, method, wide=wide)
    if stem in GRID_STEMS:
        return emit_grid(fn, stem, method, wide=wide)
    return emit_generic(fn)


def interp_php(functions: list[Fn]) -> str:
    """Build the wrapper class."""
    methods = [emit_method(fn) for fn in functions]
    names = [fn.name for fn in functions]
    if len(names) != len(set(names)):
        die("a C function name is repeated")
    body = "\n\n".join(methods)
    text = (
        "<?php\n"
        "declare(strict_types=1);\n"
        "// DO NOT EDIT. tools/gen_php.py writes this file.\n"
        "namespace RiceMath\\Interp;\n"
        "\n"
        "require_once __DIR__ . '/Support.php';\n"
        "\n"
        "/** Static calls of the C library. */\n"
        "final class Interp\n"
        "{\n"
        "    private function __construct()\n"
        "    {\n"
        "    }\n"
        "\n"
        f"{body}\n"
        "}\n"
    )
    for name in names:
        if f"->{name}(" not in text:
            die(f"the wrapper does not call {name}")
    return text


def field_text(body: str, label: str) -> str:
    """Return the text of one labelled paragraph, with whitespace collapsed."""
    match = re.search(rf"\*\*{label}:\*\*[ \t]*(.*?)(?=\n\*\*|\n##|\Z)", body, re.DOTALL)
    if match is None:
        return ""
    return " ".join(match.group(1).split())


def page_docs(text: str) -> list[dict[str, str]]:
    """Read the function sections of functions.md."""
    parts = re.split(r"^(#{3,4}) +(.+?) *$", text, flags=re.MULTILINE)
    docs: list[dict[str, str]] = []
    index = 1
    while index + 2 < len(parts):
        level, title, body = parts[index], parts[index + 1], parts[index + 2]
        plain = re.search(r"\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", body)
        docs.append(
            {
                "level": level,
                "title": title,
                "key": norm(title),
                "plain": plain.group(0) if plain else "",
                "inputs": field_text(body, "Inputs") or field_text(body, "You give it"),
                "result": field_text(body, "Result"),
            }
        )
        index += 3
    return docs


def family_key(c_name: str) -> str:
    """Group a float form and an uncertain form with the base name."""
    stem = c_name.removeprefix("rm_interp_")
    stem = stem.removesuffix("_f32")
    for suffix in ("_u_xq", "_u_cov", "_u"):
        if stem.endswith(suffix):
            return stem[: -len(suffix)]
    return stem


def cell(text: str) -> str:
    """Make one markdown table cell."""
    return text.replace("|", "/").replace("\n", " ").strip() or "none"


def plain_block(docs: list[dict[str, str]]) -> str:
    """Build the ### sections that keep the In plain words text."""
    lines: list[str] = []
    for doc in docs:
        if doc["level"] != "###" or not doc["plain"]:
            continue
        lines.extend([f"### {doc['title']}", "", doc["plain"], ""])
    return "\n".join(lines).rstrip() + "\n"


def lookup_doc(names: list[str], by_key: dict[str, dict[str, str]]) -> dict[str, str] | None:
    """Find the functions.md section for one table row."""
    for name in names:
        stem = name.removeprefix("rm_interp_")
        stem = stem.removesuffix("_f32")
        found = by_key.get(norm(stem))
        if found:
            return found
    return by_key.get(norm(family_key(names[0])))


def table_block(functions: list[Fn], docs: list[dict[str, str]]) -> str:
    """Build one row for each function. Float and uncertain forms share the row."""
    by_key = {doc["key"]: doc for doc in docs}
    groups: dict[str, list[str]] = {}
    order: list[str] = []
    for fn in functions:
        key = family_key(fn.name)
        if key not in groups:
            order.append(key)
            groups[key] = []
        groups[key].append(fn.name)
    lines = [
        "| Function | Inputs | Result |",
        "| --- | --- | --- |",
    ]
    for key in order:
        names = groups[key]
        doc = lookup_doc(names, by_key)
        if doc is None:
            inputs = "the arguments of the C call"
            result = "the value that the C library returns"
        else:
            inputs = doc["inputs"] or "the arguments of the C call"
            result = doc["result"] or "the value that the C library returns"
        if any("bulk" in name or "batch" in name for name in names):
            inputs = "batch call. " + inputs
        shown = ", ".join(f"`{name}`" for name in names)
        lines.append(f"| {cell(shown)} | {cell(inputs)} | {cell(result)} |")
    return "\n".join(lines) + "\n"


def splice(text: str, tag: str, body: str) -> str:
    """Replace the body between a pair of gen markers."""
    start = f"<!-- gen:{tag} -->"
    end = f"<!-- /gen:{tag} -->"
    begin = text.find(start)
    finish = text.find(end)
    if begin < 0 or finish < 0 or finish < begin:
        die(f"page marker {tag} is missing")
    # A blank line keeps the end marker out of the last plain-words paragraph.
    return text[: begin + len(start)] + "\n" + body.rstrip() + "\n\n" + text[finish:]


def updated_page(functions: list[Fn]) -> str:
    """Fill the generated regions of the PHP page."""
    docs = page_docs((ROOT / "docs/pages/functions.md").read_text())
    text = PAGE.read_text()
    text = splice(text, "plain", plain_block(docs))
    return splice(text, "table", table_block(functions, docs))


def plan(functions: list[Fn]) -> None:
    """Print each function so a missing length is visible."""
    for fn in functions:
        stem, method, wide = method_of(fn.name)
        kind = "curve" if stem in CURVE_STEMS else "grid" if stem in GRID_STEMS else "generic"
        print(f"{fn.name} {method} {kind} wide={wide}")
    print(f"count {len(functions)}")


def write_or_check(files: dict[Path, str], *, check: bool) -> None:
    """Write the generated files, or fail when they differ."""
    if check:
        bad = [
            str(path.relative_to(ROOT))
            for path, text in files.items()
            if path.read_text() != text
        ]
        if bad:
            die("generated files differ: " + ", ".join(bad))
        print(f"php generator check ok ({len(files)} files)")
        return
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    print(f"wrote {len(files)} php files")


def parse_args(argv: list[str]) -> argparse.Namespace:
    """Read the command line."""
    parser = argparse.ArgumentParser(description="Generate the PHP package sources.")
    parser.add_argument("--check", action="store_true", help="Fail when a generated file differs.")
    parser.add_argument(
        "--plan",
        action="store_true",
        help="Print the function list and do not write.",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> None:
    """Generate or check the PHP sources."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    structs, functions = parse_header(HEADER.read_text())
    # The number forms of this language come with their own task.
    plain_names = {f.name for f in functions}
    wrapped = [f for f in functions if not any(
        f.name.endswith(suffix) and f.name.removesuffix(suffix) in plain_names
        for suffix in ("_ratio", "_i64")
    )]
    if args.plan:
        plan(functions)
        return
    files = {
        DECL: declarations(structs, functions),
        INTERP: interp_php(wrapped),
        PAGE: updated_page(wrapped),
    }
    write_or_check(files, check=args.check)


if __name__ == "__main__":
    main()
