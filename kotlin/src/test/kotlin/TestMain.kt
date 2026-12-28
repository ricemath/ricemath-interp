// Tests of the Kotlin package. Usage: TestMain NAME [ARGUMENTS]. A failed test throws an exception.
import com.ricemath.interp.kotlin.End
import com.ricemath.interp.kotlin.ErrorKind
import com.ricemath.interp.kotlin.Extrapolate
import com.ricemath.interp.kotlin.InterpException
import com.ricemath.interp.kotlin.akimaSlopes
import com.ricemath.interp.kotlin.bicubic
import com.ricemath.interp.kotlin.bicubicSlopes
import com.ricemath.interp.kotlin.bilinear
import com.ricemath.interp.kotlin.checkValues
import com.ricemath.interp.kotlin.cubicEval
import com.ricemath.interp.kotlin.cubicIntegral
import com.ricemath.interp.kotlin.cubicSplineSlopes
import com.ricemath.interp.kotlin.errorKind
import com.ricemath.interp.kotlin.linearEval
import com.ricemath.interp.kotlin.linearIntegral
import com.ricemath.interp.kotlin.makimaSlopes
import com.ricemath.interp.kotlin.pchipSlopes
import com.ricemath.interp.kotlin.periodicSplineSlopes
import com.ricemath.interp.kotlin.version
import java.io.File

class TestFailure(message: String) : RuntimeException(message)

fun check(condition: Boolean, what: String) {
    if (!condition) throw TestFailure(what)
}

/** A function of the wrapper has a Kotlin name and the C function it calls has a snake_case name. */
fun camel(snake: String): String =
    snake.split("_").mapIndexed { i, w -> if (i == 0) w else w.replaceFirstChar { it.uppercase() } }
        .joinToString("")

fun coverage(header: String, tsv: String) {
    val reasons = File(tsv).readLines().filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank(), "line of $tsv needs function, tab, reason: $it")
        cells[0] to cells[1]
    }
    val wrapper = Class.forName("com.ricemath.interp.kotlin.InterpKt")
    val methods = wrapper.methods.filter { !it.name.contains('$') }.groupBy { it.name }
    val names = Regex("(?m)^(?:int32_t|const char \\*) rm_interp_(\\w+)\\(").findAll(File(header).readText())
        .map { it.groupValues[1] }.toList()
    check(names.isNotEmpty(), "no function found in $header")
    val missing = mutableListOf<String>()
    for (name in names) {
        val base = if (name.endsWith("_f32")) name.dropLast(4) else name
        val count = methods[camel(base)]?.size ?: 0
        if (name in reasons) continue
        if (count == 0) missing += "rm_interp_$name: no Kotlin call and no line in $tsv"
        else if (name.endsWith("_f32") && count < 2) missing += "rm_interp_$name: no float form"
    }
    check(missing.isEmpty(), missing.joinToString("; "))
    for ((name, reason) in reasons) println("no Kotlin call: $name ($reason)")
    println("header functions: ${names.size}")
}

fun errors() {
    fun expect(kind: ErrorKind, what: String, call: () -> Unit): InterpException {
        try {
            call()
        } catch (e: InterpException) {
            check(e.kind() == kind, "$what: expected $kind, got ${e.kind()}")
            return e
        }
        throw TestFailure("$what: no exception")
    }
    val e = expect(ErrorKind.NOT_INCREASING, "equal knots") {
        pchipSlopes(doubleArrayOf(0.0, 1.0, 1.0, 2.0), doubleArrayOf(1.0, 2.0, 3.0, 1.0))
    }
    check(e.field() == "x", "field is x, got ${e.field()}")
    check(e.index().isPresent && e.index().asLong == 2L, "index 2, got ${e.index()}")
    check(e.position() >= 0, "position ${e.position()}")
    check(e.message!!.contains("NOT_INCREASING"), "message: ${e.message}")
    expect(ErrorKind.TOO_FEW_POINTS, "one point") { akimaSlopes(doubleArrayOf(0.0), doubleArrayOf(1.0)) }
    expect(ErrorKind.NOT_FINITE, "nan value") { checkValues(doubleArrayOf(1.0, Double.NaN)) }
    expect(ErrorKind.NOT_FINITE, "nan value f32") { checkValues(floatArrayOf(1f, Float.NaN)) }
    expect(ErrorKind.LENGTH_MISMATCH, "short y") {
        makimaSlopes(doubleArrayOf(0.0, 1.0, 2.0), doubleArrayOf(1.0, 2.0))
    }
    val x = doubleArrayOf(0.0, 1.0)
    val y = doubleArrayOf(1.0, 3.0)
    expect(ErrorKind.OUTSIDE_GRID, "outside") { linearEval(x, y, t = 5.0) }
    expect(ErrorKind.LENGTH_MISMATCH, "short z") {
        bilinear(x, x, doubleArrayOf(1.0, 2.0, 3.0), 0.5, 0.5)
    }
    expect(ErrorKind.INVALID_INPUT, "nan point") { linearEval(x, y, Extrapolate.END_PIECE, Double.NaN) }
    val d = cubicSplineSlopes(doubleArrayOf(0.0, 1.0, 2.0, 3.0), doubleArrayOf(0.0, 1.0, 4.0, 9.0), End.natural())
    check(d.size == 4, "good call after errors")
    check(errorKind(3 + 256) == ErrorKind.NOT_FINITE, "errorKind decodes a code")
    check(version().isNotEmpty(), "version")
    println("errors: ok")
}

