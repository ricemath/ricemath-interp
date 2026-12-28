"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

Standard library only. The wrappers come from the public static methods of
java/src/main/java/com/ricemath/interp/Interp.java. `--check` writes nothing and exits 1 when
a file differs from the generated text.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/interp"
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/interp/kotlin"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- kotlin-functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- kotlin-functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
JAVA_PKG = "com.ricemath.interp"
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "out"}
DEFAULTS = {
    "Extrapolate": "Extrapolate.ERROR",
    "Outside": "Outside.ERROR",
    "End": "End.notAKnot()",
    "BsplineEnd": "BsplineEnd.NOT_A_KNOT",
}
TYPES = {
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
    "float[][]": "Array<FloatArray>",
    "int": "Int",
    "long": "Long",
    "double": "Double",
    "float": "Float",
    "boolean": "Boolean",
    "String": "String",
    "void": "Unit",
}
UNITS = {
    "x": "knots, unit of x",
    "y": "values, unit of y",
    "t": "point, unit of x",
    "xq": "point, unit of x",
    "uY": "standard uncertainties, unit of y",
    "uXq": "standard uncertainty of the point, unit of x",
    "cov": "covariance matrix, unit of y squared",
    "d": "slopes, unit of y per unit of x",
    "slopes": "slopes, unit of y per unit of x",
    "ext": "Extrapolate rule",
    "end": "End rule",
    "outside": "Outside rule",
    "a": "start, unit of x",
    "b": "end, unit of x",
    "z": "values, unit of z",
    "w": "weights, no unit",
    "p": "point, unit of the axes",
    "axes": "knots of each axis, unit of the axis",
    "pts": "points, unit of the axes",
    "c": "coefficients, unit of y",
    "coef": "coefficients, unit of y",
    "k": "degree, whole number",
    "dim": "dimensions, whole number",
    "px": "x of the point, unit of x",
    "py": "y of the point, unit of y",
    "order": "order, whole number",
    "derivativeOrder": "order, whole number",
    "points": "stencil points, whole number",
    "nodes": "nodes, unit of x",
}
RESULTS = {
    "DoubleArray": "array of numbers",
    "FloatArray": "array of numbers",
    "Double": "number",
    "Float": "number",
}


@dataclass
class Param:
    """One parameter of a method."""

    name: str
    jtype: str

    @property
    def ktype(self) -> str:
        """Return the Kotlin type."""
        return TYPES.get(self.jtype, self.jtype)

    @property
    def kname(self) -> str:
        """Return the Kotlin name, in back quotes when it is a keyword."""
        return f"`{self.name}`" if self.name in KEYWORDS else self.name


@dataclass
class Method:
    """One public static method of the Java class Interp."""

    name: str
    ret: str
    params: list[Param]
    doc: str

    @property
    def kret(self) -> str:
        """Return the Kotlin result type."""
        return TYPES.get(self.ret, self.ret)


def fail(text: str) -> None:
    """Print the text and stop with exit code 1."""
    print(f"gen_kotlin: {text}", file=sys.stderr)
    sys.exit(1)


def split_params(text: str) -> list[Param]:
    """Split the parameter text of a Java method."""
    text = " ".join(text.split())
    if not text:
        return []
    out = []
    for part in text.split(","):
        jtype, name = part.strip().rsplit(" ", 1)
        out.append(Param(name, jtype.strip()))
    return out


def parse_methods(source: str) -> list[Method]:
    """Read the documented public static methods of Interp.java."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*?)\*/\s*public static (\S+) (\w+)\(([^)]*)\)\s*\{",
        re.DOTALL,
    )
    return [
        Method(m.group(3), m.group(2), split_params(m.group(4)), m.group(1))
        for m in pattern.finditer(source)
    ]


def kdoc_text(text: str) -> str:
    """Change Javadoc markup into KDoc markup."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link ([^}]*)\}", lambda m: "[" + m.group(1).replace("#", ".") + "]", text)
    return text.replace("*/", "* /")


