//! Independent fresh-point replay and release edge verification.
mod common;

use ricemath_interp as ri;
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

fn fresh_slopes<T: Float>(item: &str, c: &common::Input<T>) -> Vec<T> {
    let mut d = vec![T::ZERO; c.x.len()];
    let mut work = vec![T::ZERO; 2 * c.x.len()];
    match item {
        "linear" | "bilinear" | "bicubic" => (),
        "hermite" => d.clone_from(&c.extra),
        "pchip" => ricemath_interp::pchip::pchip_slopes(&c.x, &c.y, &mut d).unwrap(),
        "akima" => ricemath_interp::akima::akima_slopes(&c.x, &c.y, &mut d).unwrap(),
        "makima" => ricemath_interp::akima::makima_slopes(&c.x, &c.y, &mut d).unwrap(),
        "spline_periodic" => {
            ricemath_interp::periodic::periodic_spline_slopes(&c.x, &c.y, &mut work, &mut d)
                .unwrap();
        }
        _ => {
            use ricemath_interp::EndCondition;
            let end = match item {
                "spline_natural" => EndCondition::Natural,
                "spline_clamped" => EndCondition::Clamped {
                    left: c.extra[0],
                    right: c.extra[1],
                },
                "spline_second" => EndCondition::SecondDerivative {
                    left: c.extra[0],
                    right: c.extra[1],
                },
                _ => EndCondition::NotAKnot,
            };
            ricemath_interp::spline::cubic_spline_slopes(&c.x, &c.y, end, &mut work, &mut d)
                .unwrap();
        }
    }
    d
}

fn fresh_result<T: Float>(
    row: &common::Row,
    c: &common::Input<T>,
    d: Vec<T>,
) -> Result<Vec<T>, Error> {
    let item = row.get("item");
    match row.get("kind") {
        "slopes" => Ok(d),
        "grid2d" if item == "bilinear" => {
            ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext).map(Vec::from)
        }
        "grid2d" => {
            let mut slopes = vec![T::ZERO; 3 * c.z.len()];
            ricemath_interp::bicubic::bicubic_slopes(
                &c.x,
                &c.y,
                &c.z,
                &mut vec![T::ZERO; 3 * c.x.len().max(c.y.len())],
                &mut slopes,
            )
            .unwrap();
            ricemath_interp::bicubic::bicubic(&c.x, &c.y, &c.z, &slopes, c.p, c.ext).map(Vec::from)
        }
        kind => {
            if item == "linear" {
                let curve = Linear::new(&c.x, &c.y, c.ext).unwrap();
                if kind == "integrals" {
                    curve.integral(c.a, c.b).map(|v| vec![v])
                } else {
                    let mut out = [T::ZERO];
                    let batch = ricemath_interp::linear_values_sorted(&curve, &[c.t], &mut out);
                    let result = curve.eval(c.t);
                    assert_eq!(batch, result.map(|_| ()));
                    if let Ok([v, _]) = result {
                        assert_eq!(out[0], v);
                    }
                    result.map(Vec::from)
                }
            } else {
                let curve = PiecewiseCubic::new(&c.x, &c.y, &d, c.ext).unwrap();
                if kind == "integrals" {
                    curve.integral(c.a, c.b).map(|v| vec![v])
                } else {
                    curve.eval(c.t).map(Vec::from)
                }
            }
        }
    }
}

fn fresh<T: Float>(precision: &str) {
    let rows = common::read_rows("../sverif/generated/fresh_points.tsv");
    for mut row in rows.into_iter().filter(|r| r.get("type") == precision) {
        row.cells.retain(|_, value| value != "-");
        row.cells
            .entry("error".into())
            .or_insert_with(|| "-".into());
        row.cells
            .entry("extra".into())
            .or_insert_with(|| "-".into());
        let c = common::input::<T>(&row, 1.0, 1.0);
        let item = row.get("item");
        let d = fresh_slopes(item, &c);
        let got = fresh_result(&row, &c, d);
        if let Some(error) = row.error() {
            assert_eq!(common::code(&got.unwrap_err()), error);
            continue;
        }
        let got = got.unwrap();
        let columns: Vec<_> = match row.get("kind") {
            "slopes" => row
                .list("slopes")
                .into_iter()
                .map(|v| (v, row.num("scale")))
                .collect(),
            "integrals" => vec![(row.num("integral"), row.num("scale"))],
            "grid2d" => [("value", "s0"), ("dx", "sx"), ("dy", "sy")]
                .iter()
                .map(|(v, s)| (row.num(v), row.num(s)))
                .collect(),
            _ => [("value", "s0"), ("d1", "s1"), ("d2", "s2")]
                .iter()
                .filter(|(v, _)| row.cells.contains_key(*v))
                .map(|(v, s)| (row.num(v), row.num(s)))
                .collect(),
        };
        assert_eq!(columns.len(), got.len());
        for (actual, (expected, scale)) in got.iter().zip(columns) {
            assert!(
                (actual.to_f64() - expected).abs() <= row.num("k") * T::EPSILON.to_f64() * scale,
                "{precision} {item} {row:?}: {actual:?} vs {expected}"
            );
        }
    }
}
#[test]
fn fresh_points_f64_and_f32() {
    fresh::<f64>("f64");
    fresh::<f32>("f32");
}

