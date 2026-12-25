//! Independent fresh-point replay and release edge verification.
mod common;
mod tool_present;

use ricemath_interp as ri;

fn lm(name: &'static str, expected: usize, got: usize) -> Error {
    Error::LengthMismatch {
        name,
        expected,
        got,
    }
}
fn tf(name: &'static str, count: usize, needed: usize) -> Error {
    Error::TooFewPoints {
        name,
        count,
        needed,
    }
}
fn bs(name: &'static str, needed: usize, got: usize) -> Error {
    Error::BufferTooShort { name, needed, got }
}
fn nf(name: &'static str, index: usize) -> Error {
    Error::NotFinite { name, index }
}
fn ni(name: &'static str, index: usize) -> Error {
    Error::NotIncreasing { name, index }
}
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

/// Replay of `generated/slope_props.tsv`: independent node slopes, quadrature, gradients,
/// reflection, transposition and C2 checks, in both precisions.
mod slope_props {
    use super::*;
    use ricemath_interp::{
        EndCondition, akima::akima_slopes, akima::makima_slopes, bicubic::bicubic,
        bicubic::bicubic_slopes, pchip::pchip_slopes, periodic::periodic_spline_slopes,
        spline::cubic_spline_slopes,
    };

    fn cast<T: Float>(v: &[f64]) -> Vec<T> {
        v.iter().map(|&a| T::from_f64(a)).collect()
    }

    fn lim<T: Float>(row: &common::Row, scale: f64) -> f64 {
        row.num("k") * T::EPSILON.to_f64() * scale
    }

    fn near<T: Float>(g: T, e: f64, limit: f64, row: &common::Row, tag: &str) {
        assert!(
            (g.to_f64() - e).abs() <= limit,
            "{row:?} {tag}: {g:?} vs {e}"
        );
    }

    fn node_slopes<T: Float>(item: &str, x: &[T], y: &[T], e: &[T]) -> Vec<T> {
        let mut d = vec![T::ZERO; x.len()];
        let mut work = vec![T::ZERO; 2 * x.len() + 4];
        let end = match item {
            "spline_natural" => EndCondition::Natural,
            "spline_clamped" => EndCondition::Clamped {
                left: e[0],
                right: e[1],
            },
            "spline_second" => EndCondition::SecondDerivative {
                left: e[0],
                right: e[1],
            },
            _ => EndCondition::NotAKnot,
        };
        match item {
            "pchip" => pchip_slopes(x, y, &mut d),
            "akima" => akima_slopes(x, y, &mut d),
            "makima" => makima_slopes(x, y, &mut d),
            "spline_periodic" => periodic_spline_slopes(x, y, &mut work, &mut d),
            _ => cubic_spline_slopes(x, y, end, &mut work, &mut d),
        }
        .unwrap();
        d
    }

    fn tensor_slopes<T: Float>(x: &[T], y: &[T], z: &[T]) -> Vec<T> {
        let mut s = vec![T::ZERO; 3 * z.len()];
        let mut w = vec![T::ZERO; 3 * x.len().max(y.len())];
        bicubic_slopes(x, y, z, &mut w, &mut s).unwrap();
        s
    }

    type Case<T> = (common::Row, Vec<T>, Vec<T>, Vec<T>);

    /// Rows of one kind, each with its x, y and extra columns already cast.
    fn rows<T: Float>(kind: &str) -> Vec<Case<T>> {
        let all = common::read_rows("../sverif/generated/slope_props.tsv");
        let out: Vec<_> = all
            .into_iter()
            .filter(|r| r.get("kind") == kind)
            .map(|r| {
                (
                    cast(&r.list("x")),
                    cast(&r.list("y")),
                    cast(&r.list("extra")),
                    r,
                )
            })
            .map(|(x, y, e, r)| (r, x, y, e))
            .collect();
        assert!(!out.is_empty(), "no {kind} rows");
        out
    }

    fn both(f: fn(), g: fn()) {
        f();
        g();
    }

