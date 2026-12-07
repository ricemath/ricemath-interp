//! Bit-exact replay of the 1-D and 2-D fixture files and sorted batches through the C boundary.

use ricemath_interp::{
    Error, Extrapolate, Float, Linear, PiecewiseCubic, akima, batch, bicubic, bilinear, pchip,
    periodic, spline,
};
use ricemath_interp_capi::*;
use std::collections::BTreeMap;
use std::io::Write;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

fn poisoned_detail() -> RmInterpErrorDetail {
    RmInterpErrorDetail {
        code: i32::from_ne_bytes([0xA5; 4]),
        set: u32::from_ne_bytes([0xA5; 4]),
        expected: u64::from_ne_bytes([0xA5; 8]),
        found: u64::from_ne_bytes([0xA5; 8]),
        index: u64::from_ne_bytes([0xA5; 8]),
        expected_value: f64::from_bits(u64::from_ne_bytes([0xA5; 8])),
        found_value: f64::from_bits(u64::from_ne_bytes([0xA5; 8])),
        field: [core::ffi::c_char::from_ne_bytes([0xA5]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([0xA5]); 128],
    }
}

#[derive(Clone, Copy)]
struct Call {
    code: i32,
    detail: RmInterpErrorDetail,
    without_detail: i32,
}

// Expand within the caller's documented unsafe block, with disjoint local detail storage.
macro_rules! with_detail {
    ($detail:ident, $call:expr) => {{
        let mut storage = poisoned_detail();
        let $detail = &raw mut storage;
        let code = $call;
        let without_detail = if code == 0 {
            0
        } else {
            let $detail = core::ptr::null_mut();
            $call
        };
        Call {
            code,
            detail: storage,
            without_detail,
        }
    }};
}

struct Row<'a> {
    columns: &'a [&'a str],
    cells: Vec<&'a str>,
}

impl Row<'_> {
    fn get(&self, column: &str) -> Option<&str> {
        self.columns
            .iter()
            .position(|&c| c == column)
            .and_then(|i| self.cells.get(i).copied())
    }

    fn required(&self, column: &str) -> TestResult<&str> {
        self.get(column)
            .ok_or_else(|| format!("missing {column}").into())
    }

    fn number<T: Float>(&self, column: &str) -> TestResult<T> {
        Ok(T::from_f64(
            self.get(column)
                .filter(|&v| v != "-")
                .map_or(Ok(0.0), str::parse::<f64>)?,
        ))
    }

    fn list<T: Float>(&self, column: &str) -> TestResult<Vec<T>> {
        match self.required(column)? {
            "-" => Ok(Vec::new()),
            v => v.split(',').map(|n| Ok(T::from_f64(n.parse()?))).collect(),
        }
    }
}

#[derive(Default)]
struct Counts {
    replayed: usize,
    skipped: usize,
    errors: usize,
}

fn replay(
    name: &str,
    text: &str,
    run: impl Fn(&Row<'_>, bool) -> TestResult<(bool, Vec<String>)>,
) -> TestResult<()> {
    let start = std::time::Instant::now();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    let mut counts = BTreeMap::<String, Counts>::new();
    let mut failed = Vec::new();
    let mut rows = 0;
    for line in lines {
        rows += 1;
        let row = Row {
            columns: &columns,
            cells: line.split('\t').collect(),
        };
        assert_eq!(row.cells.len(), columns.len(), "{name}: {line}");
        let item = row.required("item")?;
        let count = counts.entry(item.to_owned()).or_default();
        let (error, differences) = run(&row, name.starts_with("slopes"))?;
        if differences.first().is_some_and(|d| d == "skip") {
            count.skipped += 1;
            continue;
        }
        count.replayed += 1;
        count.errors += usize::from(error);
        for difference in differences {
            failed.push(format!(
                "{name}: {item}: {}: {difference}",
                row.required("case")?
            ));
        }
    }
    let mut total = Counts::default();
    for (item, c) in counts {
        writeln!(
            std::io::stdout(),
            "{name} {item}: replayed={} skipped={} errors={}",
            c.replayed,
            c.skipped,
            c.errors
        )?;
        assert!(c.replayed > 0, "{name}: {item} has no replayed rows");
        total.replayed += c.replayed;
        total.skipped += c.skipped;
        total.errors += c.errors;
    }
    writeln!(
        std::io::stdout(),
        "{name}: replayed={} skipped={} errors={} seconds={:.6}",
        total.replayed,
        total.skipped,
        total.errors,
        start.elapsed().as_secs_f64()
    )?;
    assert_eq!(total.replayed + total.skipped, rows, "{name}");
    assert!(total.errors > 0, "{name}: no replayed error");
    assert!(
        start.elapsed().as_secs() < 60,
        "{name}: exceeded one minute"
    );
    assert!(
        failed.is_empty(),
        "{} differences:\n{}",
        failed.len(),
        failed.join("\n")
    );
    Ok(())
}

/// Rows of the items `linear` and `hermite`, keyed by `(item, case, ext)`.
type BatchGroups<'a> = BTreeMap<(&'a str, &'a str, &'a str), Vec<Vec<&'a str>>>;

