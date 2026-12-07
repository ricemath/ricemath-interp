//! Native call traces for WebAssembly fixture replay, including expected core failures.
use ricemath_interp::{Error, Float};
use ricemath_interp_capi::error_status;
use ricemath_interp_wasm::{FUNCTION_NAMES, Fault, call, error_record};
use std::collections::HashMap;
use std::io::Write;

#[derive(Debug)]
struct CallFault(Fault);
impl core::fmt::Display for CallFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl core::error::Error for CallFault {}

type TraceResult<T> = Result<T, Box<dyn core::error::Error>>;

fn code(e: &Error) -> String {
    match e {
        Error::TooFewPoints { name, .. } => format!("TooFewPoints:{name}"),
        Error::NotIncreasing { name, index } => format!("NotIncreasing:{name}:{index}"),
        Error::NotFinite { name, index } => format!("NotFinite:{name}:{index}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::BufferTooShort { name, .. } => format!("BufferTooShort:{name}"),
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::OutsideGrid => "OutsideGrid".to_string(),
        Error::OutOfRange { name } => format!("OutOfRange:{name}"),
        _ => format!("{e:?}"),
    }
}
fn bits(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
struct Trace<'a> {
    file: &'a str,
    case: &'a str,
    count: &'a mut usize,
}
impl Trace<'_> {
    fn run<T: Float>(&mut self, f: u32, rule: i32, args: &[f64]) -> TraceResult<Vec<f64>> {
        let mut out = Vec::new();
        let result = call::<T>(f, rule, args, &mut out);
        let (status, name) = match &result {
            Ok(()) => (0, String::new()),
            Err(Fault::Core(e)) => (
                error_status(e),
                error_record(e)
                    .name
                    .iter()
                    .take_while(|&&c| c != 0)
                    .map(|&c| char::from(c.to_ne_bytes()[0]))
                    .collect(),
            ),
            Err(Fault::BadCall(_)) => (100, String::new()),
        };
        let precision = if T::MANTISSA_DIGITS == 24 {
            "f32"
        } else {
            "f64"
        };
        let matlab = std::env::args().any(|a| a == "--matlab");
        let tag = if matlab { "R" } else { "C" };
        write!(
            std::io::stdout(),
            "{tag}\t{precision}\t{}\t{}\t{}\t{rule}\t{}\t{status}\t{}\t{}",
            self.file,
            self.case,
            FUNCTION_NAMES
                .get(usize::try_from(f)?)
                .ok_or("unknown function")?
                .to_str()?,
            bits(args),
            if status == 0 { bits(&out) } else { "-".into() },
            if name.is_empty() { "-" } else { &name }
        )?;
        if matlab {
            write_detail(f, &name, result.as_ref().err())?;
        }
        writeln!(std::io::stdout())?;
        *self.count += 1;
        result.map(|()| out).map_err(|e| CallFault(e).into())
    }
}
// C argument aliases are distinct from the preserved core field in a detail record.
fn write_detail(f: u32, field: &str, fault: Option<&Fault>) -> TraceResult<()> {
    let Some(Fault::Core(e)) = fault else {
        write!(std::io::stdout(), "\t0\t0\t-\t-\t-\t-\t-")?;
        return Ok(());
    };
    let names = match f {
        0 => "x n min_points",
        1 => "y n",
        2 => "x n t out",
        3 | 5 => "curve t out",
        4 | 6 => "curve a b out",
        7 => "x y n end work d",
        8 => "x y n work d",
        9..=11 => "x y n d",
        12 | 13 => "curve t m out",
        14 => "grid px py extrapolate out",
        15 => "grid work slopes",
        16 => "grid slopes px py extrapolate out",
        _ => "",
    };
    let alias = match f {
        3..=6 | 12 | 13 if matches!(field, "x" | "y" | "d" | "n" | "extrapolate") => "curve",
        14..=16 if matches!(field, "x" | "y" | "z" | "nx" | "ny") => "grid",
        14 | 16 if field == "p" => "px",
        _ => field,
    };
    let kind = error_status(e);
    let position = if matches!(kind, 7 | 8 | 10 | 11) {
        None
    } else {
        names.split_whitespace().position(|name| name == alias)
    };
    let code = kind + position.map_or(0, |p| 256 * i32::try_from(p + 1).unwrap_or(0));
    let d = ricemath_interp_capi::fault_of(e, code).detail();
    let count = |bit, value: u64| match d.set & bit {
        0 => "-".into(),
        _ => value.to_string(),
    };
    let reason = match e {
        Error::InvalidInput { reason, .. } => *reason,
        _ => "-",
    };
    write!(
        std::io::stdout(),
        "\t{code}\t{}\t{}\t{}\t{}\t{}\t{e}",
        d.set,
        count(1, d.expected),
        count(2, d.found),
        count(4, d.index),
        reason
    )?;
    Ok(())
}

