//! Independent fresh-point replay and release edge verification.
mod common;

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

    fn bound<T: Float>(row: &common::Row, scale: f64) -> f64 {
        row.num("k") * T::EPSILON.to_f64() * scale
    }

    fn end_of<T: Float>(item: &str, e: &[T]) -> EndCondition<T> {
        match item {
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
        }
    }

    fn node_slopes<T: Float>(item: &str, x: &[T], y: &[T], e: &[T]) -> Vec<T> {
        let mut d = vec![T::ZERO; x.len()];
        let mut work = vec![T::ZERO; 2 * x.len() + 4];
        match item {
            "pchip" => pchip_slopes(x, y, &mut d),
            "akima" => akima_slopes(x, y, &mut d),
            "makima" => makima_slopes(x, y, &mut d),
            "spline_periodic" => periodic_spline_slopes(x, y, &mut work, &mut d),
            _ => cubic_spline_slopes(x, y, end_of(item, e), &mut work, &mut d),
        }
        .unwrap();
        d
    }

    fn reflect_end<T: Float>(item: &str, e: &[T]) -> Vec<T> {
        match item {
            "spline_clamped" => vec![-e[1], -e[0]],
            "spline_second" => vec![e[1], e[0]],
            _ => e.to_vec(),
        }
    }

    fn tensor_slopes<T: Float>(x: &[T], y: &[T], z: &[T]) -> Vec<T> {
        let mut s = vec![T::ZERO; 3 * z.len()];
        let mut w = vec![T::ZERO; 3 * x.len().max(y.len())];
        bicubic_slopes(x, y, z, &mut w, &mut s).unwrap();
        s
    }

    fn rows(kind: &str) -> Vec<common::Row> {
        let all = common::read_rows("../sverif/generated/slope_props.tsv");
        let rows: Vec<_> = all.into_iter().filter(|r| r.get("kind") == kind).collect();
        assert!(!rows.is_empty(), "no {kind} rows");
        rows
    }

    fn extra_of<T: Float>(row: &common::Row) -> Vec<T> {
        cast(&row.list("extra"))
    }

    // Given fresh 2-, 3-point and longer grids, when node slopes are replayed, then every
    // applicable family matches route S; periodic needs three points.
    fn node_slope_rows<T: Float>() {
        let mut families = std::collections::BTreeSet::new();
        let mut sizes = std::collections::BTreeSet::new();
        for row in rows("slopes") {
            let (x, y) = (cast::<T>(&row.list("x")), cast::<T>(&row.list("y")));
            let item = row.get("item");
            let got = node_slopes(item, &x, &y, &extra_of::<T>(&row));
            let limit = bound::<T>(&row, row.num("scale"));
            for (g, e) in got.iter().zip(row.list("expect")) {
                assert!(
                    (g.to_f64() - e).abs() <= limit,
                    "{item} {row:?}: {g:?} vs {e}"
                );
            }
            families.insert(item.to_string());
            sizes.insert(x.len());
        }
        assert_eq!(families.len(), 8);
        assert!(sizes.contains(&2) && sizes.contains(&3));
        for n in [2_usize, 3] {
            let x: Vec<T> = (0..n).map(|i| T::from_f64(i as f64)).collect();
            let r = periodic_spline_slopes(
                &x,
                &vec![T::ZERO; n],
                &mut [T::ZERO; 8],
                &mut vec![T::ZERO; n],
            );
            assert_eq!(r.is_err(), n < 3);
        }
    }

    #[test]
    fn node_slopes_match_independent_route_s() {
        node_slope_rows::<f64>();
        node_slope_rows::<f32>();
    }

    // Given tensor grids, when bicubic_slopes runs, then zx, zy and zxy at every node match,
    // and reflecting x flips the signs of zx and zxy.
    fn tensor_rows<T: Float>() {
        for row in rows("tensor") {
            let (x, y, z) = (
                cast::<T>(&row.list("x")),
                cast::<T>(&row.list("y")),
                cast::<T>(&row.list("z")),
            );
            let got = tensor_slopes(&x, &y, &z);
            let expect = row.list("expect");
            assert_eq!(got.len(), expect.len());
            let limit = bound::<T>(&row, row.num("scale"));
            for (i, (g, e)) in got.iter().zip(expect).enumerate() {
                assert!(
                    (g.to_f64() - e).abs() <= limit,
                    "{row:?} node {i}: {g:?} vs {e}"
                );
            }
            let (nx, ny) = (x.len(), y.len());
            let rx: Vec<T> = x.iter().rev().map(|&v| -v).collect();
            let mut rz = Vec::new();
            for i in (0..nx).rev() {
                rz.extend_from_slice(&z[i * ny..(i + 1) * ny]);
            }
            let r = tensor_slopes(&rx, &y, &rz);
            let n = nx * ny;
            for i in 0..nx {
                for j in 0..ny {
                    let (a, b) = (i * ny + j, (nx - 1 - i) * ny + j);
                    for (c, sign) in [-1.0, 1.0, -1.0].iter().enumerate() {
                        let want = sign * got[c * n + b].to_f64();
                        assert!(
                            (r[c * n + a].to_f64() - want).abs() <= limit,
                            "{row:?} reflect"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn tensor_node_slopes_and_reflection() {
        tensor_rows::<f64>();
        tensor_rows::<f32>();
    }

    // Given bounds inside a piece, when value differences and a three-point Gauss rule on the
    // derivative are compared, then both match the route S quadrature.
    fn quad_rows<T: Float>() {
        for row in rows("quad") {
            let (x, y) = (cast::<T>(&row.list("x")), cast::<T>(&row.list("y")));
            let d = node_slopes("spline_not_a_knot", &x, &y, &[]);
            let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
            let ab = row.list("pts");
            let (a, b) = (T::from_f64(ab[0]), T::from_f64(ab[1]));
            let expect = row.num("expect");
            let limit = bound::<T>(&row, row.num("scale"));
            let diff = curve.value(b).unwrap().to_f64() - curve.value(a).unwrap().to_f64();
            assert!(
                (diff - expect).abs() <= limit,
                "{row:?}: {diff} vs {expect}"
            );
            let (m, h) = (
                (a.to_f64() + b.to_f64()) / 2.0,
                (b.to_f64() - a.to_f64()) / 2.0,
            );
            let r = 0.6_f64.sqrt();
            let gauss: f64 = [(-r, 5.0 / 9.0), (0.0, 8.0 / 9.0), (r, 5.0 / 9.0)]
                .iter()
                .map(|(u, w)| w * curve.derivative(T::from_f64(m + u * h)).unwrap().to_f64())
                .sum::<f64>()
                * h;
            assert!(
                (gauss - expect).abs() <= 4.0 * limit,
                "{row:?}: {gauss} vs {expect}"
            );
        }
    }

    #[test]
    fn route_s_derivative_quadrature() {
        quad_rows::<f64>();
        quad_rows::<f32>();
    }

    // Given surface points, when bicubic is evaluated, then value and partials match the
    // central differences of route S, and the transposed surface swaps the gradient.
    fn gradient_rows<T: Float>() {
        for row in rows("grad") {
            let (x, y, z) = (
                cast::<T>(&row.list("x")),
                cast::<T>(&row.list("y")),
                cast::<T>(&row.list("z")),
            );
            let p = cast::<T>(&row.list("pts"));
            let s = tensor_slopes(&x, &y, &z);
            let got = bicubic(&x, &y, &z, &s, [p[0], p[1]], Extrapolate::Error).unwrap();
            let limit = bound::<T>(&row, row.num("scale"));
            for (g, e) in got.iter().zip(row.list("expect")) {
                assert!((g.to_f64() - e).abs() <= limit, "{row:?}: {g:?} vs {e}");
            }
            let (nx, ny) = (x.len(), y.len());
            let mut zt = Vec::new();
            for j in 0..ny {
                for i in 0..nx {
                    zt.push(z[i * ny + j]);
                }
            }
            let st = tensor_slopes(&y, &x, &zt);
            let t = bicubic(&y, &x, &zt, &st, [p[1], p[0]], Extrapolate::Error).unwrap();
            for (a, b) in [(t[0], got[0]), (t[1], got[2]), (t[2], got[1])] {
                assert!(
                    (a.to_f64() - b.to_f64()).abs() <= 2.0 * limit,
                    "{row:?} transpose"
                );
            }
        }
    }

    #[test]
    fn route_s_central_gradients_and_transpose() {
        gradient_rows::<f64>();
        gradient_rows::<f32>();
    }

    // Given reflected inputs, when slopes are recomputed, then they change sign and reverse.
    fn reflect_rows<T: Float>() {
        for row in rows("slopes") {
            let item = row.get("item");
            let (x, y) = (cast::<T>(&row.list("x")), cast::<T>(&row.list("y")));
            let e = extra_of::<T>(&row);
            let d = node_slopes(item, &x, &y, &e);
            let rx: Vec<T> = x.iter().rev().map(|&v| -v).collect();
            let ry: Vec<T> = y.iter().rev().copied().collect();
            let r = node_slopes(item, &rx, &ry, &reflect_end(item, &e));
            let limit = bound::<T>(&row, row.num("scale"));
            for (i, g) in r.iter().enumerate() {
                let want = -d[d.len() - 1 - i].to_f64();
                assert!((g.to_f64() - want).abs() <= limit, "{row:?} reflect {i}");
            }
        }
    }

    #[test]
    fn reflected_inputs_flip_slope_sign() {
        reflect_rows::<f64>();
        reflect_rows::<f32>();
    }

    fn adjacent<T: Float>(k: T) -> [T; 2] {
        let v = k.to_f64();
        // Step the magnitude bits; a negative knot has the steps reversed; zero steps to
        // the smallest subnormal of either sign.
        if v == 0.0 {
            let tiny = if T::MANTISSA_DIGITS == 53 {
                f64::from_bits(1)
            } else {
                f64::from(f32::from_bits(1))
            };
            return [T::from_f64(-tiny), T::from_f64(tiny)];
        }
        let (lo, hi) = if T::MANTISSA_DIGITS == 53 {
            let (a, b) = (v.to_bits() - 1, v.to_bits() + 1);
            (f64::from_bits(a), f64::from_bits(b))
        } else {
            let f = v as f32;
            let (a, b) = (f.to_bits() - 1, f.to_bits() + 1);
            (f64::from(f32::from_bits(a)), f64::from(f32::from_bits(b)))
        };
        if v > 0.0 {
            [T::from_f64(lo), T::from_f64(hi)]
        } else {
            [T::from_f64(hi), T::from_f64(lo)]
        }
    }

    // Given interior knots of all four end conditions, when the neighbouring representable
    // points are queried, then d1 and d2 agree within the oracle tolerance.
    fn c2_rows<T: Float>() {
        let mut seen = std::collections::BTreeSet::new();
        for row in rows("c2") {
            let item = row.get("item");
            let (x, y) = (cast::<T>(&row.list("x")), cast::<T>(&row.list("y")));
            let d = node_slopes(item, &x, &y, &extra_of::<T>(&row));
            let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
            let scales = row.list("expect");
            for &knot in &x[1..x.len() - 1] {
                let [lo, hi] = adjacent(knot);
                assert!(lo < knot && knot < hi);
                let (l, r) = (curve.eval(lo).unwrap(), curve.eval(hi).unwrap());
                for c in 1..3 {
                    let limit = bound::<T>(&row, scales[c - 1]);
                    assert!(
                        (l[c].to_f64() - r[c].to_f64()).abs() <= limit,
                        "{row:?} d{c}"
                    );
                }
            }
            seen.insert(item.to_string());
        }
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn c2_across_adjacent_representable_points() {
        c2_rows::<f64>();
        c2_rows::<f32>();
    }
}