#[test]
fn all_error_variants_are_reachable() {
    let errors = [
        ricemath_interp::check_grid::<f64>("x", &[], 2).unwrap_err(),
        ricemath_interp::check_grid("x", &[0.0, 0.0], 2).unwrap_err(),
        ricemath_interp::check_grid("x", &[0.0, f64::NAN], 2).unwrap_err(),
        ricemath_interp::check_values("y", &[0.0], 2).unwrap_err(),
        ricemath_interp::cubic_spline_slopes(
            &[0.0, 1.0],
            &[0.0, 1.0],
            ricemath_interp::EndCondition::Natural,
            &mut [],
            &mut [0.0; 2],
        )
        .unwrap_err(),
        Linear::new(&[0.0, 1.0], &[0.0, 1.0], Extrapolate::Error)
            .unwrap()
            .value(f64::NAN)
            .unwrap_err(),
        Linear::new(&[0.0, 1.0], &[0.0, 1.0], Extrapolate::Error)
            .unwrap()
            .value(2.0)
            .unwrap_err(),
        Linear::new(&[0.0, 1.0], &[-f64::MAX, f64::MAX], Extrapolate::Error)
            .unwrap()
            .value(0.5)
            .unwrap_err(),
    ];
    let names: Vec<_> = errors.iter().map(common::code).collect();
    assert_eq!(
        names,
        [
            "TooFewPoints:x",
            "NotIncreasing:x:1",
            "NotFinite:x:1",
            "LengthMismatch:y",
            "BufferTooShort:work",
            "InvalidInput:t",
            "OutsideGrid",
            "OutOfRange:value"
        ]
    );
    assert_eq!(Extrapolate::default(), Extrapolate::Error);
    assert!(matches!(errors[6], Error::OutsideGrid));
}

#[test]
fn wide_cubic_interval() {
    let c =
        PiecewiseCubic::new(&[0.0, 1e200], &[0.0, 1.0], &[0.0, 0.0], Extrapolate::Error).unwrap();
    assert_eq!(c.value(5e199), Ok(0.5));
}

#[test]
fn integral_equal_and_reversed_bounds() {
    let (x, y) = ([0.0, 1.0, 2.5, 4.0], [1.0, -2.0, 0.5, 3.0]);
    let mut d = [0.0; 4];
    ricemath_interp::pchip_slopes(&x, &y, &mut d).unwrap();
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    for t in [0.0, 0.3, 1.0, 2.5, 4.0] {
        assert_eq!(c.integral(t, t), Ok(0.0));
    }
    let fwd = c.integral(0.3, 3.7).unwrap();
    assert_eq!(c.integral(3.7, 0.3), Ok(-fwd));
    let l = Linear::new(&x, &y, Extrapolate::Error).unwrap();
    assert_eq!(l.integral(1.7, 1.7), Ok(0.0));
    assert_eq!(
        l.integral(3.0, 0.5).unwrap(),
        -l.integral(0.5, 3.0).unwrap()
    );
}

fn neighboring_points<T: Float>(knots: &[T]) -> Vec<T> {
    let mut points = Vec::new();
    for &knot in knots {
        let value = knot.to_f64();
        // Fresh grids avoid zero; bracket each knot in the input precision.
        let step = T::EPSILON.to_f64() * value.abs();
        points.extend([
            T::from_f64(value - step),
            knot,
            knot,
            T::from_f64(value + step),
        ]);
    }
    points
}