class Row(private val cells: Map<String, String>) {
    fun get(c: String): String = cells.getValue(c)
    fun num(c: String): Double = parse(get(c))
    fun has(c: String): Boolean = get(c) != "-"
    fun list(c: String): DoubleArray? =
        if (get(c) == "-") null else get(c).split(",").map { parse(it) }.toDoubleArray()
}

fun parse(s: String): Double = when (s.lowercase()) {
    "nan" -> Double.NaN
    "inf", "+inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

fun read(file: File): List<Row> {
    var header: List<String>? = null
    val rows = mutableListOf<Row>()
    for (line in file.readLines()) {
        if (line.startsWith("#") || line.isBlank()) continue
        val cells = line.split("\t")
        val h = header
        if (h == null) {
            header = cells
            continue
        }
        rows += Row(h.indices.associate { h[it] to cells[it] })
    }
    return rows
}

fun f(a: DoubleArray): FloatArray = FloatArray(a.size) { a[it].toFloat() }
fun d(a: FloatArray): DoubleArray = DoubleArray(a.size) { a[it].toDouble() }

class LengthError(val kind: ErrorKind) : RuntimeException()

fun end(item: String, extra: DoubleArray?): End = when (item) {
    "spline_natural" -> End.natural()
    "spline_clamped" -> End.clamped(extra!![0], extra[1])
    "spline_second" -> End.secondDerivative(extra!![0], extra[1])
    else -> End.notAKnot()
}

fun slopes(f32: Boolean, item: String, x: DoubleArray, y: DoubleArray, extra: DoubleArray?): DoubleArray {
    if (item == "hermite") {
        if (extra == null || extra.size != x.size) throw LengthError(ErrorKind.LENGTH_MISMATCH)
        return extra
    }
    if (f32) {
        val fx = f(x)
        val fy = f(y)
        return d(
            when (item) {
                "spline_periodic" -> periodicSplineSlopes(fx, fy)
                "pchip" -> pchipSlopes(fx, fy)
                "akima" -> akimaSlopes(fx, fy)
                "makima" -> makimaSlopes(fx, fy)
                else -> cubicSplineSlopes(fx, fy, end(item, extra))
            },
        )
    }
    return when (item) {
        "spline_periodic" -> periodicSplineSlopes(x, y)
        "pchip" -> pchipSlopes(x, y)
        "akima" -> akimaSlopes(x, y)
        "makima" -> makimaSlopes(x, y)
        else -> cubicSplineSlopes(x, y, end(item, extra))
    }
}

fun norm(s: String): String = s.replace("_", "").lowercase()

var rowCount = 0

/** Run one row; an expected error must match the kind and, when the file names it, the field. */
fun runRow(what: String, r: Row, body: () -> Unit) {
    val err = r.get("error")
    var kind: ErrorKind? = null
    var field = ""
    try {
        body()
    } catch (e: InterpException) {
        kind = e.kind()
        field = e.field()
    } catch (e: LengthError) {
        kind = e.kind
    }
    if (kind == null) {
        check(err == "-", "$what: expected error $err, got a value")
        return
    }
    check(err != "-", "$what: unexpected error $kind $field")
    val p = err.split(":")
    check(norm(p[0]) == norm(kind.name), "$what: expected $err, got $kind $field")
    if (p.size > 1 && field.isNotEmpty()) check(p[1] == field, "$what: expected field ${p[1]}, got $field")
}

fun near(what: String, got: Double, want: Double, k: Double, eps: Double, scale: Double) {
    val tol = k * eps * scale
    check(Math.abs(got - want) <= tol, "$what: got $got, want $want, tolerance $tol")
}

fun ext(r: Row): Extrapolate = if (r.get("ext") == "end") Extrapolate.END_PIECE else Extrapolate.ERROR

fun replay(dirName: String) {
    val dir = File(dirName)
    for (f32 in listOf(false, true)) {
        val eps = if (f32) Math.scalb(1.0, -23) else Math.scalb(1.0, -52)
        val sfx = if (f32) "_f32" else ""
        for (r in read(File(dir, "slopes$sfx.tsv"))) {
            val what = "slopes $f32 ${r.get("item")} ${r.get("case")}"
            rowCount++
            runRow(what, r) {
                val got = slopes(f32, r.get("item"), r.list("x")!!, r.list("y")!!, r.list("extra"))
                val want = r.list("slopes")!!
                check(got.size == want.size, "$what: length")
                for (i in want.indices) near("$what[$i]", got[i], want[i], r.num("k"), eps, r.num("scale"))
            }
        }
        for (r in read(File(dir, "points$sfx.tsv"))) {
            val item = r.get("item")
            val what = "points $f32 $item ${r.get("case")} t=${r.get("t")}"
            rowCount++
            runRow(what, r) {
                val x = r.list("x")!!
                val y = r.list("y")!!
                val t = r.num("t")
                val value: Double
                val d1: Double
                var d2 = Double.NaN
                if (item == "linear") {
                    val e = if (f32) linearEval(f(x), f(y), ext(r), t.toFloat()) else linearEval(x, y, ext(r), t)
                    value = e.value
                    d1 = e.derivative
                } else {
                    val sl = slopes(f32, item, x, y, r.list("extra"))
                    val e = if (f32) cubicEval(f(x), f(y), f(sl), ext(r), t.toFloat()) else cubicEval(x, y, sl, ext(r), t)
                    value = e.value
                    d1 = e.derivative
                    d2 = e.secondDerivative
                }
                val k = r.num("k")
                near("$what value", value, r.num("value"), k, eps, r.num("s0"))
                near("$what d1", d1, r.num("d1"), k, eps, r.num("s1"))
                if (r.has("d2")) near("$what d2", d2, r.num("d2"), k, eps, r.num("s2"))
            }
        }
        for (r in read(File(dir, "integrals$sfx.tsv"))) {
            val item = r.get("item")
            val what = "integrals $f32 $item ${r.get("case")} ${r.get("a")}..${r.get("b")}"
            rowCount++
            runRow(what, r) {
                val x = r.list("x")!!
                val y = r.list("y")!!
                val a = r.num("a")
                val b = r.num("b")
                val got: Double
                if (item == "linear") {
                    got = if (f32) linearIntegral(f(x), f(y), ext(r), a.toFloat(), b.toFloat())
                    else linearIntegral(x, y, ext(r), a, b)
                } else {
                    val sl = slopes(f32, item, x, y, r.list("extra"))
                    got = if (f32) cubicIntegral(f(x), f(y), f(sl), ext(r), a.toFloat(), b.toFloat())
                    else cubicIntegral(x, y, sl, ext(r), a, b)
                }
                near(what, got, r.num("integral"), r.num("k"), eps, r.num("scale"))
            }
        }
        for (r in read(File(dir, "grid2d$sfx.tsv"))) {
            val what = "grid2d $f32 ${r.get("item")} ${r.get("case")} ${r.get("px")},${r.get("py")}"
            rowCount++
            runRow(what, r) {
                val x = r.list("x")!!
                val y = r.list("y")!!
                val z = r.list("z")!!
                val px = r.num("px")
                val py = r.num("py")
                val s = if (r.get("item") == "bilinear") {
                    if (f32) bilinear(f(x), f(y), f(z), px.toFloat(), py.toFloat(), ext(r))
                    else bilinear(x, y, z, px, py, ext(r))
                } else if (f32) {
                    val sl = bicubicSlopes(f(x), f(y), f(z))
                    bicubic(f(x), f(y), f(z), sl, px.toFloat(), py.toFloat(), ext(r))
                } else {
                    bicubic(x, y, z, bicubicSlopes(x, y, z), px, py, ext(r))
                }
                val k = r.num("k")
                near("$what value", s.value, r.num("value"), k, eps, r.num("s0"))
                near("$what dx", s.dx, r.num("dx"), k, eps, r.num("sx"))
                near("$what dy", s.dy, r.num("dy"), k, eps, r.num("sy"))
            }
        }
    }
    check(rowCount > 4000, "rows replayed: $rowCount")
    println("replayed $rowCount rows")
    println("no replay data: the functions that the Java replay does not cover (derivatives, uncertainty, B-spline, grids in N dimensions, RBF, AAA) have no rows in the data files of these four item groups")
}

fun page(path: String) {
    val text = File(path).readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page says in preparation")
    check(text.contains("<!-- kotlin-functions:begin") && text.contains("<!-- kotlin-functions:end -->"), "no function table")
    check(Regex("(?m)^## Release notes\\s*$").containsMatchIn(text), "no Release notes")
    check(Regex("(?m)^## Install\\s*$").containsMatchIn(text), "no Install")
    val wrapper = Class.forName("com.ricemath.interp.kotlin.InterpKt")
    for (name in wrapper.methods.map { it.name }.filter { !it.contains('$') }.toSet()) {
        if (name in setOf("equals", "hashCode", "toString", "wait", "notify", "notifyAll", "getClass")) continue
        check(text.contains("| `$name` |"), "the table has no line for $name")
    }
    println("page: ok")
}

fun main(args: Array<String>) {
    when (args.getOrNull(0)) {
        "coverage" -> coverage(args[1], args[2])
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page(args[1])
        else -> throw TestFailure("usage: TestMain coverage HEADER TSV | replay DIR | errors | page PAGE")
    }
}
