//! Native call traces for WebAssembly fixture replay, including expected core failures.
#![expect(
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::needless_pass_by_value,
    clippy::panic,
    clippy::print_stderr,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: fixture trace example, refactory clears it"
)]
use ricemath_interp::{Error, Float};
use ricemath_interp_capi::{error_record, error_status};
use ricemath_interp_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::HashMap;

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
    fn run<T: Float>(&mut self, f: u32, rule: i32, args: Vec<f64>) -> Result<Vec<f64>, Fault> {
        let mut out = Vec::new();
        let result = call::<T>(f, rule, &args, &mut out);
        let (status, name) = match &result {
            Ok(()) => (0, String::new()),
            Err(Fault::Core(e)) => (
                error_status(e),
                error_record(e)
                    .name
                    .iter()
                    .take_while(|&&c| c != 0)
                    .map(|&c| c as u8 as char)
                    .collect(),
            ),
            Err(Fault::BadCall(_)) => (100, String::new()),
        };
        let precision = if T::MANTISSA_DIGITS == 24 {
            "f32"
        } else {
            "f64"
        };
        println!(
            "C\t{precision}\t{}\t{}\t{}\t{rule}\t{}\t{status}\t{}\t{}",
            self.file,
            self.case,
            FUNCTION_NAMES[f as usize].to_str().unwrap(),
            bits(&args),
            if status == 0 { bits(&out) } else { "-".into() },
            if name.is_empty() { "-" } else { &name }
        );
        *self.count += 1;
        result.map(|()| out)
    }
}
fn replay<T: Float>(file: &str, text: &str, count: &mut usize) -> usize {
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<_> = lines.next().unwrap().split('\t').collect();
    let mut failed = 0;
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), head.len());
        let row: HashMap<_, _> = head.iter().copied().zip(cells).collect();
        let get = |c| row.get(c).copied().unwrap_or("-");
        let list = |c| {
            if get(c) == "-" {
                Vec::new()
            } else {
                get(c)
                    .split(',')
                    .map(|s| s.parse::<f64>().unwrap())
                    .collect::<Vec<_>>()
            }
        };
        let num = |c| get(c).parse::<f64>().unwrap();
        let (x, y, extra) = (list("x"), list("y"), list("extra"));
        let n = x.len() as f64;
        let xy: Vec<_> = x.iter().chain(&y).copied().collect();
        let ext = i32::from(get("ext") != "error");
        let item = get("item");
        let mut trace = Trace {
            file,
            case: get("case"),
            count,
        };
        let result = (|| {
            if matches!(item, "bilinear" | "bicubic") {
                let grid: Vec<_> = xy.iter().copied().chain(list("z")).collect();
                let shape = [n, y.len() as f64];
                let mut args = vec![num("px"), num("py"), n, shape[1]];
                args.extend(&grid);
                if item == "bicubic" {
                    args.extend(trace.run::<T>(15, 0, [shape.to_vec(), grid].concat())?);
                }
                trace.run::<T>(if item == "bilinear" { 14 } else { 16 }, ext, args)?;
                return Ok(());
            }
            let d = match item {
                "linear" => Vec::new(),
                "hermite" => extra.clone(),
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
                        _ => panic!("unknown fixture item {item}"),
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
                    args.extend(&xy);
                    trace.run::<T>(f, end, args)?
                }
            };
            if file.starts_with("slopes") {
                return Ok(());
            }
            let linear = item == "linear";
            let mut curve = xy.clone();
            // A short y consumes the packed tail; omit d so grid/value checks fail first.
            if !linear && y.len() >= x.len() {
                curve.extend(&d);
            }
            if file.starts_with("integrals") {
                trace.run::<T>(
                    if linear { 4 } else { 6 },
                    ext,
                    [vec![num("a"), num("b"), n], curve].concat(),
                )?;
            } else {
                let t = num("t");
                trace.run::<T>(
                    if linear { 3 } else { 5 },
                    ext,
                    [vec![t, n], curve.clone()].concat(),
                )?;
                trace.run::<T>(2, 0, [vec![t], x.clone()].concat())?;
                if matches!(item, "linear" | "hermite") {
                    trace.run::<T>(
                        if linear { 12 } else { 13 },
                        ext,
                        [vec![n], curve, vec![t]].concat(),
                    )?;
                }
            }
            Ok::<_, Fault>(())
        })();
        let valid = match &result {
            Ok(()) => get("error") == "-",
            Err(Fault::Core(e)) => code(e) == get("error"),
            Err(Fault::BadCall(_)) => false,
        };
        if !valid {
            eprintln!(
                "{file} {item} {}: expected {}, got {result:?}",
                get("case"),
                get("error")
            );
            failed += 1;
        }
    }
    failed
}
fn main() {
    let (mut count, mut failed) = (0, 0);
    macro_rules! files {
        ($t:ty, $($file:literal),*) => { $(failed += replay::<$t>($file,
            include_str!(concat!("../../tests/fixtures/", $file, ".tsv")), &mut count);)* };
    }
    files!(f64, "slopes", "points", "integrals", "grid2d");
    files!(
        f32,
        "slopes_f32",
        "points_f32",
        "integrals_f32",
        "grid2d_f32"
    );
    println!("END {count}");
    if failed != 0 {
        std::process::exit(1);
    }
}