// Given fresh O/S slope vectors, when queried at knots and neighboring points,
// then an independent linear scan agrees with interval lookup and chunked batches.
fn fresh_search_and_batch<T: Float>(precision: &str) {
    let rows = common::read_rows("../sverif/generated/fresh_points.tsv");
    let mut checked = 0;
    for mut row in rows
        .into_iter()
        .filter(|r| r.get("type") == precision && r.get("kind") == "slopes")
    {
        row.cells.retain(|_, value| value != "-");
        row.cells
            .entry("extra".into())
            .or_insert_with(|| "-".into());
        let c = common::input::<T>(&row, 1.0, 1.0);
        let d = fresh_slopes(row.get("item"), &c);
        edges::curve_properties(&row, &c, &d);
        let points = neighboring_points(&c.x);
        for ext in [Extrapolate::Error, Extrapolate::EndPiece] {
            let query: Vec<_> = points
                .iter()
                .copied()
                .filter(|p| {
                    ext == Extrapolate::EndPiece || (*p >= c.x[0] && *p <= c.x[c.x.len() - 1])
                })
                .collect();
            for &p in &query {
                let expected =
                    c.x.iter()
                        .take_while(|&&knot| knot <= p)
                        .count()
                        .saturating_sub(1)
                        .min(c.x.len() - 2);
                assert_eq!(ricemath_interp::grid::find_interval(&c.x, p), expected);
            }
            let cubic = PiecewiseCubic::new(&c.x, &c.y, &d, ext).unwrap();
            let linear = Linear::new(&c.x, &c.y, ext).unwrap();
            let mut full = vec![T::ZERO; query.len()];
            let mut chunks = full.clone();
            for is_cubic in [false, true] {
                let evaluate = |points: &[T], output: &mut [T]| {
                    if is_cubic {
                        ricemath_interp::batch::cubic_values_sorted(&cubic, points, output)
                    } else {
                        ricemath_interp::batch::linear_values_sorted(&linear, points, output)
                    }
                };
                evaluate(&query, &mut full).unwrap();
                evaluate(&[], &mut []).unwrap();
                for size in [1, 2, 3, 7] {
                    for (input, output) in query.chunks(size).zip(chunks.chunks_mut(size)) {
                        evaluate(input, output).unwrap();
                    }
                    for ((&point, whole), chunk) in query.iter().zip(&full).zip(&chunks) {
                        let scalar = if is_cubic {
                            cubic.value(point)
                        } else {
                            linear.value(point)
                        }
                        .unwrap();
                        assert_eq!(whole.to_f64().to_bits(), scalar.to_f64().to_bits());
                        assert_eq!(chunk.to_f64().to_bits(), scalar.to_f64().to_bits());
                        assert_eq!(
                            cubic.integral(point, point).unwrap().to_f64().to_bits(),
                            0.0_f64.to_bits()
                        );
                        assert_eq!(
                            linear.integral(point, point).unwrap().to_f64().to_bits(),
                            0.0_f64.to_bits()
                        );
                    }
                }
            }
        }
        checked += 1;
    }
    assert!(checked >= 48, "missing fresh slope methods: {checked}");
}

#[test]
fn fresh_search_and_chunked_batch_both_precisions() {
    fresh_search_and_batch::<f64>("f64");
    fresh_search_and_batch::<f32>("f32");
}

mod edges {
    use super::*;
    use ricemath_interp::{
        EndCondition::Natural,
        Error::{InvalidInput, NotFinite, NotIncreasing},
        Extrapolate::EndPiece,
        akima::{akima_slopes, makima_slopes},
        batch::{cubic_values_sorted, linear_values_sorted},
        bicubic::{bicubic, bicubic_slopes},
        bilinear::bilinear,
        periodic::periodic_spline_slopes,
        spline::cubic_spline_slopes,
    };
    fn length(name: &'static str, expected: usize, got: usize) -> Error {
        Error::LengthMismatch {
            name,
            expected,
            got,
        }
    }
    fn short(name: &'static str, needed: usize, got: usize) -> Error {
        Error::BufferTooShort { name, needed, got }
    }
    fn few(name: &'static str, count: usize, needed: usize) -> Error {
        Error::TooFewPoints {
            name,
            count,
            needed,
        }
    }

    fn solve<T: Float>(id: usize, x: &[T], y: &[T], w: &mut [T], d: &mut [T]) -> Result<(), Error> {
        match id {
            0 => cubic_spline_slopes(x, y, Natural, w, d),
            1 => periodic_spline_slopes(x, y, w, d),
            2 => ricemath_interp::pchip::pchip_slopes(x, y, d),
            3 => akima_slopes(x, y, d),
            _ => makima_slopes(x, y, d),
        }
    }

