"""Write the Swift wrapper files and the function table of swift/README.md.

Standard library only. The wrappers come from the prototypes in
capi/include/ricemath_interp.h. `--check` writes nothing and exits 1 when a file differs.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import gen_swift_tables as tb
from gen_swift_text import TYPES_SWIFT

ROOT = Path(__file__).resolve().parent.parent
HEADER_FILE = ROOT / "capi/include/ricemath_interp.h"
OUT_DIR = ROOT / "swift/Sources/RiceMathInterp"
PAGE = ROOT / "swift/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- swift-functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- swift-functions:end -->"
DONT = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_interp.h.\n"
LENGTH_NAME = re.compile(
    r"^(n|nx|ny|nw|nz|nt|np|nc|m|ndim|nend|nfit|nslopes|ncoef|ngrad|nwork|nout|nt_out|nc_out|n_\w+)$"
)
PROTO = re.compile(r"^(?P<ret>[\w ]+?\*?) ?rm_interp_(?P<name>\w+)\((?P<args>[^)]*)\);$")
PARAM = re.compile(r"^(?P<const>const )?(?P<type>\w+)(?P<ptr> \*)?\s*(?P<name>\w+)$")
SCALARS = {"double": "Double", "float": "Float"}


def fail(text: str) -> None:
    """Print the text and stop with exit code 1."""
    print(f"gen_swift: {text}", file=sys.stderr)
    sys.exit(1)


def camel(snake: str) -> str:
    """Change snake_case into camelCase."""
    first, *rest = snake.split("_")
    return first + "".join(w[:1].upper() + w[1:] for w in rest)


def upper_camel(snake: str) -> str:
    """Change snake_case into UpperCamelCase."""
    text = camel(snake)
    return text[:1].upper() + text[1:]


@dataclass
class CParam:
    """One parameter of a C prototype."""

    ctype: str
    name: str
    const: bool
    ptr: bool


@dataclass
class Proto:
    """One C prototype and the comment before it."""

    name: str
    ret: str
    params: list[CParam]
    doc: str

    @property
    def f32(self) -> bool:
        """Return true for a float form."""
        return self.name.endswith("_f32")

    @property
    def base(self) -> str:
        """Return the name without the float suffix."""
        return self.name[:-4] if self.f32 else self.name


def parse_param(text: str) -> CParam:
    """Read one C parameter."""
    m = PARAM.match(text.strip())
    if not m:
        fail(f"cannot read the parameter: {text}")
    return CParam(m["type"], m["name"], bool(m["const"]), bool(m["ptr"]))


def parse_header(text: str) -> list[Proto]:
    """Read every function prototype of the header, with the comment before it."""
    protos = []
    comment: list[str] = []
    in_comment = False
    for raw in text.splitlines():
        line = raw.strip()
        if in_comment or line.startswith("/*"):
            in_comment = "*/" not in line
            comment.append(line.removeprefix("/*").removesuffix("*/").strip(" *"))
            continue
        m = PROTO.match(line)
        if not m:
            continue
        args = m["args"].strip()
        params = [] if args == "void" else [parse_param(a) for a in args.split(",")]
        doc = " ".join(c for c in comment if c)
        protos.append(Proto(m["name"], m["ret"].strip(), params, doc))
        comment = []
    return protos


@dataclass
class Built:
    """The Swift text of one wrapper and the facts that the page and the result types need."""

    name: str
    text: str
    rets: list[tuple[str, str]] = field(default_factory=list)
    inputs: list[tuple[str, str]] = field(default_factory=list)
    structs: dict[str, list[tuple[str, str]]] = field(default_factory=dict)


class Builder:
    """Make the Swift wrapper of one C prototype."""

    def __init__(self, proto: Proto) -> None:
        """Start with an empty wrapper."""
        self.p = proto
        self.t = "Float" if proto.f32 else "Double"
        self.sw: list[str] = []
        self.inputs: list[tuple[str, str]] = []
        self.locals: list[str] = []
        self.checks: list[str] = []
        self.ptrs: list[str] = []
        self.cargs: list[str] = []
        self.post: list[str] = []
        self.rets: list[tuple[str, str, str]] = []
        self.structs: dict[str, list[tuple[str, str]]] = {}
        self.pending: list[tuple[str, bool]] = []
        self.skip = -1

    # Small helpers -------------------------------------------------------------------------

    def ty(self, text: str) -> str:
        """Put the element type in a type text."""
        return text.replace("@T@", self.t)

    def add_param(self, cname: str, swift_type: str, default: str = "") -> None:
        """Add a Swift parameter."""
        name = camel(cname)
        tail = f" = {default}" if default else ""
        self.sw.append(f"{name}: {swift_type}{tail}")
        self.inputs.append((cname, swift_type))

    def optional(self, cname: str) -> bool:
        """Return true when an empty array means a null pointer."""
        return cname in {"left", "right"} or (cname == "w" and self.p.base.startswith("smoothing"))

    def flush(self) -> None:
        """Check the arrays that no length follows."""
        for name, opt in self.pending:
            expect = tb.EXPECT.get((self.p.base, self.cname_of(name)))
            if expect is None:
                fail(f"{self.p.name}: no expected length for {name}")
            self.checks.append(self.guard(name, expect, opt=opt))
        self.pending = []

    def cname_of(self, swift_name: str) -> str:
        """Return the C name of a Swift name."""
        for prm in self.p.params:
            if camel(prm.name) == swift_name:
                return prm.name
        return swift_name

    def guard(self, name: str, expect: str, *, opt: bool) -> str:
        """Write the length check of one array."""
        cond = f"{name}.count == {expect}"
        if opt:
            cond = f"{name}.isEmpty || {cond}"
        return f'guard {cond} else {{ throw InterpError(kind: .lengthMismatch, field: "{name}") }}'

    # Parameters ----------------------------------------------------------------------------

    def curve(self, prm: CParam) -> None:
        """Expand a curve struct."""
        linear = self.p.base.startswith("linear")
        names = ["x", "y"] + ([] if linear else ["d"])
        for n in names:
            self.add_param(n, f"[{self.t}]")
        self.add_param("extrapolate", "Extrapolate", ".error")
        self.locals.append("let n = x.count")
        for n in names[1:]:
            self.checks.append(self.guard(n, "n", opt=False))
        for n in names:
            self.ptrs.append(f"let ptr_{n} = try arena.input({n})")
        dptr = "nil" if linear else "ptr_d"
        self.ptrs.append(
            f"var curve = {prm.ctype}(x: ptr_x, y: ptr_y, d: {dptr}, n: n, "
            "extrapolate: extrapolate.rawValue)"
        )
        self.cargs.append("&curve")

    def grid(self, prm: CParam) -> None:
        """Expand a grid struct."""
        for n in ("x", "y", "z"):
            self.add_param(n, f"[{self.t}]")
        self.locals += ["let nx = x.count", "let ny = y.count"]
        self.checks.append(self.guard("z", "nx &* ny", opt=False))
        self.ptrs += [f"let ptr_{n} = try arena.input({n})" for n in ("x", "y", "z")]
        self.ptrs.append(f"var grid = {prm.ctype}(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)")
        self.cargs.append("&grid")

    def end_struct(self, prm: CParam) -> None:
        """Pass an End value."""
        self.add_param(prm.name, "End", ".notAKnot")
        conv = "Float" if self.p.f32 else ""
        self.cargs.append(
            f"{prm.ctype}(kind: end.kind.rawValue, left: {conv}(end.left), "
            f"right: {conv}(end.right))"
        )

    def input_array(self, prm: CParam) -> None:
        """Pass a const array."""
        name = camel(prm.name)
        opt = self.optional(prm.name)
        elem = "Int" if prm.ctype == "size_t" else self.t
        self.add_param(prm.name, f"[{elem}]", "[]" if opt else "")
        call = "optionalInput" if opt else "try arena.input"
        self.ptrs.append(
            f"let ptr_{name} = arena.optionalInput({name})"
            if call == "optionalInput"
            else f"let ptr_{name} = try arena.input({name})"
        )
        self.cargs.append(f"ptr_{name}")
        self.pending.append((name, opt))

    def length(self, prm: CParam) -> None:
        """Make a length from the arrays before it."""
        name = camel(prm.name)
        key = (self.p.base, prm.name)
        solid = [a for a in self.pending if not a[1]] or self.pending
        source = tb.SIZE_EXPR.get(key, f"{solid[0][0]}.count")
        self.locals.append(f"let {name} = {source}")
        for arr, opt in self.pending:
            expect = tb.EXPECT.get((self.p.base, self.cname_of(arr)), name)
            self.checks.append(self.guard(arr, expect, opt=opt))
        self.pending = []
        self.cargs.append(name)

    def scalar(self, prm: CParam) -> None:
        """Pass a number or a choice."""
        name = camel(prm.name)
        if prm.ctype in SCALARS:
            self.add_param(prm.name, self.t)
            self.cargs.append(name)
        elif prm.ctype == "size_t":
            self.add_param(prm.name, "Int")
            self.cargs.append(name)
        elif prm.ctype == "uint32_t":
            self.add_param(prm.name, "UInt32")
            self.cargs.append(name)
        elif prm.ctype == "int32_t" and prm.name == "end":
            self.add_param(prm.name, "BsplineEnd", ".notAKnot")
            self.cargs.append("end.rawValue")
        elif prm.ctype == "int32_t" and prm.name in tb.ENUMS:
            self.add_param(prm.name, tb.ENUMS[prm.name], tb.ENUM_DEFAULT.get(prm.name, ""))
            self.cargs.append(f"{name}.rawValue")
        elif prm.ctype == "int32_t":
            self.add_param(prm.name, "Int32")
            self.cargs.append(name)
        else:
            fail(f"{self.p.name}: no Swift type for {prm.ctype} {prm.name}")

    def output(self, index: int) -> None:
        """Make an output array or number."""
        prm = self.p.params[index]
        name = camel(prm.name)
        nxt = self.p.params[index + 1] if index + 1 < len(self.p.params) else None
        sized = nxt is not None and nxt.ctype == "size_t" and not nxt.ptr
        sized = sized and bool(LENGTH_NAME.match(nxt.name))
        key = (self.p.base, prm.name)
        expr = tb.OUT.get(key)
        elem = {"size_t": "Int", "int32_t": "Int32"}.get(prm.ctype, self.t)
        if sized and expr is None:
            fail(f"{self.p.name}: no length for {prm.name}")
        count = expr
        if sized:
            count = camel(nxt.name)
            self.locals.append(f"let {count} = {expr}")
            self.skip = index + 1
        self.ptrs.append(
            f"let ptr_{name}: UnsafeMutablePointer<{elem}> = try arena.output({count or 1})"
        )
        self.cargs.append(f"ptr_{name}")
        if sized:
            self.cargs.append(count)
        if prm.name == "work" or key in tb.HIDDEN:
            return
        self.result(prm, name, elem, count)

    def result(self, prm: CParam, name: str, elem: str, count: str | None) -> None:
        """Add the value of an output to the result."""
        key = (self.p.base, prm.name)
        if count is None:
            if elem == "Int32":
                field_name = tb.RENAME.get(prm.name, name)
                self.rets.append((field_name, "Bool", f"ptr_{name}.pointee != 0"))
                return
            kind = "Int" if elem == "Int" else "@T@"
            field_name = tb.RENAME.get(prm.name, name) if elem != "Int" else name
            self.rets.append((field_name, kind, f"ptr_{name}.pointee"))
            return
        read = f"readArray(ptr_{name}, {count})"
        if key in tb.FIELDS:
            tname, names = tb.FIELDS[key]
            args = ", ".join(f"{n}: v_{name}[{i}]" for i, n in enumerate(names))
            self.post.append(f"let v_{name} = {read}")
            label = "info" if prm.name == "info" else "result"
            self.rets.append((label, f"{tname}<@T@>", f"{tname}({args})"))
            self.structs[tname] = [(n, "@T@") for n in names]
            return
        label = tb.RENAME_ARRAY.get(prm.name, tb.RENAME.get(prm.name, name))
        self.rets.append((label, "[@T@]", read))

    # The wrapper ---------------------------------------------------------------------------

    def walk(self) -> bool:
        """Visit each parameter. Return true when the call has a detail argument."""
        detail = False
        params = self.p.params
        for i, prm in enumerate(params):
            if i == self.skip:
                continue
            is_array = prm.ptr and prm.const
            prev = params[i - 1] if i else None
            after_array = bool(self.pending) or (prev is not None and prev.ptr and not prev.const)
            is_len = (
                prm.ctype == "size_t"
                and not prm.ptr
                and LENGTH_NAME.match(prm.name)
                and after_array
            )
            if not is_array and not (is_len and self.pending):
                self.flush()
            if prm.ctype == "rm_interp_error_detail":
                self.cargs.append("&detail")
                detail = True
            elif self.struct_param(prm):
                continue
            elif is_array:
                self.input_array(prm)
            elif prm.ptr:
                self.output(i)
            elif is_len and self.pending:
                self.length(prm)
            else:
                self.scalar(prm)
        self.flush()
        return detail

    def struct_param(self, prm: CParam) -> bool:
        """Handle a struct argument. Return true when it was one."""
        kinds = {
            "rm_interp_curve": self.curve,
            "rm_interp_grid2": self.grid,
            "rm_interp_end": self.end_struct,
        }
        handler = kinds.get(prm.ctype.removesuffix("_f32"))
        if handler:
            handler(prm)
        return handler is not None

    def return_type(self) -> tuple[str, str]:
        """Return the Swift result type and the return statement."""
        if not self.rets:
            return "", ""
        if len(self.rets) == 1:
            return self.ty(self.rets[0][1]), f"return {self.rets[0][2]}"
        sname = upper_camel(self.p.base) + "Result"
        self.structs[sname] = [(n, t) for n, t, _ in self.rets]
        args = ", ".join(f"{n}: {e}" for n, _, e in self.rets)
        return f"{sname}<{self.t}>", f"return {sname}({args})"

    def build(self) -> Built:
        """Make the whole wrapper."""
        detail = self.walk()
        rtype, ret = self.return_type()
        fname = camel(self.p.base)
        head = f"public func {fname}({', '.join(self.sw)}) throws"
        if rtype:
            head += f" -> {rtype}"
        body = ["let arena = Arena()", "defer { arena.release() }", *self.locals, *self.checks]
        body += self.ptrs
        if detail:
            body.append("var detail = rm_interp_error_detail()")
        body.append(f"let code = rm_interp_{self.p.name}({', '.join(self.cargs)})")
        body.append("guard code == 0 else { throw InterpError(code: code, detail: detail) }")
        body += self.post
        if ret:
            body.append(ret)
        lines = [f"/// {self.p.doc}" if self.p.doc else "///", head + " {"]
        lines += [f"    {ln}" for ln in body] + ["}", ""]
        rets = [(n, self.ty(t)) for n, t, _ in self.rets]
        return Built(self.p.name, "\n".join(lines), rets, self.inputs, self.structs)


def plain_function(proto: Proto) -> Built:
    """Make the wrapper of a function that has no detail argument."""
    t = "Float" if proto.f32 else "Double"
    sw, cargs, inputs = [], [], []
    for prm in proto.params:
        name = camel(prm.name)
        swift_type = {"size_t": "Int", "int32_t": "Int32", "double": t, "float": t}[prm.ctype]
        if prm.name == "kernel":
            swift_type, name_use = "RbfKernel", f"{name}.rawValue"
        else:
            name_use = name
        sw.append(f"{name}: {swift_type}")
        inputs.append((prm.name, swift_type))
        cargs.append(name_use)
    call = f"rm_interp_{proto.name}({', '.join(cargs)})"
    kinds = {
        "const char *": ("String", f"String(cString: {call})"),
        "size_t": ("Int?", f"let v = {call}\n    return v < 0 ? nil : v"),
        "int32_t": ("Int32", call),
    }
    rtype, body = kinds[proto.ret]
    text = f"/// {proto.doc}\npublic func {camel(proto.name)}({', '.join(sw)}) -> {rtype} {{\n"
    text += f"    {body}\n}}\n"
    return Built(proto.name, text, [("value", rtype)], inputs, {})


def build_all(protos: list[Proto]) -> list[Built]:
    """Make the wrappers of every prototype."""
    out = []
    for proto in protos:
        if any(p.ctype == "rm_interp_error_detail" for p in proto.params):
            out.append(Builder(proto).build())
        else:
            out.append(plain_function(proto))
    return out


def structs_file(built: list[Built]) -> str:
    """Write Results.swift: one generic struct for each result shape."""
    shapes: dict[str, list[tuple[str, str]]] = {}
    for b in built:
        for name, fields in b.structs.items():
            old = shapes.setdefault(name, fields)
            if old != fields:
                fail(f"two shapes for {name}")
    parts = [DONT, "import CRiceMathInterp\n"]
    for name in sorted(shapes):
        lines = [f"/// The result `{name}`.", f"public struct {name}<Value: Sendable>: Sendable {{"]
        for fname, ftype in shapes[name]:
            lines.append(f"    public let {fname}: {ftype.replace('@T@', 'Value')}")
        parts.append("\n".join(lines) + "\n}\n")
    return "\n".join(parts)


def interp_file(built: list[Built]) -> str:
    """Write Interp.swift."""
    return "\n".join([DONT, "import CRiceMathInterp\n", *[b.text for b in built]])


def swift_type(text: str) -> str:
    """Return a type text for the page."""
    return f"`{text}`"


def unit_of(cname: str, stype: str) -> str:
    """Return the words and unit of one input."""
    if cname in tb.UNITS:
        return tb.UNITS[cname]
    if stype in {"Int", "UInt32", "Int32"}:
        return "whole number"
    if stype.startswith("[") or stype in {"Double", "Float"}:
        return "numbers, no unit given"
    return "choice, see the type"


def result_unit(base: str, rets: list[tuple[str, str]]) -> str:
    """Return the unit of the result."""
    rules = [
        ("slopes", "unit of y per unit of x"),
        ("integral", "unit of y times unit of x"),
        ("derivative", "unit of y per unit of x"),
        ("weights", "no unit"),
        ("work_len", "whole number"),
        ("_len", "whole number"),
    ]
    for key, unit in rules:
        if key in base:
            return unit
    if not rets:
        return "no result"
    if rets[0][1] in {"Int?", "Int32", "String", "Int"}:
        return "no unit"
    return "unit of y"


def table_row(bf: Built, base: str, forms: str) -> str:
    """Write one line of the function table."""
    parts = [f"`{camel(c)}` ({unit_of(c, t)})" for c, t in bf.inputs]
    if bf.rets:
        names = ", ".join(n for n, _ in bf.rets)
        rtype = bf.rets[0][1] if len(bf.rets) == 1 else f"{upper_camel(base)}Result"
        shape = bf.structs.get(rtype.split("<", 1)[0])
        if len(bf.rets) == 1 and shape:
            names = ", ".join(n for n, _ in shape)
        result = f"`{rtype}`: {names}"
    else:
        result = "nothing"
    return (
        f"| `{camel(base)}` | {forms} | {'; '.join(parts) or 'none'} | "
        f"{result} ({result_unit(base, bf.rets)}) |"
    )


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


def page_block(built: list[Built], functions_text: str) -> str:
    """Write the generated part of the page."""
    lines = [BEGIN, "", "| Function | Forms | Inputs, with units | Result, with unit |"]
    lines.append("| --- | --- | --- | --- |")
    bases: dict[str, list[Built]] = {}
    for b in built:
        bases.setdefault(b.name.removesuffix("_f32"), []).append(b)
    for base, group in bases.items():
        forms = "`Double` and `Float`" if len(group) > 1 else "`Double`"
        if base.endswith(("_u", "_u_cov", "_u_xq")):
            forms += ", with uncertainty"
        if "sorted" in base or "batch" in base or "bulk" in base:
            forms += ", bulk"
        lines.append(table_row(group[0], base, forms))
    lines.append("")
    names = {camel(b).lower() for b in bases}
    left = []
    for snake, plain in plain_words(functions_text).items():
        if camel(snake).lower() in names and plain:
            lines += [f"### {camel(snake)}", "", plain, ""]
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
    built = build_all(parse_header(HEADER_FILE.read_text()))
    if not built:
        fail("no function found in the header")
    files = {
        OUT_DIR / "Types.swift": TYPES_SWIFT,
        OUT_DIR / "Results.swift": structs_file(built),
        OUT_DIR / "Interp.swift": interp_file(built),
    }
    if PAGE.exists() and BEGIN in PAGE.read_text():
        block = page_block(built, FUNCTIONS_PAGE.read_text())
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