fn batch_groups(text: &str) -> TestResult<BatchGroups<'_>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    let at = |name: &str| {
        columns
            .iter()
            .position(|&c| c == name)
            .ok_or("missing column")
    };
    let mut groups = BTreeMap::<_, Vec<Vec<&str>>>::new();
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), columns.len(), "{line}");
        let cell = |name: &str| cells.get(at(name)?).copied().ok_or("missing cell");
        let key = (cell("item")?, cell("case")?, cell("ext")?);
        if matches!(key.0, "linear" | "hermite") {
            groups.entry(key).or_default().push(cells);
        }
    }
    Ok(groups)
}

/// Splits the generated fresh vectors of one precision into curve rows and grid rows.
fn fresh_text(precision: &str) -> TestResult<(String, String)> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header = lines.next().ok_or("missing columns")?;
    let columns: Vec<_> = header.split('\t').collect();
    let at = |name: &str| {
        columns
            .iter()
            .position(|&c| c == name)
            .ok_or("missing column")
    };
    let (kind, ty) = (at("kind")?, at("type")?);
    let (mut curves, mut grids) = (format!("{header}\n"), format!("{header}\n"));
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), columns.len(), "{line}");
        let (Some(&cell_ty), Some(&cell_kind)) = (cells.get(ty), cells.get(kind)) else {
            return Err("short row".into());
        };
        if cell_ty != precision {
            continue;
        }
        let target = if cell_kind == "grid2d" {
            &mut grids
        } else {
            &mut curves
        };
        target.push_str(line);
        target.push('\n');
    }
    Ok((curves, grids))
}

#[rustfmt::skip]
fn expected_code(e: &Error, args: &[&str], px_finite: bool) -> TestResult<i32> {
    let (kind, name) = match *e {
        Error::TooFewPoints { name, .. } => (1, name), Error::NotIncreasing { name, .. } => (2, name),
        Error::NotFinite { name, .. } => (3, name), Error::LengthMismatch { name, .. } => (4, name),
        Error::BufferTooShort { name, .. } => (5, name), Error::InvalidInput { name, .. } => (6, name),
        Error::OutsideGrid => (7, ""), Error::OutOfRange { .. } => (8, ""), _ => (11, ""),
    };
    let name = if args.contains(&"curve") && matches!(name, "x" | "y" | "d" | "n" | "extrapolate") { "curve" }
        else if args.contains(&"grid") && matches!(name, "x" | "y" | "z" | "nx" | "ny") { "grid" }
        else if name == "p" { if px_finite { "py" } else { "px" } } else { name };
    Ok(kind + args.iter().position(|&a| a == name)
        .map(|p| i32::try_from(p).map(|p| 256 * (p + 1))).transpose()?.unwrap_or(0))
}