    fn slope_edges<T: Float>() {
        let (x, y) = ([T::ZERO, T::ONE, T::TWO, T::THREE], [T::ZERO; 4]);
        for method in 0..5 {
            let needed = if method == 1 { 3 } else { 2 };
            let need = match method {
                0 => 4,
                1 => 8,
                _ => 0,
            };
            let mut work = vec![T::ZERO; need];
            let mut d = [T::ZERO; 4];
            let check = |a: &[T], b: &[T], output: usize, scratch: usize, error| {
                assert_eq!(
                    solve(
                        method,
                        a,
                        b,
                        &mut vec![T::ZERO; scratch],
                        &mut vec![T::ZERO; output]
                    ),
                    Err(error)
                );
            };
            for count in 0..needed {
                check(&x[..count], &[], 0, 0, few("x", count, needed));
            }
            for index in [1, 3] {
                for value in [x[index - 1], -T::ONE] {
                    let mut bad = x;
                    bad[index] = value;
                    check(&bad, &[], 0, 0, NotIncreasing { name: "x", index });
                }
                for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut bad = x;
                    bad[index] = T::from_f64(value);
                    check(&bad, &[], 0, 0, NotFinite { name: "x", index });
                    let mut values = y;
                    values[index] = T::from_f64(value);
                    check(&x, &values, 0, 0, NotFinite { name: "y", index });
                }
            }
            check(&x, &y[..3], 0, 0, length("y", 4, 3));
            check(&x, &y, 3, 0, length("d", 4, 3));
            if need > 0 {
                check(&x, &y, 4, need - 1, short("work", need, need - 1));
            }
            solve(method, &x, &y, &mut work, &mut d).unwrap();
            assert_eq!(d, y);
        }
    }

    #[test]
    fn slope_error_fields_and_precedence_both_precisions() {
        slope_edges::<f64>();
        slope_edges::<f32>();
    }

    pub(super) fn curve_properties<T: Float>(row: &common::Row, c: &common::Input<T>, d: &[T]) {
        let shifted_x: Vec<_> = c.x.iter().map(|&v| v + T::from_f64(8.0)).collect();
        let shifted_y: Vec<_> = c.y.iter().map(|&v| v + T::from_f64(4.0)).collect();
        let reflected_x: Vec<_> = c.x.iter().rev().map(|&v| -v).collect();
        let reflected_y: Vec<_> = c.y.iter().rev().copied().collect();
        let reflected_d: Vec<_> = d.iter().rev().map(|&v| -v).collect();
        let base = PiecewiseCubic::new(&c.x, &c.y, d, Extrapolate::Error).unwrap();
        let linear = Linear::new(&c.x, &c.y, Extrapolate::Error).unwrap();
        let neighbors = neighboring_points(&[c.x[0], c.x[c.x.len() - 1]]);
        for p in [neighbors[0], neighbors[7]] {
            for result in [
                linear.value(p),
                base.value(p),
                linear.integral(p, c.x[0]),
                base.integral(c.x[0], p),
            ] {
                assert_eq!(result, Err(Error::OutsideGrid));
            }
        }
        let shifted = PiecewiseCubic::new(&shifted_x, &shifted_y, d, Extrapolate::Error).unwrap();
        let reflected =
            PiecewiseCubic::new(&reflected_x, &reflected_y, &reflected_d, Extrapolate::Error)
                .unwrap();
        let bound = row.num("k") * T::EPSILON.to_f64() * row.num("scale");
        let close = |actual: f64, expected: f64| {
            assert!((actual - expected).abs() <= bound, "{row:?}");
        };
        for i in 0..c.x.len() - 1 {
            let (a, b) = (c.x[i], c.x[i + 1]);
            let midpoint = (a + b) * T::HALF;
            let expected = base.eval(midpoint).unwrap();
            let translated = shifted.eval(midpoint + T::from_f64(8.0)).unwrap();
            let mirrored = reflected.eval(-midpoint).unwrap();
            for component in 0..3 {
                let offset = if component == 0 { 4.0 } else { 0.0 };
                let sign = if component == 1 { -1.0 } else { 1.0 };
                close(
                    translated[component].to_f64() - offset,
                    expected[component].to_f64(),
                );
                close(
                    mirrored[component].to_f64(),
                    sign * expected[component].to_f64(),
                );
            }
            // Simpson's rule integrates the quadratic derivative exactly.
            let quadrature = (b - a) / T::from_f64(6.0)
                * (base.eval(a).unwrap()[1]
                    + T::from_f64(4.0) * expected[1]
                    + base.eval(b).unwrap()[1]);
            close(quadrature.to_f64(), (c.y[i + 1] - c.y[i]).to_f64());
            if row.get("item").starts_with("spline_") && i > 0 {
                let near = neighboring_points(&[a]);
                let left = base.eval(near[0]).unwrap();
                let right = base.eval(near[3]).unwrap();
                for component in 1..3 {
                    close(left[component].to_f64(), right[component].to_f64());
                }
            }
        }
    }

    // Given nonfinite inputs, when evaluated, then the error names the input.
    #[test]
    fn evaluation_nonfinite_and_boundary_matrix() {
        let (x, y, d) = ([0.5, 1.5, 2.5], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
        for ext in [Extrapolate::Error, EndPiece] {
            let linear = Linear::new(&x, &y, ext).unwrap();
            let cubic = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
            for point in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                for error in [
                    linear.value(point).unwrap_err(),
                    cubic.value(point).unwrap_err(),
                    linear.eval(point).unwrap_err(),
                    cubic.eval(point).unwrap_err(),
                ] {
                    assert!(matches!(error, InvalidInput { name: "t", .. }));
                }
                for (a, b, name) in [(point, 1.0, "a"), (1.0, point, "b")] {
                    for error in [
                        linear.integral(a, b).unwrap_err(),
                        cubic.integral(a, b).unwrap_err(),
                    ] {
                        assert!(matches!(error, InvalidInput { name: field, .. } if field == name));
                    }
                }
                let mut out = [0.0];
                for error in [
                    linear_values_sorted(&linear, &[point], &mut out).unwrap_err(),
                    cubic_values_sorted(&cubic, &[point], &mut out).unwrap_err(),
                ] {
                    assert!(matches!(error, InvalidInput { name: "t", .. }));
                }
            }
        }
    }

    fn grid_calls(x: &[f64], y: &[f64], z: &[f64], expected: Error) {
        for result in [
            bilinear(x, y, z, [1.0; 2], Extrapolate::Error).map(|_| ()),
            bicubic(x, y, z, &[], [1.0; 2], Extrapolate::Error).map(|_| ()),
            bicubic_slopes(x, y, z, &mut [], &mut []),
        ] {
            assert_eq!(result, Err(expected));
        }
    }

    #[test]
    fn grid2d_error_fields_and_precedence() {
        let axis = [0.5, 1.5, 2.5];
        let z = [0.0; 9];
        let slopes = [0.0; 27];
        for count in 0..2 {
            grid_calls(&axis[..count], &[], &[], few("x", count, 2));
            grid_calls(&axis, &axis[..count], &[], few("y", count, 2));
        }
        grid_calls(&axis, &axis, &z[..8], length("z", 9, 8));
        let mut bad = z;
        bad[8] = f64::NAN;
        grid_calls(
            &axis,
            &axis,
            &bad,
            NotFinite {
                name: "z",
                index: 8,
            },
        );
        assert_eq!(
            bicubic(
                &axis,
                &axis,
                &z,
                &slopes[..26],
                [1.0; 2],
                Extrapolate::Error
            ),
            Err(length("slopes", 27, 26))
        );
        let mut out = slopes;
        assert_eq!(
            bicubic_slopes(&axis, &axis, &z, &mut [0.0; 8], &mut out),
            Err(short("work", 9, 8))
        );
        bicubic_slopes(&axis, &axis, &z, &mut [0.0; 9], &mut out).unwrap();
        for name in ["x", "y"] {
            for index in [1, 2] {
                for value in [axis[index - 1], f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut bad = axis;
                    bad[index] = value;
                    let (x, y) = if name == "x" {
                        (&bad, &axis)
                    } else {
                        (&axis, &bad)
                    };
                    let error = if value.is_finite() {
                        NotIncreasing { name, index }
                    } else {
                        NotFinite { name, index }
                    };
                    grid_calls(x, y, &[], error);
                }
            }
        }
    }
}