struct Row<'a>(HashMap<&'a str, &'a str>);
impl Row<'_> {
    fn get(&self, column: &str) -> &str {
        self.0.get(column).copied().unwrap_or("-")
    }
    fn list(&self, column: &str) -> TraceResult<Vec<f64>> {
        match self.get(column) {
            "-" => Ok(Vec::new()),
            v => v.split(',').map(|s| Ok(s.parse()?)).collect(),
        }
    }
    fn num(&self, column: &str) -> TraceResult<f64> {
        Ok(self.get(column).parse()?)
    }
}

fn slopes<T: Float>(
    item: &str,
    extra: &[f64],
    n: f64,
    xy: &[f64],
    trace: &mut Trace<'_>,
) -> TraceResult<Vec<f64>> {
    let d = match item {
        "linear" => Vec::new(),
        "hermite" => extra.to_vec(),
        _ => {
            let (f, end) = match item {
                "spline_not_a_knot" => (7, 0),
                "spline_natural" => (7, 1),
                "spline_clamped" => (7, 2),
                "spline_second" => (7, 3),
                "spline_periodic" => (8, 0),
                "pchip" => (9, 0),
                "akima" => (10, 0),
                "makima" => (11, 0),
                _ => return Err(format!("unknown fixture item {item}").into()),
            };
            let mut args = if f == 7 {
                vec![
                    extra.first().copied().unwrap_or(0.0),
                    extra.get(1).copied().unwrap_or(0.0),
                    n,
                ]
            } else {
                vec![n]
            };
            args.extend(xy);
            trace.run::<T>(f, end, &args)?
        }
    };
    Ok(d)
}

/// Checks a fresh-vector result against the independent reference columns (k * eps * scale).
fn check_reference<T: Float>(
    row: &Row<'_>,
    got: &[f64],
    columns: &[(&str, &str)],
) -> TraceResult<()> {
    let columns: Vec<_> = columns.iter().filter(|(v, _)| row.get(v) != "-").collect();
    if columns.len() != got.len() {
        return Err(format!("reference count {} vs result {}", columns.len(), got.len()).into());
    }
    for (actual, (value, scale)) in got.iter().zip(columns) {
        let tolerance = row.num("k")? * T::EPSILON.to_f64() * row.num(scale)?;
        let expected = row.num(value)?;
        if (actual - expected).abs() > tolerance {
            return Err(format!("{value}: {actual} vs reference {expected}").into());
        }
    }
    Ok(())
}

fn replay_row<T: Float>(file: &str, row: &Row<'_>, trace: &mut Trace<'_>) -> TraceResult<()> {
    let fresh = file == "fresh";
    // A fresh row names its table kind in a column; a fixture row names it by file.
    let file = if fresh { row.get("kind") } else { file };
    let (x, y, extra) = (row.list("x")?, row.list("y")?, row.list("extra")?);
    let n = f64::from(u32::try_from(x.len())?);
    let xy: Vec<_> = x.iter().chain(&y).copied().collect();
    let ext = i32::from(row.get("ext") != "error");
    let item = row.get("item");
    if matches!(item, "bilinear" | "bicubic") {
        let grid: Vec<_> = xy.iter().copied().chain(row.list("z")?).collect();
        let ny = f64::from(u32::try_from(y.len())?);
        let shape = [n, ny];
        let mut args = vec![row.num("px")?, row.num("py")?, n, ny];
        args.extend(&grid);
        if item == "bicubic" {
            args.extend(trace.run::<T>(15, 0, &[shape.to_vec(), grid].concat())?);
        }
        let out = trace.run::<T>(if item == "bilinear" { 14 } else { 16 }, ext, &args)?;
        if fresh {
            let c = [("value", "s0"), ("dx", "sx"), ("dy", "sy")];
            check_reference::<T>(row, &out, &c)?;
        }
        return Ok(());
    }
    let d = slopes::<T>(item, &extra, n, &xy, trace)?;
    if file.starts_with("slopes") {
        if fresh && row.get("slopes") != "-" {
            let scale = row.num("scale")?;
            let want = row.list("slopes")?;
            if want.len() != d.len() {
                return Err("fresh slope count".into());
            }
            for (a, e) in d.iter().zip(want) {
                if (a - e).abs() > row.num("k")? * T::EPSILON.to_f64() * scale {
                    return Err(format!("slope {a} vs reference {e}").into());
                }
            }
        }
        return Ok(());
    }
    let linear = item == "linear";
    let mut curve = xy.clone();
    // A short y consumes the packed tail; omit d so grid/value checks fail first.
    if !linear && y.len() >= x.len() {
        curve.extend(&d);
    }
    if file.starts_with("integrals") {
        let out = trace.run::<T>(
            if linear { 4 } else { 6 },
            ext,
            &[vec![row.num("a")?, row.num("b")?, n], curve].concat(),
        )?;
        if fresh {
            check_reference::<T>(row, &out, &[("integral", "scale")])?;
        }
    } else {
        let t = row.num("t")?;
        let out = trace.run::<T>(
            if linear { 3 } else { 5 },
            ext,
            &[vec![t, n], curve.clone()].concat(),
        )?;
        if fresh {
            let c = [("value", "s0"), ("d1", "s1"), ("d2", "s2")];
            check_reference::<T>(row, &out, &c)?;
        }
        trace.run::<T>(2, 0, &[vec![t], x.clone()].concat())?;
        if matches!(item, "linear" | "hermite") {
            trace.run::<T>(
                if linear { 12 } else { 13 },
                ext,
                &[vec![n], curve, vec![t]].concat(),
            )?;
        }
    }
    Ok(())
}