macro_rules! precision {
    ($module:ident, $t:ty, $cs:ident, $ps:ident, $pc:ident, $ak:ident, $mk:ident,
     $le:ident, $li:ident, $ce:ident, $ci:ident, $slopes:literal, $points:literal, $integrals:literal,
     $bl:ident, $bs:ident, $bc:ident, $lv:ident, $cv:ident, $grids:literal) => {
        mod $module {
            use super::*;

            fn compare(
                expected: Result<Vec<$t>, Error>,
                call: Call,
                out: &[$t],
                args: &[&str],
                px_finite: bool,
            ) -> TestResult<(bool, Vec<String>)> {
                let mut differences = Vec::new();
                let status = call.code;
                let wanted_detail = match expected.as_ref() {
                    Ok(_) => fault_of(&Error::OutsideGrid, 0).detail(),
                    Err(e) => fault_of(e, expected_code(e, args, px_finite)?).detail(),
                };
                if call.detail != wanted_detail {
                    differences.push(format!("detail {:?} != {wanted_detail:?}", call.detail));
                }
                // Compare float bits as well, so success must clear negative zero too.
                if call.detail.expected_value.to_bits() != wanted_detail.expected_value.to_bits()
                    || call.detail.found_value.to_bits() != wanted_detail.found_value.to_bits()
                {
                    differences.push("detail floating-point bits differ".to_owned());
                }
                if call.without_detail != status {
                    differences.push(format!(
                        "null detail code {} != {status}",
                        call.without_detail
                    ));
                }
                let error = expected.is_err();
                match expected {
                    Err(e) => {
                        let wanted = expected_code(&e, args, px_finite)?;
                        if status != wanted {
                            differences
                                .push(format!("expected {e:?}: code={wanted}, got={status}"));
                        }
                    }
                    Ok(values) => {
                        let expected: Vec<_> = values.iter().map(|v| v.to_bits()).collect();
                        let actual: Vec<_> = out.iter().map(|v| v.to_bits()).collect();
                        if status != 0 || expected != actual {
                            differences
                                .push(format!("status={status}, bits {actual:?} != {expected:?}"));
                        }
                    }
                }
                Ok((error, differences))
            }

            fn solve_local(
                item: &str,
                x: &[$t],
                y: &[$t],
                d: &mut [$t],
                cd: &mut [$t],
            ) -> TestResult<(Result<(), Error>, Call)> {
                let n = x.len();
                let (core, status);
                // SAFETY: the caller provides live, disjoint n-element input and output slices.
                unsafe {
                    match item {
                        "pchip" => {
                            core = pchip::pchip_slopes(x, y, d);
                            status = with_detail!(
                                detail,
                                $pc(x.as_ptr(), y.as_ptr(), n, cd.as_mut_ptr(), detail,)
                            );
                        }
                        "akima" => {
                            core = akima::akima_slopes(x, y, d);
                            status = with_detail!(
                                detail,
                                $ak(x.as_ptr(), y.as_ptr(), n, cd.as_mut_ptr(), detail,)
                            );
                        }
                        "makima" => {
                            core = akima::makima_slopes(x, y, d);
                            status = with_detail!(
                                detail,
                                $mk(x.as_ptr(), y.as_ptr(), n, cd.as_mut_ptr(), detail,)
                            );
                        }
                        _ => return Err(format!("unknown local slope item {item}").into()),
                    }
                }
                Ok((core, status))
            }

            fn solve(
                item: &str,
                x: &[$t],
                y: &[$t],
                extra: &[$t],
                d: &mut [$t],
                cd: &mut [$t],
            ) -> TestResult<(Result<(), Error>, Call)> {
                let n = x.len();
                let mut work = vec![<$t>::default(); 2 * n];
                let mut cwork = vec![<$t>::default(); 2 * n];
                let (core, status);
                // SAFETY: x/y have n live aligned elements (including non-null empty Vec pointers).
                // d/cd have n writable elements; work/cwork have 2*n. All buffers are disjoint.
                unsafe {
                    match item {
                        "spline_not_a_knot" | "spline_natural" | "spline_clamped"
                        | "spline_second" => {
                            let kind = match item {
                                "spline_not_a_knot" => 0,
                                "spline_natural" => 1,
                                "spline_clamped" => 2,
                                _ => 3,
                            };
                            let left = extra.first().copied().unwrap_or(0.0);
                            let right = extra.get(1).copied().unwrap_or(0.0);
                            core = spline::cubic_spline_slopes(
                                x,
                                y,
                                end_from_code(kind, left, right).ok_or("unknown end kind")?,
                                &mut work,
                                d,
                            );
                            status = with_detail!(
                                detail,
                                $cs(
                                    x.as_ptr(),
                                    y.as_ptr(),
                                    n,
                                    RmInterpEnd { kind, left, right },
                                    cwork.as_mut_ptr(),
                                    cd.as_mut_ptr(),
                                    detail,
                                )
                            );
                        }
                        "spline_periodic" => {
                            core = periodic::periodic_spline_slopes(x, y, &mut work, d);
                            status = with_detail!(
                                detail,
                                $ps(
                                    x.as_ptr(),
                                    y.as_ptr(),
                                    n,
                                    cwork.as_mut_ptr(),
                                    cd.as_mut_ptr(),
                                    detail,
                                )
                            );
                        }
                        "pchip" | "akima" | "makima" => {
                            return solve_local(item, x, y, d, cd);
                        }
                        _ => return Err(format!("unknown item {item}").into()),
                    }
                }
                Ok((core, status))
            }

            fn run(row: &Row<'_>, slope_file: bool) -> TestResult<(bool, Vec<String>)> {
                let item = row.required("item")?;
                let x = row.list::<$t>("x")?;
                let y = row.list::<$t>("y")?;
                let extra = row.list::<$t>("extra")?;
                let n = x.len();
                // The C ABI has a single n, so it cannot express unequal input lengths.
                if y.len() != n
                    || (item == "hermite" && extra.len() != n)
                    || (matches!(item, "spline_clamped" | "spline_second") && extra.len() != 2)
                {
                    return Ok((false, vec!["skip".to_owned()]));
                }
                let mut d = vec![<$t>::default(); n];
                let mut cd = vec![<$t>::default(); n];
                let mut differences = Vec::new();
                if item == "hermite" {
                    d.copy_from_slice(&extra);
                    cd.copy_from_slice(&extra);
                } else if item != "linear" {
                    let (core, status) = solve(item, &x, &y, &extra, &mut d, &mut cd)?;
                    let (error, diff) = compare(
                        core.map(|()| d.clone()),
                        status,
                        &cd,
                        match item {
                            "spline_periodic" => &["x", "y", "n", "work", "d"],
                            "pchip" | "akima" | "makima" => &["x", "y", "n", "d"],
                            _ => &["x", "y", "n", "end", "work", "d"],
                        },
                        true,
                    )?;
                    differences.extend(diff.into_iter().map(|d| format!("slopes: {d}")));
                    if error || status.code != 0 || slope_file {
                        return Ok((error, differences));
                    }
                }
                assert!(!slope_file, "unexpected slope item {item}");
                let (error, diff) = evaluate(row, item, &x, &y, &d, &cd)?;
                differences.extend(diff);
                Ok((error, differences))
            }

            fn evaluate(
                row: &Row<'_>,
                item: &str,
                x: &[$t],
                y: &[$t],
                d: &[$t],
                cd: &[$t],
            ) -> TestResult<(bool, Vec<String>)> {
                let extrapolate = i32::from(row.get("ext") != Some("error"));
                let ext = if extrapolate == 0 {
                    Extrapolate::Error
                } else {
                    Extrapolate::EndPiece
                };
                let curve = RmInterpCurve {
                    x: x.as_ptr(),
                    y: y.as_ptr(),
                    d: cd.as_ptr(),
                    n: x.len(),
                    extrapolate,
                };
                let integral = row.get("a").is_some_and(|a| a != "-");
                let (t, a, b) = (
                    row.number::<$t>("t")?,
                    row.number::<$t>("a")?,
                    row.number::<$t>("b")?,
                );
                let mut out = [<$t>::default(); 3];
                let (core, status, len);
                // SAFETY: descriptor and n-element inputs remain live; cd is the C-computed slope
                // buffer. out has three aligned writable elements and overlaps no input.
                unsafe {
                    if item == "linear" {
                        let line = Linear::new(x, y, ext);
                        if integral {
                            core = line.and_then(|c| c.integral(a, b)).map(|v| vec![v]);
                            status =
                                with_detail!(detail, $li(&curve, a, b, out.as_mut_ptr(), detail));
                            len = 1;
                        } else {
                            core = line.and_then(|c| c.eval(t)).map(|v| v.to_vec());
                            status = with_detail!(detail, $le(&curve, t, out.as_mut_ptr(), detail));
                            len = 2;
                        }
                    } else {
                        let cubic = PiecewiseCubic::new(x, y, d, ext);
                        if integral {
                            core = cubic.and_then(|c| c.integral(a, b)).map(|v| vec![v]);
                            status =
                                with_detail!(detail, $ci(&curve, a, b, out.as_mut_ptr(), detail));
                            len = 1;
                        } else {
                            core = cubic.and_then(|c| c.eval(t)).map(|v| v.to_vec());
                            status = with_detail!(detail, $ce(&curve, t, out.as_mut_ptr(), detail));
                            len = 3;
                        }
                    }
                }
                let (error, diff) = compare(
                    core,
                    status,
                    out.get(..len).ok_or("invalid output length")?,
                    if integral {
                        &["curve", "a", "b", "out"]
                    } else {
                        &["curve", "t", "out"]
                    },
                    true,
                )?;
                Ok((error, diff))
            }

            fn run_grid(row: &Row<'_>, _: bool) -> TestResult<(bool, Vec<String>)> {
                let item = row.required("item")?;
                let (x, y, z) = (
                    row.list::<$t>("x")?,
                    row.list::<$t>("y")?,
                    row.list::<$t>("z")?,
                );
                let (nx, ny) = (x.len(), y.len());
                // RmInterpGrid2 has no length for z, so it cannot express another count.
                if z.len() != nx * ny {
                    return Ok((false, vec!["skip".to_owned()]));
                }
                let ext = if row.get("ext") == Some("error") {
                    Extrapolate::Error
                } else {
                    Extrapolate::EndPiece
                };
                let code = i32::from(row.get("ext") != Some("error"));
                let (px, py) = (row.number::<$t>("px")?, row.number::<$t>("py")?);
                let grid = RmInterpGrid2 {
                    x: x.as_ptr(),
                    nx,
                    y: y.as_ptr(),
                    ny,
                    z: z.as_ptr(),
                };
                let mut out = [<$t>::default(); 3];
                if item == "bilinear" {
                    let core = bilinear::bilinear(&x, &y, &z, [px, py], ext).map(|v| v.to_vec());
                    // SAFETY: grid arrays are live with the stated lengths; out has three elements.
                    let status = unsafe {
                        with_detail!(detail, $bl(&grid, px, py, code, out.as_mut_ptr(), detail))
                    };
                    let args = &["grid", "px", "py", "extrapolate", "out"];
                    return compare(core, status, &out, args, px.is_finite());
                }
                assert_eq!(item, "bicubic", "unknown item");
                let mut slopes = vec![<$t>::default(); 3 * nx * ny];
                let mut cslopes = slopes.clone();
                let mut work = vec![<$t>::default(); 3 * nx.max(ny)];
                let mut cwork = work.clone();
                let core = bicubic::bicubic_slopes(&x, &y, &z, &mut work, &mut slopes);
                // SAFETY: grid arrays are live; cwork/cslopes are disjoint with the documented lengths.
                let status = unsafe {
                    with_detail!(
                        detail,
                        $bs(&grid, cwork.as_mut_ptr(), cslopes.as_mut_ptr(), detail,)
                    )
                };
                let args = &["grid", "work", "slopes"];
                let (error, mut differences) =
                    compare(core.map(|()| slopes.clone()), status, &cslopes, args, true)?;
                if error || status.code != 0 {
                    return Ok((error, differences));
                }
                let core = bicubic::bicubic(&x, &y, &z, &slopes, [px, py], ext).map(|v| v.to_vec());
                // SAFETY: grid and C-computed slopes are live; out has three writable elements.
                let status = unsafe {
                    with_detail!(
                        detail,
                        $bc(
                            &grid,
                            cslopes.as_ptr(),
                            px,
                            py,
                            code,
                            out.as_mut_ptr(),
                            detail,
                        )
                    )
                };
                let args = &["grid", "slopes", "px", "py", "extrapolate", "out"];
                let (error, diff) = compare(core, status, &out, args, px.is_finite())?;
                differences.extend(diff);
                Ok((error, differences))
            }

            #[test]
            fn grid2d() -> TestResult<()> {
                let text = include_str!(concat!("../../tests/fixtures/", $grids));
                // replay() demands a replayed row of every item that is present.
                for item in ["bilinear\t", "bicubic\t"] {
                    assert!(text.lines().any(|l| l.starts_with(item)), "no {item}");
                }
                replay($grids, text, run_grid)
            }

            fn run_batch(
                rows: &[Row<'_>],
                item: &str,
                rule: &str,
            ) -> TestResult<Option<(bool, Vec<String>)>> {
                let first = rows.first().ok_or("empty batch group")?;
                let same = ["x", "y", "extra"]
                    .iter()
                    .all(|&c| rows.iter().all(|r| r.get(c) == first.get(c)));
                let x = first.list::<$t>("x")?;
                let y = first.list::<$t>("y")?;
                let extra = first.list::<$t>("extra")?;
                let cubic = item == "hermite";
                let n = x.len();
                if !same || y.len() != n || (cubic && extra.len() != n) {
                    return Ok(None);
                }
                let ext = if rule == "error" {
                    Extrapolate::Error
                } else {
                    Extrapolate::EndPiece
                };
                let mut t: Vec<$t> = rows
                    .iter()
                    .map(|r| r.number::<$t>("t"))
                    .collect::<TestResult<Vec<_>>>()?
                    .into_iter()
                    .filter(|t| t.is_finite())
                    .collect();
                t.sort_by(<$t>::total_cmp);
                let mut out = vec![<$t>::from_f64(99.0); t.len()];
                let core = if cubic {
                    let Ok(c) = PiecewiseCubic::new(&x, &y, &extra, ext) else {
                        return Ok(None);
                    };
                    batch::cubic_values_sorted(&c, &t, &mut out)
                } else {
                    let Ok(c) = Linear::new(&x, &y, ext) else {
                        return Ok(None);
                    };
                    batch::linear_values_sorted(&c, &t, &mut out)
                };
                let curve = RmInterpCurve {
                    x: x.as_ptr(),
                    y: y.as_ptr(),
                    d: if cubic {
                        extra.as_ptr()
                    } else {
                        core::ptr::null()
                    },
                    n,
                    extrapolate: i32::from(rule != "error"),
                };
                let call = if cubic { $cv } else { $lv };
                let mut cout = vec![<$t>::from_f64(99.0); t.len()];
                // SAFETY: curve arrays and t are live; cout has t.len() disjoint writable elements.
                let status = unsafe {
                    with_detail!(
                        detail,
                        call(&curve, t.as_ptr(), t.len(), cout.as_mut_ptr(), detail,)
                    )
                };
                let args = &["curve", "t", "m", "out"];
                let (error, mut differences) =
                    compare(core.map(|()| out.clone()), status, &cout, args, true)?;
                // After an error, the values before the bad point (and the rest) also agree.
                if out
                    .iter()
                    .map(|v| v.to_bits())
                    .ne(cout.iter().map(|v| v.to_bits()))
                {
                    differences.push(format!("values {cout:?} != {out:?}"));
                }
                Ok(Some((error, differences)))
            }

            #[test]
            fn sorted_batch() -> TestResult<()> {
                let start = std::time::Instant::now();
                let text = include_str!(concat!("../../tests/fixtures/", $points));
                let columns: Vec<_> = text
                    .lines()
                    .find(|l| !l.starts_with('#'))
                    .ok_or("missing columns")?
                    .split('\t')
                    .collect();
                let mut counts = BTreeMap::<(&str, &str), usize>::new();
                let mut errors = 0;
                let mut failed = Vec::new();
                for ((item, case, rule), cells) in batch_groups(text)? {
                    let rows: Vec<_> = cells
                        .into_iter()
                        .map(|cells| Row {
                            columns: &columns,
                            cells,
                        })
                        .collect();
                    let Some((error, differences)) = run_batch(&rows, item, rule)? else {
                        continue;
                    };
                    failed.extend(
                        differences
                            .into_iter()
                            .map(|d| format!("{item}: {case}: {rule}: {d}")),
                    );
                    *counts.entry((item, rule)).or_default() += 1;
                    errors += usize::from(error);
                }
                writeln!(
                    std::io::stdout(),
                    "{} batch groups={counts:?} errors={errors} seconds={:.6}",
                    $points,
                    start.elapsed().as_secs_f64()
                )?;
                for item in ["linear", "hermite"] {
                    for rule in ["end", "error"] {
                        assert!(
                            counts.contains_key(&(item, rule)),
                            "{}: no {item} {rule} group",
                            $points
                        );
                    }
                }
                assert!(failed.is_empty(), "{}", failed.join("\n"));
                Ok(())
            }

            #[test]
            fn fresh_vectors() -> TestResult<()> {
                let precision = if <$t>::MANTISSA_DIGITS == 24 {
                    "f32"
                } else {
                    "f64"
                };
                let (curves, grids) = fresh_text(precision)?;
                replay("fresh curves", &curves, run)?;
                replay("fresh grids", &grids, run_grid)
            }

            #[test]
            fn slopes() -> TestResult<()> {
                replay(
                    $slopes,
                    include_str!(concat!("../../tests/fixtures/", $slopes)),
                    run,
                )
            }
            #[test]
            fn points() -> TestResult<()> {
                replay(
                    $points,
                    include_str!(concat!("../../tests/fixtures/", $points)),
                    run,
                )
            }
            #[test]
            fn integrals() -> TestResult<()> {
                replay(
                    $integrals,
                    include_str!(concat!("../../tests/fixtures/", $integrals)),
                    run,
                )
            }
        }
    };
}

precision!(
    double,
    f64,
    rm_interp_cubic_spline_slopes,
    rm_interp_periodic_spline_slopes,
    rm_interp_pchip_slopes,
    rm_interp_akima_slopes,
    rm_interp_makima_slopes,
    rm_interp_linear_eval,
    rm_interp_linear_integral,
    rm_interp_cubic_eval,
    rm_interp_cubic_integral,
    "slopes.tsv",
    "points.tsv",
    "integrals.tsv",
    rm_interp_bilinear,
    rm_interp_bicubic_slopes,
    rm_interp_bicubic,
    rm_interp_linear_values_sorted,
    rm_interp_cubic_values_sorted,
    "grid2d.tsv"
);
precision!(
    single,
    f32,
    rm_interp_cubic_spline_slopes_f32,
    rm_interp_periodic_spline_slopes_f32,
    rm_interp_pchip_slopes_f32,
    rm_interp_akima_slopes_f32,
    rm_interp_makima_slopes_f32,
    rm_interp_linear_eval_f32,
    rm_interp_linear_integral_f32,
    rm_interp_cubic_eval_f32,
    rm_interp_cubic_integral_f32,
    "slopes_f32.tsv",
    "points_f32.tsv",
    "integrals_f32.tsv",
    rm_interp_bilinear_f32,
    rm_interp_bicubic_slopes_f32,
    rm_interp_bicubic_f32,
    rm_interp_linear_values_sorted_f32,
    rm_interp_cubic_values_sorted_f32,
    "grid2d_f32.tsv"
);