fn v<T: Float>(a: &[f64]) -> Vec<T> {
    a.iter().map(|&q| T::from_f64(q)).collect()
}

fn base<T: Float>() -> (Vec<T>, Vec<T>, Vec<T>) {
    (
        v(&[0.0, 1.0, 2.0, 3.0]),
        v(&[0.0, 1.0, 0.0, 1.0]),
        v(&[0.0; 4]),
    )
}

fn edge_constructors<T: Float>() {
    let (x, y, d) = base::<T>();
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let new = |x: &[T], y: &[T], d: &[T]| PiecewiseCubic::new(x, y, d, Extrapolate::Error).err();
    // Constructor variants, fields and precedence (grid, then y, then d).
    assert_eq!(
        new(&x[..1], &y, &d),
        Some(Error::TooFewPoints {
            name: "x",
            count: 1,
            needed: 2
        })
    );
    assert_eq!(
        new(&v::<T>(&[0.0, 1.0, 1.0]), &y[..3], &d[..3]),
        Some(Error::NotIncreasing {
            name: "x",
            index: 2
        })
    );
    assert_eq!(
        new(&v::<T>(&[0.0, 2.0, 1.0]), &y[..3], &d[..3]),
        Some(Error::NotIncreasing {
            name: "x",
            index: 2
        })
    );
    assert_eq!(
        new(&[T::ZERO, nan, T::ONE], &y[..3], &d[..3]),
        Some(Error::NotFinite {
            name: "x",
            index: 1
        })
    );
    assert_eq!(
        new(&[T::ZERO, T::ONE, inf], &y[..3], &d[..3]),
        Some(Error::NotFinite {
            name: "x",
            index: 2
        })
    );
    assert_eq!(
        new(&x, &y[..3], &d),
        Some(Error::LengthMismatch {
            name: "y",
            expected: 4,
            got: 3
        })
    );
    assert_eq!(
        new(&x, &y, &d[..2]),
        Some(Error::LengthMismatch {
            name: "d",
            expected: 4,
            got: 2
        })
    );
}