def kdoc(doc: str) -> str:
    """Make the KDoc block of a Javadoc text."""
    lines = [ln.strip().lstrip("*").strip() for ln in doc.strip().splitlines()]
    lines = [kdoc_text(ln) for ln in lines]
    while lines and not lines[-1]:
        lines.pop()
    body = ["/**"] + [f" * {ln}".rstrip() for ln in lines] + [" */"]
    return "\n".join(body)


def signature_key(method: Method) -> tuple[str, str]:
    """Return the name and the type of the first parameter, to find the overload groups."""
    first = method.params[0].jtype if method.params else ""
    return method.name, first.replace("float", "double")


def drop_shorter(methods: list[Method]) -> list[Method]:
    """Drop an overload that is the start of a longer one with default values."""
    keep = []
    for m in methods:
        shorter = False
        for o in methods:
            if o is m or o.name != m.name or len(o.params) <= len(m.params):
                continue
            same = [p.jtype for p in o.params[: len(m.params)]] == [p.jtype for p in m.params]
            extra = o.params[len(m.params) :]
            if same and all(p.jtype in DEFAULTS for p in extra):
                shorter = True
        if not shorter:
            keep.append(m)
    return keep


def wrapper(method: Method) -> str:
    """Write the Kotlin function of one method."""
    args = []
    for p in method.params:
        default = f" = {DEFAULTS[p.jtype]}" if p.jtype in DEFAULTS else ""
        args.append(f"{p.kname}: {p.ktype}{default}")
    call = ", ".join(p.kname for p in method.params)
    head = f"fun {method.name}({', '.join(args)}): {method.kret}"
    if len(head) > 96:
        joined = ",\n    ".join(args)
        head = f"fun {method.name}(\n    {joined},\n): {method.kret}"
    return f"{kdoc(method.doc)}\n{head} =\n    JavaInterp.{method.name}({call})\n"


def interp_file(methods: list[Method]) -> str:
    """Write Interp.kt."""
    parts = [
        HEADER,
        '@file:JvmName("InterpKt")\n',
        "package com.ricemath.interp.kotlin\n",
        f"import {JAVA_PKG}.Interp as JavaInterp\n",
    ]
    parts += [wrapper(m) for m in methods]
    return "\n".join(parts)


def types_file(names: list[str]) -> str:
    """Write Types.kt: one type alias for each public Java type of the package."""
    lines = [HEADER, "package com.ricemath.interp.kotlin\n"]
    for n in names:
        lines.append(f"/** The type `{n}` of the Java package. */")
        lines.append(f"typealias {n} = {JAVA_PKG}.{n}\n")
    return "\n".join(lines)


def public_types() -> list[str]:
    """Return the public classes, records and enums of the Java package, but not Interp."""
    names = []
    for path in sorted(JAVA_DIR.glob("*.java")):
        text = path.read_text()
        m = re.search(r"^public (?:final )?(?:class|record|enum) (\w+)", text, re.MULTILINE)
        if m and m.group(1) != "Interp":
            names.append(m.group(1))
    return names


def camel(snake: str) -> str:
    """Change snake_case into camelCase."""
    first, *rest = snake.split("_")
    return first + "".join(w.capitalize() for w in rest)


