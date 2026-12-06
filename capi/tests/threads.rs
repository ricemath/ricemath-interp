//! Error codes travel across threads; concurrent calls match a sequential run.

use ricemath_interp_capi::*;
use std::sync::Barrier;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

/// One fixture call: grid vectors, values and the point (`z` is empty for a 1-D row).
struct Case {
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<f64>,
    point: [f64; 2],
    extrapolate: i32,
}

/// Codes, details and output bits of the calls of one row.
#[derive(Debug, Default, PartialEq)]
struct Seen {
    statuses: Vec<i32>,
    details: Vec<RmInterpErrorDetail>,
    bits: Vec<u64>,
}

impl Seen {
    fn note(&mut self, status: i32, detail: RmInterpErrorDetail) {
        self.statuses.push(status);
        self.details.push(detail);
    }
}

fn cases(text: &str, item: &str) -> TestResult<Vec<Case>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    let mut out = Vec::new();
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), columns.len(), "{line}");
        let get = |name: &str| {
            columns
                .iter()
                .position(|&c| c == name)
                .and_then(|i| cells.get(i).copied())
        };
        if get("item") != Some(item) {
            continue;
        }
        let list = |name: &str| -> TestResult<Vec<f64>> {
            Ok(match get(name) {
                None | Some("-") => Vec::new(),
                Some(v) => v
                    .split(',')
                    .map(str::parse::<f64>)
                    .collect::<Result<Vec<_>, _>>()?,
            })
        };
        let number = |name: &str| get(name).map_or(Ok(0.0), str::parse::<f64>);
        let (x, y, z) = (list("x")?, list("y")?, list("z")?);
        // The C ABI cannot express lengths that disagree.
        let expressible = if item == "pchip" {
            x.len() == y.len()
        } else {
            z.len() == x.len() * y.len()
        };
        if expressible {
            let point = if item == "pchip" {
                [number("t")?, 0.0]
            } else {
                [number("px")?, number("py")?]
            };
            let extrapolate = i32::from(get("ext") != Some("error"));
            out.push(Case {
                x,
                y,
                z,
                point,
                extrapolate,
            });
        }
    }
    assert!(!out.is_empty(), "no rows of {item}");
    Ok(out)
}

fn pchip(c: &Case) -> Seen {
    let n = c.x.len();
    let mut seen = Seen::default();
    let mut detail = fault_of(&ricemath_interp::Error::OutsideGrid, 7).detail();
    let mut d = vec![0.0; n];
    // SAFETY: x/y/d have n live aligned elements; d is exclusive writable storage.
    let status = unsafe {
        rm_interp_pchip_slopes(
            c.x.as_ptr(),
            c.y.as_ptr(),
            n,
            d.as_mut_ptr(),
            &raw mut detail,
        )
    };
    seen.note(status, detail);
    seen.bits.extend(d.iter().map(|v| v.to_bits()));
    if status == 0 {
        let curve = RmInterpCurve {
            x: c.x.as_ptr(),
            y: c.y.as_ptr(),
            d: d.as_ptr(),
            n,
            extrapolate: c.extrapolate,
        };
        let mut out = [0.0; 3];
        // SAFETY: descriptor arrays are live; out has three exclusive writable elements.
        let status = unsafe {
            rm_interp_cubic_eval(
                &raw const curve,
                *c.point.first().unwrap_or(&0.0),
                out.as_mut_ptr(),
                &raw mut detail,
            )
        };
        seen.note(status, detail);
        seen.bits.extend(out.map(f64::to_bits));
    }
    seen
}

fn bilinear(c: &Case) -> Seen {
    let grid = RmInterpGrid2 {
        x: c.x.as_ptr(),
        nx: c.x.len(),
        y: c.y.as_ptr(),
        ny: c.y.len(),
        z: c.z.as_ptr(),
    };
    let mut seen = Seen::default();
    let mut detail = fault_of(&ricemath_interp::Error::OutsideGrid, 7).detail();
    let mut out = [0.0; 3];
    let [px, py] = c.point;
    // SAFETY: grid arrays are live with the stated lengths; out has three writable elements.
    let status = unsafe {
        rm_interp_bilinear(
            &raw const grid,
            px,
            py,
            c.extrapolate,
            out.as_mut_ptr(),
            &raw mut detail,
        )
    };
    seen.note(status, detail);
    seen.bits.extend(out.map(f64::to_bits));
    seen
}

#[test]
fn four_threads_match_one_thread() -> TestResult<()> {
    type Call = fn(&Case) -> Seen;
    let mut work: Vec<(Call, Case)> = Vec::new();
    let points = include_str!("../../tests/fixtures/points.tsv");
    let grids = include_str!("../../tests/fixtures/grid2d.tsv");
    let calls: [(Call, Vec<Case>); 2] = [
        (pchip, cases(points, "pchip")?),
        (bilinear, cases(grids, "bilinear")?),
    ];
    for (call, rows) in calls {
        let errors = rows
            .iter()
            .filter(|c| call(c).statuses.iter().any(|&s| s != 0))
            .count();
        assert!(errors > 0 && errors < rows.len(), "need errors and values");
        println!("rows={} errors={errors}", rows.len());
        work.extend(rows.into_iter().map(|c| (call, c)));
    }
    let expected: Vec<Seen> = work.iter().map(|(call, c)| call(c)).collect();
    let barrier = Barrier::new(4);
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let (work, expected, barrier) = (&work, &expected, &barrier);
            scope.spawn(move || {
                barrier.wait();
                let start = thread * work.len() / 4;
                for step in 0..5 * work.len() {
                    let row = (start + step) % work.len();
                    let (call, c) = work.get(row).unwrap();
                    assert_eq!(
                        &call(c),
                        expected.get(row).unwrap(),
                        "thread {thread}, row {row}"
                    );
                }
            });
        }
    });
    Ok(())
}

#[rustfmt::skip]
#[test]
fn code_moves_between_threads() -> TestResult<()> {
    let code = std::thread::spawn(|| {
        // SAFETY: the two input values are live and readable.
        unsafe { rm_interp_check_grid([0., 0.].as_ptr(), 2, 2, core::ptr::null_mut()) }
    }).join().map_err(|_| "thread panicked")?;
    std::thread::spawn(move || {
        // SAFETY: the input value is live and readable.
        let other = unsafe { rm_interp_check_values([f64::NAN].as_ptr(), 1, core::ptr::null_mut()) };
        assert_eq!(other, 259); assert_eq!(rm_interp_error_kind(code), 2);
        // SAFETY: the name is a static NUL-terminated string.
        let name = unsafe { core::ffi::CStr::from_ptr(rm_interp_error_kind_name(code)) };
        assert_eq!(name, c"not_increasing"); assert_eq!((code >> 8) - 1, 0);
    }).join().map_err(|_| "thread panicked")?;
    Ok(())
}