fn edge_constructors_values<T: Float>() {
    let (x, y, d) = base::<T>();
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let new = |x: &[T], y: &[T], d: &[T]| PiecewiseCubic::new(x, y, d, Extrapolate::Error).err();
    let mut ybad = y.clone();
    ybad[2] = nan;
    assert_eq!(
        new(&x, &ybad, &d),
        Some(Error::NotFinite {
            name: "y",
            index: 2
        })
    );
    let mut dbad = d.clone();
    dbad[3] = inf;
    assert_eq!(
        new(&x, &y, &dbad),
        Some(Error::NotFinite {
            name: "d",
            index: 3
        })
    );
    // y error wins over d error.
    assert_eq!(
        new(&x, &y[..3], &d[..2]),
        Some(Error::LengthMismatch {
            name: "y",
            expected: 4,
            got: 3
        })
    );
    // grid error wins over y/d errors.
    assert_eq!(
        new(&x[..1], &y[..3], &d[..2]),
        Some(Error::TooFewPoints {
            name: "x",
            count: 1,
            needed: 2
        })
    );
}

fn edge_end_conditions<T: Float>() {
    let (x, y, _d) = base::<T>();
    // End conditions: every variant, bad end values, buffers, precedence.
    let ends = [
        ri::EndCondition::NotAKnot,
        ri::EndCondition::Natural,
        ri::EndCondition::Clamped {
            left: T::ONE,
            right: T::ZERO,
        },
        ri::EndCondition::SecondDerivative {
            left: T::ONE,
            right: T::ZERO,
        },
    ];
    for end in ends {
        let mut w = vec![T::ZERO; 4];
        let mut o = vec![T::ZERO; 4];
        assert_eq!(ri::cubic_spline_slopes(&x, &y, end, &mut w, &mut o), Ok(()));
        assert!(o.iter().all(|q| q.is_finite()));
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y, end, &mut w, &mut o[..3]),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 4,
                got: 3
            })
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y, end, &mut w[..3], &mut o),
            Err(Error::BufferTooShort {
                name: "work",
                needed: 4,
                got: 3
            })
        );
        // d length wins over work length.
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y, end, &mut w[..3], &mut o[..3]),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 4,
                got: 3
            })
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x[..1], &y, end, &mut w, &mut o),
            Err(Error::TooFewPoints {
                name: "x",
                count: 1,
                needed: 2
            })
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y[..3], end, &mut w, &mut o),
            Err(Error::LengthMismatch {
                name: "y",
                expected: 4,
                got: 3
            })
        );
    }
}

fn edge_end_values<T: Float>() {
    let (x, y, _d) = base::<T>();
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    for bad in [nan, inf] {
        for end in [
            ri::EndCondition::Clamped {
                left: bad,
                right: T::ZERO,
            },
            ri::EndCondition::Clamped {
                left: T::ZERO,
                right: bad,
            },
            ri::EndCondition::SecondDerivative {
                left: bad,
                right: T::ZERO,
            },
            ri::EndCondition::SecondDerivative {
                left: T::ZERO,
                right: bad,
            },
        ] {
            let (mut w, mut o) = (vec![T::ZERO; 4], vec![T::ZERO; 4]);
            assert_eq!(
                ri::cubic_spline_slopes(&x, &y, end, &mut w, &mut o).map_err(|e| common::code(&e)),
                Err("InvalidInput:end".to_string())
            );
            // end value error wins over buffer errors.
            assert_eq!(
                ri::cubic_spline_slopes(&x, &y, end, &mut w[..1], &mut o[..1])
                    .map_err(|e| common::code(&e)),
                Err("InvalidInput:end".to_string())
            );
        }
    }
}