def plain_words(functions_text: str) -> dict[str, str]:
    """Map each snake_case ### header of functions.md to its In plain words text."""
    out = {}
    parts = re.split(r"^### +(.+?) *$", functions_text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        m = re.search(r"\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", parts[i + 1])
        if m and re.fullmatch(r"[a-z_0-9]+", parts[i]):
            out[parts[i]] = m.group(0)
        elif m:
            out[parts[i]] = ""
    return out


def doc_param(method: Method, name: str) -> str:
    """Return the Javadoc text of one parameter."""
    m = re.search(rf"@param {name} (.*?)(?=\n\s*\*\s*@|\Z)", method.doc, re.DOTALL)
    return " ".join(re.sub(r"\n\s*\*", " ", m.group(1)).split()) if m else ""


def unit_of(method: Method, name: str) -> str:
    """Return the words and unit of one input."""
    names = {p.name for p in method.params}
    if method.name.startswith("bspline") and "t" in names:
        special = {"t": "knots of the B-spline, unit of x", "c": "coefficients, unit of y"}
        if "y" not in names:
            special["x"] = "point, unit of x"
        if name in special:
            return special[name]
    return UNITS.get(name) or doc_param(method, name).rstrip(".") + ", no unit given"


def result_unit(method: Method) -> str:
    """Return the unit of the result."""
    rules = [
        ("Slopes", "unit of y per unit of x"),
        ("Integral", "unit of y times unit of x"),
        ("Derivative", "unit of y per unit of x"),
    ]
    for key, unit in rules:
        if key in method.name:
            return unit
    if method.kret in RESULTS:
        return "unit of y"
    if method.kret in TYPES.values():
        return "no unit"
    return "units: see the fields of the type"


def table_row(method: Method, forms: str) -> str:
    """Write one line of the function table."""
    inputs = "; ".join(f"`{p.name}` ({unit_of(method, p.name)})" for p in method.params)
    ret = re.search(r"@return (.*?)(?=\n\s*\*\s*@|\Z)", method.doc, re.DOTALL)
    words = " ".join(re.sub(r"\n\s*\*", " ", ret.group(1)).split()) if ret else ""
    result = f"`{method.kret}`: {words}" if words else f"`{method.kret}`"
    return f"| `{method.name}` | {forms} | {inputs or 'none'} | {result} ({result_unit(method)}) |"


def page_block(methods: list[Method], functions_text: str) -> str:
    """Write the generated part of the page."""
    names = {m.name for m in methods}
    lines = [BEGIN, "", "| Function | Forms | Inputs, with units | Result, with unit |"]
    lines.append("| --- | --- | --- | --- |")
    seen: set[str] = set()
    for m in methods:
        if m.name in seen:
            continue
        seen.add(m.name)
        kinds = [o for o in methods if o.name == m.name]
        forms = "`Double` and `Float`" if len(kinds) > 1 else "`Double`"
        if m.name.endswith(("U", "UCov", "UXq")) or m.ret == "UncertainValue":
            forms += ", with uncertainty"
        if "Sorted" in m.name:
            forms += ", bulk"
        lines.append(table_row(m, forms))
    lines.append("")
    left = []
    for snake, plain in plain_words(functions_text).items():
        name = camel(snake)
        if name in names and plain:
            lines += [f"### {name}", "", plain, ""]
        else:
            left.append(snake)
    lines += [f"Not in this language: {', '.join(left)}", "", END]
    return "\n".join(lines)


def replace_block(page: str, block: str) -> str:
    """Put the block between the two marker comments of the page."""
    if BEGIN not in page or END not in page:
        fail("the page has no marker comments")
    head = page.split(BEGIN, maxsplit=1)[0]
    tail = page.split(END, 1)[1]
    return head + block + tail


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    methods = drop_shorter(parse_methods((JAVA_DIR / "Interp.java").read_text()))
    if not methods:
        fail("no method found in Interp.java")
    files = {
        OUT_DIR / "Interp.kt": interp_file(methods),
        OUT_DIR / "Types.kt": types_file(public_types()),
    }
    if PAGE.read_text().count(BEGIN):
        block = page_block(methods, FUNCTIONS_PAGE.read_text())
        files[PAGE] = replace_block(PAGE.read_text(), block)
    return files


def main(argv: list[str]) -> None:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    bad = []
    for path, text in outputs().items():
        old = path.read_text() if path.exists() else None
        if old == text:
            continue
        bad.append(str(path.relative_to(ROOT)))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if check and bad:
        fail("generated file differs: " + ", ".join(bad))


if __name__ == "__main__":
    main(sys.argv[1:])