fn replay<T: Float>(file: &str, text: &str, count: &mut usize) -> TraceResult<usize> {
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let mut failed = 0;
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        if cells.len() != head.len() {
            return Err(format!("{file}: row has wrong column count").into());
        }
        let row = Row(head.iter().copied().zip(cells).collect());
        let precision = if T::MANTISSA_DIGITS == 24 {
            "f32"
        } else {
            "f64"
        };
        if file == "fresh" && row.get("type") != precision {
            continue;
        }
        let mut trace = Trace {
            file,
            case: row.get("case"),
            count,
        };
        let result = replay_row::<T>(file, &row, &mut trace);
        let valid = match &result {
            Ok(()) => row.get("error") == "-",
            Err(e) => match e.downcast_ref::<CallFault>() {
                Some(CallFault(Fault::Core(e))) => code(e) == row.get("error"),
                _ => false,
            },
        };
        if !valid {
            writeln!(
                std::io::stderr(),
                "{file} {} {}: expected {}, got {result:?}",
                row.get("item"),
                row.get("case"),
                row.get("error")
            )?;
            failed += 1;
        }
    }
    Ok(failed)
}
fn main() -> TraceResult<()> {
    let (mut count, mut failed) = (0, 0);
    macro_rules! files {
        ($t:ty, $($file:literal),*) => { $(failed += replay::<$t>($file,
            include_str!(concat!("../../tests/fixtures/", $file, ".tsv")), &mut count)?;)* };
    }
    files!(f64, "slopes", "points", "integrals", "grid2d");
    files!(
        f32,
        "slopes_f32",
        "points_f32",
        "integrals_f32",
        "grid2d_f32"
    );
    if std::env::args().any(|a| a == "--fresh") {
        let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
        failed += replay::<f64>("fresh", text, &mut count)?;
        failed += replay::<f32>("fresh", text, &mut count)?;
        // The two grid helpers run on valid and failing inputs; failures are expected here.
        let nan = f64::NAN;
        let mut trace = Trace {
            file: "fresh",
            case: "helpers",
            count: &mut count,
        };
        let probes: [(u32, &[f64]); 10] = [
            // A slope that overflows the precision: out_of_range in both precisions.
            (9, &[3.0, 0.0, 1.0, 2.0, 0.0, 1e38, -1e38]),
            (0, &[2.0, 0.0, 1.0]),
            (0, &[3.0, 0.0, 1.0]),
            (0, &[2.0, 1.0, 1.0]),
            (0, &[2.0, 0.0, nan]),
            (0, &[]),
            (1, &[1.0, 2.0]),
            (1, &[nan]),
            (1, &[f64::INFINITY]),
            (2, &[5.0, 0.0, 1.0]),
        ];
        let _ = trace.run::<f64>(9, 0, &[3.0, 0.0, 1.0, 2.0, 0.0, 1e308, -1e308]);
        for (f, args) in probes {
            let _ = trace.run::<f64>(f, 0, args);
            let _ = trace.run::<f32>(f, 0, args);
        }
    }
    if std::env::args().any(|a| a == "--matlab") {
        let mut trace = Trace {
            file: "coverage",
            case: "checks",
            count: &mut count,
        };
        trace.run::<f64>(0, 0, &[2.0, 0.0, 1.0])?;
        trace.run::<f64>(1, 0, &[0.0, 1.0])?;
        trace.run::<f32>(0, 0, &[2.0, 0.0, 1.0])?;
        trace.run::<f32>(1, 0, &[0.0, 1.0])?;
    }
    writeln!(std::io::stdout(), "END {count}")?;
    if failed != 0 {
        return Err(format!("{failed} fixture rows failed").into());
    }
    Ok(())
}