fn edge_periodic<T: Float>() {
    let (_x, _y, _d) = base::<T>();
    // Periodic: one-ulp mismatch, buffer 2n, d length.
    let xp = v::<T>(&[0.0, 1.0, 2.0, 3.0]);
    let mut yp = v::<T>(&[0.5, 1.0, 0.25, 0.5]);
    let (mut w, mut o) = (vec![T::ZERO; 8], vec![T::ZERO; 4]);
    assert_eq!(ri::periodic_spline_slopes(&xp, &yp, &mut w, &mut o), Ok(()));
    let ulp = T::from_f64(if size_of::<T>() == 4 {
        f64::from(f32::EPSILON) / 2.0
    } else {
        f64::EPSILON / 2.0
    });
    yp[3] += ulp;
    assert_ne!(yp[3], yp[0]);
    assert_eq!(
        ri::periodic_spline_slopes(&xp, &yp, &mut w, &mut o).map_err(|e| common::code(&e)),
        Err("InvalidInput:y".to_string())
    );
    yp[3] = yp[0];
    assert_eq!(
        ri::periodic_spline_slopes(&xp, &yp, &mut w[..7], &mut o),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 8,
            got: 7
        })
    );
    assert_eq!(
        ri::periodic_spline_slopes(&xp, &yp, &mut w, &mut o[..3]),
        Err(Error::LengthMismatch {
            name: "d",
            expected: 4,
            got: 3
        })
    );
    assert_eq!(
        ri::periodic_spline_slopes(&xp[..2], &yp[..2], &mut w, &mut o),
        Err(Error::TooFewPoints {
            name: "x",
            count: 2,
            needed: 3
        })
    );
}

fn edge_slope_outputs<T: Float>() {
    let (x, y, _d) = base::<T>();
    // Slope families: short output.
    let mut short = vec![T::ZERO; 3];
    for f in [
        ri::pchip_slopes::<T>,
        ri::akima_slopes::<T>,
        ri::makima_slopes::<T>,
    ] {
        assert!(matches!(
            f(&x, &y, &mut short),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 4,
                got: 3
            })
        ));
    }
}

fn edge_grid2d<T: Float>() {
    let nan = T::from_f64(f64::NAN);
    // Two-dimensional queries: both coordinates, error index of p, outside either axis.
    let (gx, gy) = (v::<T>(&[0.0, 1.0]), v::<T>(&[0.0, 1.0, 2.0]));
    let z = v::<T>(&[0.0, 1.0, 2.0, 1.0, 2.0, 3.0]);
    let q =
        |p: [T; 2]| ri::bilinear(&gx, &gy, &z, p, Extrapolate::Error).map_err(|e| common::code(&e));
    assert_eq!(
        q([T::from_f64(0.5), T::ONE]).map(|r| r[0]),
        Ok(T::from_f64(1.5))
    );
    assert_eq!(q([nan, T::ONE]), Err("InvalidInput:p".to_string()));
    assert_eq!(q([T::ONE, nan]), Err("InvalidInput:p".to_string()));
    assert_eq!(
        q([T::from_f64(1.5), T::ONE]),
        Err("OutsideGrid".to_string())
    );
    assert_eq!(
        q([T::ONE, T::from_f64(2.5)]),
        Err("OutsideGrid".to_string())
    );
    assert_eq!(
        q([T::from_f64(-0.5), T::from_f64(-1.0)]),
        Err("OutsideGrid".to_string())
    );
    assert_eq!(
        ri::bilinear(&gx, &gy, &z[..5], [T::ZERO; 2], Extrapolate::Error),
        Err(Error::LengthMismatch {
            name: "z",
            expected: 6,
            got: 5
        })
    );
    assert_eq!(
        ri::bilinear(&gx[..1], &gy, &z, [T::ZERO; 2], Extrapolate::Error),
        Err(Error::TooFewPoints {
            name: "x",
            count: 1,
            needed: 2
        })
    );
    assert_eq!(
        ri::bilinear(&gx, &gy[..1], &z, [T::ZERO; 2], Extrapolate::Error),
        Err(Error::TooFewPoints {
            name: "y",
            count: 1,
            needed: 2
        })
    );
    let r = ri::bilinear(
        &gx,
        &gy,
        &z,
        [T::from_f64(3.0), T::from_f64(-1.0)],
        Extrapolate::EndPiece,
    );
    assert!(r.is_ok());
}

fn edge_bicubic<T: Float>() {
    let (gx, gy) = (v::<T>(&[0.0, 1.0]), v::<T>(&[0.0, 1.0, 2.0]));
    let z = v::<T>(&[0.0, 1.0, 2.0, 1.0, 2.0, 3.0]);
    let s = v::<T>(&[0.0; 18]);
    assert_eq!(
        ri::bicubic(&gx, &gy, &z, &s[..17], [T::ZERO; 2], Extrapolate::Error),
        Err(Error::LengthMismatch {
            name: "slopes",
            expected: 18,
            got: 17
        })
    );
    assert_eq!(
        ri::bicubic(
            &gx,
            &gy,
            &z,
            &s,
            [T::ONE, T::from_f64(2.5)],
            Extrapolate::Error
        ),
        Err(Error::OutsideGrid)
    );
    let (mut w, mut o) = (vec![T::ZERO; 64], vec![T::ZERO; 17]);
    assert_eq!(
        ri::bicubic_slopes(&gx, &gy, &z, &mut w, &mut o),
        Err(Error::LengthMismatch {
            name: "slopes",
            expected: 18,
            got: 17
        })
    );
}