    // Given fresh 2-, 3-point and longer grids, when node slopes are replayed, then every
    // applicable family matches route S; periodic needs three points.
    fn node_slope_rows<T: Float>() {
        let (mut fam, mut sizes) = (
            std::collections::BTreeSet::new(),
            std::collections::BTreeSet::new(),
        );
        for (row, x, y, e) in rows::<T>("slopes") {
            let item = row.get("item");
            let limit = lim::<T>(&row, row.num("scale"));
            for (g, v) in node_slopes(item, &x, &y, &e).iter().zip(row.list("expect")) {
                near(*g, v, limit, &row, item);
            }
            fam.insert(item.to_string());
            sizes.insert(x.len());
        }
        assert_eq!(fam.len(), 8);
        assert!(sizes.contains(&2) && sizes.contains(&3));
        for n in [2_u32, 3] {
            let x: Vec<T> = (0_u32..n).map(T::from_u32).collect();
            let (y, mut d) = (vec![T::ZERO; n as usize], vec![T::ZERO; n as usize]);
            assert_eq!(
                periodic_spline_slopes(&x, &y, &mut [T::ZERO; 8], &mut d).is_err(),
                n < 3
            );
        }
    }

    #[test]
    fn node_slopes_match_independent_route_s() {
        both(node_slope_rows::<f64>, node_slope_rows::<f32>);
    }