fn edge_matrix<T: Float>() {
    edge_constructors::<T>();
    edge_constructors_values::<T>();
    edge_end_conditions::<T>();
    edge_end_values::<T>();
    edge_periodic::<T>();
    edge_slope_outputs::<T>();
    edge_grid2d::<T>();
    edge_bicubic::<T>();
}

#[test]
fn edge_matrix_both_precisions() {
    edge_matrix::<f64>();
    edge_matrix::<f32>();
}

fn extreme_cases<T: Float>() {
    let big = T::from_f64(if size_of::<T>() == 4 { 3.0e38 } else { 1.7e308 });
    let x = [T::ZERO, T::ONE];
    // Value difference overflows the type: required OutOfRange.
    let yb = [-big, big];
    let l = Linear::new(&x, &yb, Extrapolate::Error).unwrap();
    assert_eq!(
        l.value(T::from_f64(0.5)),
        Err(Error::OutOfRange { name: "value" })
    );
    // Sign patterns: PCHIP slopes are zero at sign changes and at flat segments.
    let xs = v::<T>(&[0.0, 1.0, 2.0, 3.0, 4.0]);
    let ys = v::<T>(&[0.0, 1.0, 0.0, 0.0, 1.0]);
    let mut d = vec![T::ZERO; 5];
    ri::pchip_slopes(&xs, &ys, &mut d).unwrap();
    assert_eq!(d[1], T::ZERO);
    assert_eq!(d[2], T::ZERO);
    assert_eq!(d[3], T::ZERO);
    // Monotone data: all slopes non-negative; endpoint slopes are limited to 3x the secant.
    let ym = v::<T>(&[0.0, 0.01, 1.0, 1.01, 2.0]);
    ri::pchip_slopes(&xs, &ym, &mut d).unwrap();
    assert!(d.iter().all(|&q| q >= T::ZERO));
    assert!(d[0] <= T::from_f64(3.0 * 0.01) * T::from_f64(1.000_000_1));
    // Subnormal data stay finite in the slope families.
    let tiny = T::from_f64(if size_of::<T>() == 4 {
        1.0e-44
    } else {
        5.0e-320
    });
    let yt = [T::ZERO, tiny, T::ZERO, tiny, T::ZERO];
    for f in [
        ri::pchip_slopes::<T>,
        ri::akima_slopes::<T>,
        ri::makima_slopes::<T>,
    ] {
        let mut o = vec![T::ZERO; 5];
        if f(&xs, &yt, &mut o).is_ok() {
            assert!(o.iter().all(|q| q.is_finite()));
        }
    }
    // f32 range is smaller: a value finite in f64 is not representable in f32.
    assert_eq!(T::from_f64(1.0e200).is_finite(), size_of::<T>() == 8);
}

#[test]
fn extreme_cases_both_precisions() {
    extreme_cases::<f64>();
    extreme_cases::<f32>();
}

fn many_knots<T: Float>() {
    let n: u32 = 100_001;
    let len = n as usize;
    let x: Vec<T> = (0..n).map(|i| T::from_f64(f64::from(i))).collect();
    let y: Vec<T> = (0..n)
        .map(|i| T::from_f64(f64::from((i * 7) % 13)))
        .collect();
    let mut d = vec![T::ZERO; len];
    let mut w = vec![T::ZERO; 2 * len];
    assert_eq!(ri::pchip_slopes(&x, &y, &mut d), Ok(()));
    assert_eq!(ri::akima_slopes(&x, &y, &mut d), Ok(()));
    assert_eq!(ri::makima_slopes(&x, &y, &mut d), Ok(()));
    for end in [ri::EndCondition::NotAKnot, ri::EndCondition::Natural] {
        assert_eq!(ri::cubic_spline_slopes(&x, &y, end, &mut w, &mut d), Ok(()));
        assert!(d.iter().all(|q| q.is_finite()));
    }
    let mut yp = y.clone();
    yp[len - 1] = yp[0];
    assert_eq!(ri::periodic_spline_slopes(&x, &yp, &mut w, &mut d), Ok(()));
}

#[test]
fn more_than_100000_knots_all_slope_families() {
    many_knots::<f64>();
    many_knots::<f32>();
}