    // Given tensor grids, when bicubic_slopes runs, then zx, zy and zxy at every node match,
    // and reflecting x flips the signs of zx and zxy.
    fn tensor_rows<T: Float>() {
        for (row, x, y, _) in rows::<T>("tensor") {
            let z = cast::<T>(&row.list("z"));
            let got = tensor_slopes(&x, &y, &z);
            let limit = lim::<T>(&row, row.num("scale"));
            assert_eq!(got.len(), row.list("expect").len());
            for (i, (g, e)) in got.iter().zip(row.list("expect")).enumerate() {
                near(*g, e, limit, &row, &format!("node {i}"));
            }
            let (nx, ny) = (x.len(), y.len());
            let rx: Vec<T> = x.iter().rev().map(|&v| -v).collect();
            let rz: Vec<T> = (0..nx)
                .rev()
                .flat_map(|i| z[i * ny..(i + 1) * ny].to_vec())
                .collect();
            let r = tensor_slopes(&rx, &y, &rz);
            for (i, j) in (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))) {
                for (c, sign) in [-1.0, 1.0, -1.0].iter().enumerate() {
                    let want = sign * got[c * nx * ny + (nx - 1 - i) * ny + j].to_f64();
                    near(r[c * nx * ny + i * ny + j], want, limit, &row, "reflect");
                }
            }
        }
    }

    #[test]
    fn tensor_node_slopes_and_reflection() {
        both(tensor_rows::<f64>, tensor_rows::<f32>);
    }

    // Given bounds inside a piece, when value differences and a three-point Gauss rule on the
    // derivative are compared, then both match the route S quadrature.
    fn quad_rows<T: Float>() {
        for (row, x, y, _) in rows::<T>("quad") {
            let d = node_slopes("spline_not_a_knot", &x, &y, &[]);
            let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
            let ab = row.list("pts");
            let (a, b) = (T::from_f64(ab[0]), T::from_f64(ab[1]));
            let (expect, limit) = (row.num("expect"), lim::<T>(&row, row.num("scale")));
            let diff = curve.value(b).unwrap().to_f64() - curve.value(a).unwrap().to_f64();
            near(T::from_f64(diff), expect, limit, &row, "value difference");
            let (m, h) = (
                f64::midpoint(a.to_f64(), b.to_f64()),
                (b.to_f64() - a.to_f64()) / 2.0,
            );
            let r = 0.6_f64.sqrt();
            let gauss: f64 = [(-r, 5.0 / 9.0), (0.0, 8.0 / 9.0), (r, 5.0 / 9.0)]
                .iter()
                .map(|(u, w)| w * curve.derivative(T::from_f64(m + u * h)).unwrap().to_f64())
                .sum::<f64>()
                * h;
            near(T::from_f64(gauss), expect, 4.0 * limit, &row, "gauss");
        }
    }

    #[test]
    fn route_s_derivative_quadrature() {
        both(quad_rows::<f64>, quad_rows::<f32>);
    }

    // Given surface points, when bicubic is evaluated, then value and partials match the
    // central differences of route S, and the transposed surface swaps the gradient.
    fn gradient_rows<T: Float>() {
        for (row, x, y, _) in rows::<T>("grad") {
            let (z, p) = (cast::<T>(&row.list("z")), cast::<T>(&row.list("pts")));
            let s = tensor_slopes(&x, &y, &z);
            let got = bicubic(&x, &y, &z, &s, [p[0], p[1]], Extrapolate::Error).unwrap();
            let limit = lim::<T>(&row, row.num("scale"));
            for (g, e) in got.iter().zip(row.list("expect")) {
                near(*g, e, limit, &row, "grad");
            }
            let (nx, ny) = (x.len(), y.len());
            let zt: Vec<T> = (0..nx * ny).map(|k| z[(k % nx) * ny + k / nx]).collect();
            let st = tensor_slopes(&y, &x, &zt);
            let t = bicubic(&y, &x, &zt, &st, [p[1], p[0]], Extrapolate::Error).unwrap();
            for (a, b) in [(t[0], got[0]), (t[1], got[2]), (t[2], got[1])] {
                near(a, b.to_f64(), 2.0 * limit, &row, "transpose");
            }
        }
    }

    #[test]
    fn route_s_central_gradients_and_transpose() {
        both(gradient_rows::<f64>, gradient_rows::<f32>);
    }

    // Given reflected inputs, when slopes are recomputed, then they change sign and reverse.
    fn reflect_rows<T: Float>() {
        for (row, x, y, e) in rows::<T>("slopes") {
            let item = row.get("item");
            let d = node_slopes(item, &x, &y, &e);
            let rx: Vec<T> = x.iter().rev().map(|&v| -v).collect();
            let ry: Vec<T> = y.iter().rev().copied().collect();
            let re = match item {
                "spline_clamped" => vec![-e[1], -e[0]],
                "spline_second" => vec![e[1], e[0]],
                _ => e.clone(),
            };
            let limit = lim::<T>(&row, row.num("scale"));
            for (i, g) in node_slopes(item, &rx, &ry, &re).iter().enumerate() {
                near(*g, -d[d.len() - 1 - i].to_f64(), limit, &row, "reflect");
            }
        }
    }

    #[test]
    fn reflected_inputs_flip_slope_sign() {
        both(reflect_rows::<f64>, reflect_rows::<f32>);
    }

    /// Neighbouring representable values below and above `k`; zero steps to the smallest
    /// subnormal of either sign. A binary32 value held in f64 steps by 2^29 in the f64 bits.
    fn adjacent<T: Float>(k: T) -> [T; 2] {
        let (v, wide) = (k.to_f64(), T::MANTISSA_DIGITS == 53);
        if v == 0.0 {
            let tiny = if wide {
                f64::from_bits(1)
            } else {
                f64::from(f32::from_bits(1))
            };
            return [T::from_f64(-tiny), T::from_f64(tiny)];
        }
        let step: u64 = if wide { 1 } else { 1 << 29 };
        let (lo, hi) = (
            f64::from_bits(v.to_bits() - step),
            f64::from_bits(v.to_bits() + step),
        );
        let pair = if v > 0.0 { [lo, hi] } else { [hi, lo] };
        pair.map(T::from_f64)
    }

    // Given interior knots of all four end conditions, when the neighbouring representable
    // points are queried, then d1 and d2 agree within the oracle tolerance.
    fn c2_rows<T: Float>() {
        let mut seen = std::collections::BTreeSet::new();
        for (row, x, y, e) in rows::<T>("c2") {
            let item = row.get("item");
            let d = node_slopes(item, &x, &y, &e);
            let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
            let scales = row.list("expect");
            for &knot in &x[1..x.len() - 1] {
                let [lo, hi] = adjacent(knot);
                assert!(lo < knot && knot < hi);
                let (l, r) = (curve.eval(lo).unwrap(), curve.eval(hi).unwrap());
                for c in 1..3 {
                    near(
                        l[c],
                        r[c].to_f64(),
                        lim::<T>(&row, scales[c - 1]),
                        &row,
                        "c2",
                    );
                }
            }
            seen.insert(item.to_string());
        }
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn c2_across_adjacent_representable_points() {
        both(c2_rows::<f64>, c2_rows::<f32>);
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
    assert_eq!(new(&x[..1], &y, &d), Some(tf("x", 1, 2)));
    assert_eq!(
        new(&v::<T>(&[0.0, 1.0, 1.0]), &y[..3], &d[..3]),
        Some(ni("x", 2))
    );
    assert_eq!(
        new(&v::<T>(&[0.0, 2.0, 1.0]), &y[..3], &d[..3]),
        Some(ni("x", 2))
    );
    assert_eq!(
        new(&[T::ZERO, nan, T::ONE], &y[..3], &d[..3]),
        Some(nf("x", 1))
    );
    assert_eq!(
        new(&[T::ZERO, T::ONE, inf], &y[..3], &d[..3]),
        Some(nf("x", 2))
    );
    assert_eq!(new(&x, &y[..3], &d), Some(lm("y", 4, 3)));
    assert_eq!(new(&x, &y, &d[..2]), Some(lm("d", 4, 2)));
}

fn edge_constructors_values<T: Float>() {
    let (x, y, d) = base::<T>();
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let new = |x: &[T], y: &[T], d: &[T]| PiecewiseCubic::new(x, y, d, Extrapolate::Error).err();
    let mut ybad = y.clone();
    ybad[2] = nan;
    assert_eq!(new(&x, &ybad, &d), Some(nf("y", 2)));
    let mut dbad = d.clone();
    dbad[3] = inf;
    assert_eq!(new(&x, &y, &dbad), Some(nf("d", 3)));
    // y error wins over d error.
    assert_eq!(new(&x, &y[..3], &d[..2]), Some(lm("y", 4, 3)));
    // grid error wins over y/d errors.
    assert_eq!(new(&x[..1], &y[..3], &d[..2]), Some(tf("x", 1, 2)));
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
            Err(lm("d", 4, 3))
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y, end, &mut w[..3], &mut o),
            Err(bs("work", 4, 3))
        );
        // d length wins over work length.
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y, end, &mut w[..3], &mut o[..3]),
            Err(lm("d", 4, 3))
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x[..1], &y, end, &mut w, &mut o),
            Err(tf("x", 1, 2))
        );
        assert_eq!(
            ri::cubic_spline_slopes(&x, &y[..3], end, &mut w, &mut o),
            Err(lm("y", 4, 3))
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
        Err(bs("work", 8, 7))
    );
    assert_eq!(
        ri::periodic_spline_slopes(&xp, &yp, &mut w, &mut o[..3]),
        Err(lm("d", 4, 3))
    );
    assert_eq!(
        ri::periodic_spline_slopes(&xp[..2], &yp[..2], &mut w, &mut o),
        Err(tf("x", 2, 3))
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
        assert_eq!(f(&x, &y, &mut short), Err(lm("d", 4, 3)));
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
        Err(lm("z", 6, 5))
    );
    assert_eq!(
        ri::bilinear(&gx[..1], &gy, &z, [T::ZERO; 2], Extrapolate::Error),
        Err(tf("x", 1, 2))
    );
    assert_eq!(
        ri::bilinear(&gx, &gy[..1], &z, [T::ZERO; 2], Extrapolate::Error),
        Err(tf("y", 1, 2))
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
        Err(lm("slopes", 18, 17))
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
        Err(lm("slopes", 18, 17))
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

/// Release text audit (D6.11) and obligation map check (D7.6). Reads only tracked files
/// listed by the git index and the machine name from the `hostname` command; no log is read.
mod audit {
    use std::path::Path;
    use std::process::Command;

    /// Kinds of forbidden names found in `text`. The patterns are split so that this file
    /// does not match itself. `machine` is the name of the build box, if known.
    pub(super) fn forbidden(text: &str, machine: Option<&str>) -> Vec<&'static str> {
        let mut kinds = Vec::new();
        let home = [
            ["/", "home/"].concat(),
            ["/", "Users/"].concat(),
            [":\\", "Users\\"].concat(),
        ];
        if home.iter().any(|p| text.contains(p.as_str())) {
            kinds.push("home-path");
        }
        let run = [["keeper", "-runs"].concat(), [".cache/", "sky"].concat()];
        if run.iter().any(|p| text.contains(p.as_str())) {
            kinds.push("run-path");
        }
        let dev = concat!("dev", "-0").as_bytes();
        let cycle = text.as_bytes().windows(dev.len() + 2).any(|w| {
            w.starts_with(dev)
                && w.get(dev.len()).is_some_and(u8::is_ascii_digit)
                && w.get(dev.len() + 1).is_some_and(u8::is_ascii_digit)
        });
        let task = ["task", "/"].concat();
        let topic = text.match_indices(task.as_str()).any(|(i, _)| {
            let word: String = text
                .get(i + task.len()..)
                .unwrap_or("")
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                .collect();
            word.contains('-') && word.len() > 8
        });
        if cycle || topic || text.contains(&["wip(", "demand-"].concat()) {
            kinds.push("branch");
        }
        if let Some(m) = machine.filter(|m| m.len() >= 4 && *m != "localhost") {
            let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
            let hit = text.match_indices(m).any(|(i, _)| {
                let before = text.get(..i).and_then(|s| s.chars().next_back());
                let after = text.get(i + m.len()..).and_then(|s| s.chars().next());
                !word(before) && !word(after)
            });
            if hit {
                kinds.push("machine");
            }
        }
        kinds
    }

    fn machine() -> Option<String> {
        let out = Command::new("hostname").output().ok()?;
        let name = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!name.is_empty()).then_some(name)
    }

    fn tracked(root: &Path) -> Vec<String> {
        let out = Command::new("git")
            .args(["ls-files", "-z"])
            .current_dir(root)
            .output()
            .expect("git ls-files runs");
        assert!(out.status.success(), "git ls-files failed");
        String::from_utf8(out.stdout)
            .expect("utf-8 paths")
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn detector_finds_each_kind_and_ignores_clean_text() {
        let m = Some("boxname");
        let cases = [
            (["see /", "home/someone/x"].concat(), "home-path"),
            (["C:\\", "Users\\a"].concat(), "home-path"),
            (["~/x/", "keeper", "-runs/r"].concat(), "run-path"),
            (["merged into ", "dev", "-001"].concat(), "branch"),
            (["branch task", "/interp-fix-r2-x"].concat(), "branch"),
            (["wip(", "demand-1234)"].concat(), "branch"),
            ("built on boxname today".to_string(), "machine"),
        ];
        for (text, kind) in &cases {
            assert!(
                forbidden(text, m).contains(kind),
                "{kind} not found in {text}"
            );
        }
        for clean in [
            "the task/row rule",
            "boxnames",
            "dev-0x",
            "/usr/lib",
            "a home/b",
        ] {
            assert!(forbidden(clean, m).is_empty(), "false hit in {clean}");
        }
    }

    #[test]
    fn tracked_text_names_no_machine_branch_or_home_path() {
        if !crate::tool_present::tool_present("git", "--version") {
            return;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let host = machine();
        let mut found = Vec::new();
        let mut scanned = 0;
        for path in tracked(root) {
            // Launcher-managed run notes are removed after each run; fixtures are numbers only.
            if path.starts_with("docs/worker-notes/") || path.starts_with("tests/fixtures/") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(root.join(&path)) else {
                continue;
            };
            scanned += 1;
            for kind in forbidden(&text, host.as_deref()) {
                found.push(format!("{path}: {kind}"));
            }
        }
        assert!(scanned > 100, "only {scanned} tracked text files scanned");
        assert!(found.is_empty(), "forbidden names: {found:?}");
    }

    #[test]
    fn every_spec_obligation_maps_to_an_existing_test() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).expect("report");
        let map: Vec<&str> = report
            .lines()
            .skip_while(|l| !l.starts_with("## Obligation map"))
            .filter(|l| l.starts_with("| `"))
            .collect();
        let mut specs: Vec<String> = std::fs::read_dir(root.join("spec"))
            .expect("spec dir")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter_map(|n| n.strip_suffix(".yaml").map(str::to_string))
            // The B-spline, smoothing and N-dimensional grid specs name their tests in their own
            // route table (tests/bspline.rs, tests/smoothing.rs, tests/ndgrid.rs, tests/scattered.rs).
            .filter(|n| {
                !std::fs::read_to_string(root.join("spec").join(format!("{n}.yaml"))).is_ok_and(
                    |t| {
                        t.contains("\nmodule: bspline\n")
                            || t.contains("\nmodule: smoothing\n")
                            || t.contains("\nmodule: ndgrid\n")
                            || t.contains("\nmodule: scattered\n")
                            || t.contains("\nmodule: aaa\n")
                            || t.contains("\nmodule: fd_weights\n")
                            || t.contains("\nmodule: uncertain\n")
                    },
                )
            })
            .collect();
        specs.sort();
        assert_eq!(specs.len(), 21);
        for spec in &specs {
            let row = map
                .iter()
                .find(|l| l.starts_with(&format!("| `{spec}` |")))
                .unwrap_or_else(|| panic!("no obligation row for {spec}"));
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            for cell in cells.iter().skip(2).take(2) {
                assert!(!cell.is_empty(), "{spec}: empty cell");
                for t in cell.split(", ") {
                    let t = t.trim_matches('`');
                    let (file, name) = t.split_once("::").expect("file::test");
                    let src = std::fs::read_to_string(root.join(file)).expect("test file");
                    assert!(src.contains(&format!("fn {name}(")), "{spec}: {t} missing");
                }
            }
        }
    }
}
