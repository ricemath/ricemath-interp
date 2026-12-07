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
#[ignore = "SVERIF F1: wide finite cubic interval returns a wrong finite value"]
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

#[test]
fn cubic_batch_matches_scalar_bits() {
    let (x, y) = ([0.0, 1.0, 2.5, 4.0], [1.0, -2.0, 0.5, 3.0]);
    let mut d = [0.0; 4];
    ricemath_interp::pchip_slopes(&x, &y, &mut d).unwrap();
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let t = [0.0, 0.1, 1.0, 1.0 + f64::EPSILON, 2.4, 2.5, 3.9, 4.0];
    let mut out = [0.0; 8];
    ricemath_interp::cubic_values_sorted(&c, &t, &mut out).unwrap();
    for (o, p) in out.iter().zip(t) {
        assert_eq!(o.to_bits(), c.value(p).unwrap().to_bits());
    }
}

fn neighboring_points<T: Float>(knots: &[T]) -> Vec<T> {
    let mut points = Vec::new();
    for &knot in knots {
        let value = knot.to_f64();
        // Move by one representable value, including at powers of two where
        // subtracting epsilon*abs(knot) can skip the immediate predecessor.
        let (lower, upper) = if T::MANTISSA_DIGITS == 24 {
            let value = <f32 as Float>::from_f64(value);
            let bits = value.to_bits();
            let (lower, upper) = if value > 0.0 {
                (bits - 1, bits + 1)
            } else {
                (bits + 1, bits - 1)
            };
            (
                f64::from(f32::from_bits(lower)),
                f64::from(f32::from_bits(upper)),
            )
        } else {
            let bits = value.to_bits();
            let (lower, upper) = if value > 0.0 {
                (bits - 1, bits + 1)
            } else {
                (bits + 1, bits - 1)
            };
            (f64::from_bits(lower), f64::from_bits(upper))
        };
        points.extend([T::from_f64(lower), knot, knot, T::from_f64(upper)]);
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

// Given each slope method, when grid and buffer faults compete, then the
// complete first error (including lengths and index) follows the public contract.
fn slope_call<T: Float>(
    method: usize,
    x: &[T],
    y: &[T],
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error> {
    match method {
        0 => ricemath_interp::spline::cubic_spline_slopes(
            x,
            y,
            ricemath_interp::EndCondition::Natural,
            work,
            d,
        ),
        1 => ricemath_interp::periodic::periodic_spline_slopes(x, y, work, d),
        2 => ricemath_interp::pchip::pchip_slopes(x, y, d),
        3 => ricemath_interp::akima::akima_slopes(x, y, d),
        _ => ricemath_interp::akima::makima_slopes(x, y, d),
    }
}

fn slope_edges<T: Float>() {
    let x = [T::ZERO, T::ONE, T::TWO, T::THREE];
    let y = [T::ZERO; 4];
    for method in 0..5 {
        let needed = if method == 1 { 3 } else { 2 };
        for count in 0..needed {
            assert_eq!(
                slope_call(method, &x[..count], &[], &mut [], &mut []),
                Err(Error::TooFewPoints {
                    name: "x",
                    count,
                    needed
                })
            );
        }
        for index in [1, 3] {
            let mut bad = x;
            bad[index] = bad[index - 1];
            assert_eq!(
                slope_call(method, &bad, &[], &mut [], &mut []),
                Err(Error::NotIncreasing { name: "x", index })
            );
            bad[index] = -T::ONE;
            assert_eq!(
                slope_call(method, &bad, &[], &mut [], &mut []),
                Err(Error::NotIncreasing { name: "x", index })
            );
            for nonfinite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                bad[index] = T::from_f64(nonfinite);
                assert_eq!(
                    slope_call(method, &bad, &[], &mut [], &mut []),
                    Err(Error::NotFinite { name: "x", index })
                );
                let mut values = y;
                values[index] = T::from_f64(nonfinite);
                assert_eq!(
                    slope_call(method, &x, &values, &mut [], &mut []),
                    Err(Error::NotFinite { name: "y", index })
                );
            }
        }
        assert_eq!(
            slope_call(method, &x, &y[..3], &mut [], &mut []),
            Err(Error::LengthMismatch {
                name: "y",
                expected: 4,
                got: 3
            })
        );
        assert_eq!(
            slope_call(method, &x, &y, &mut [], &mut [T::ZERO; 3]),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 4,
                got: 3
            })
        );
        let need = match method {
            0 => 4,
            1 => 8,
            _ => 0,
        };
        let mut work = vec![T::ZERO; need];
        let mut d = [T::ZERO; 4];
        if need > 0 {
            assert_eq!(
                slope_call(method, &x, &y, &mut work[..need - 1], &mut d),
                Err(Error::BufferTooShort {
                    name: "work",
                    needed: need,
                    got: need - 1
                })
            );
        }
        slope_call(method, &x, &y, &mut work, &mut d).unwrap();
        assert_eq!(d, [T::ZERO; 4]);
    }
}

#[test]
fn slope_error_fields_and_precedence_both_precisions() {
    slope_edges::<f64>();
    slope_edges::<f32>();
}

// Given finite end data, when one endpoint becomes nonfinite or periodic
// values differ by one ulp, then validation identifies that input before buffers.
#[test]
fn end_condition_and_periodic_endpoint_errors() {
    use ricemath_interp::EndCondition;
    for nonfinite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (left, right) in [(nonfinite, 0.0), (0.0, nonfinite)] {
            for end in [
                EndCondition::Clamped { left, right },
                EndCondition::SecondDerivative { left, right },
            ] {
                assert!(matches!(
                    ricemath_interp::spline::cubic_spline_slopes(
                        &[0.0, 1.0],
                        &[0.0, 1.0],
                        end,
                        &mut [],
                        &mut []
                    ),
                    Err(Error::InvalidInput { name: "end", .. })
                ));
            }
        }
    }
    for endpoint in [
        f64::from_bits(1.0_f64.to_bits() - 1),
        f64::from_bits(1.0_f64.to_bits() + 1),
    ] {
        assert!(matches!(
            ricemath_interp::periodic::periodic_spline_slopes(
                &[0.0, 1.0, 2.0],
                &[1.0, 0.0, endpoint],
                &mut [],
                &mut []
            ),
            Err(Error::InvalidInput { name: "y", .. })
        ));
    }
}

// Given fresh slope vectors, when translated or reflected, then all value and
// derivative components obey the transformation within the existing row bound.
fn fresh_transformations<T: Float>(precision: &str) {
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
        let shifted_x: Vec<_> = c.x.iter().map(|&v| v + T::from_f64(8.0)).collect();
        let shifted_y: Vec<_> = c.y.iter().map(|&v| v + T::from_f64(4.0)).collect();
        let reflected_x: Vec<_> = c.x.iter().rev().map(|&v| -v).collect();
        let reflected_y: Vec<_> = c.y.iter().rev().copied().collect();
        let reflected_d: Vec<_> = d.iter().rev().map(|&v| -v).collect();
        let base = PiecewiseCubic::new(&c.x, &c.y, &d, Extrapolate::Error).unwrap();
        let shifted = PiecewiseCubic::new(&shifted_x, &shifted_y, &d, Extrapolate::Error).unwrap();
        let reflected =
            PiecewiseCubic::new(&reflected_x, &reflected_y, &reflected_d, Extrapolate::Error)
                .unwrap();
        let bound = row.num("k") * T::EPSILON.to_f64() * row.num("scale");
        for i in 0..c.x.len() - 1 {
            let a = c.x[i];
            let b = c.x[i + 1];
            let midpoint = (a + b) * T::HALF;
            let expected = base.eval(midpoint).unwrap();
            let translated = shifted.eval(midpoint + T::from_f64(8.0)).unwrap();
            let mirrored = reflected.eval(-midpoint).unwrap();
            for component in 0..3 {
                let offset = if component == 0 { 4.0 } else { 0.0 };
                let sign = if component == 1 { -1.0 } else { 1.0 };
                assert!(
                    (translated[component].to_f64() - offset - expected[component].to_f64()).abs()
                        <= bound,
                    "translation: {row:?}"
                );
                assert!(
                    (mirrored[component].to_f64() - sign * expected[component].to_f64()).abs()
                        <= bound,
                    "reflection: {row:?}"
                );
            }
            // Simpson's rule integrates the quadratic derivative exactly.
            let quadrature = (b - a) / T::from_f64(6.0)
                * (base.eval(a).unwrap()[1]
                    + T::from_f64(4.0) * expected[1]
                    + base.eval(b).unwrap()[1]);
            assert!(
                (quadrature - (c.y[i + 1] - c.y[i])).abs().to_f64() <= bound,
                "derivative integral: {row:?}"
            );
            if row.get("item").starts_with("spline_") && i > 0 {
                let near = neighboring_points(&[a]);
                let left = base.eval(near[0]).unwrap();
                let right = base.eval(near[3]).unwrap();
                for component in 1..3 {
                    assert!(
                        (left[component] - right[component]).abs().to_f64() <= bound,
                        "C2: {row:?}"
                    );
                }
            }
        }
        checked += 1;
    }
    assert!(checked >= 48, "missing fresh slope rows");
}

#[test]
fn fresh_translation_reflection_derivative_integral_and_c2() {
    fresh_transformations::<f64>("f64");
    fresh_transformations::<f32>("f32");
}

// Given two knots or three not-a-knot knots, when slopes are computed,
// then the secant line or interpolating quadratic is reproduced exactly.
#[test]
fn short_grid_line_and_parabola() {
    use ricemath_interp::EndCondition;
    for method in [0, 2, 3, 4] {
        let mut d = [0.0; 2];
        slope_call(method, &[-0.75, 1.25], &[0.5, 3.5], &mut [0.0; 2], &mut d).unwrap();
        assert_eq!(d, [1.5; 2]);
    }
    for end in [EndCondition::NotAKnot, EndCondition::Natural] {
        let mut d = [0.0; 2];
        ricemath_interp::spline::cubic_spline_slopes(
            &[-0.75, 1.25],
            &[0.5, 3.5],
            end,
            &mut [0.0; 2],
            &mut d,
        )
        .unwrap();
        assert_eq!(d, [1.5; 2]);
    }
    let x = [-0.75, 0.25, 1.25];
    let y = x.map(|v| v * v - 0.5 * v + 0.25);
    let mut d = [0.0; 3];
    ricemath_interp::spline::cubic_spline_slopes(
        &x,
        &y,
        EndCondition::NotAKnot,
        &mut [0.0; 3],
        &mut d,
    )
    .unwrap();
    assert_eq!(d, x.map(|v| 2.0 * v - 0.5));
    let mut periodic = [0.0; 3];
    ricemath_interp::periodic::periodic_spline_slopes(
        &x,
        &[1.0, 1.0, 1.0],
        &mut [0.0; 6],
        &mut periodic,
    )
    .unwrap();
    assert_eq!(periodic, [0.0; 3]);
}

// Given each outside rule, when query points or integral bounds are nonfinite,
// then both curve types report the input name before attempting arithmetic.
#[test]
fn evaluation_nonfinite_and_boundary_matrix() {
    let (x, y, d) = ([0.5, 1.5, 2.5], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    for ext in [Extrapolate::Error, Extrapolate::EndPiece] {
        let linear = Linear::new(&x, &y, ext).unwrap();
        let cubic = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
        for point in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for error in [
                linear.value(point).unwrap_err(),
                cubic.value(point).unwrap_err(),
                linear.eval(point).unwrap_err(),
                cubic.eval(point).unwrap_err(),
            ] {
                assert!(matches!(error, Error::InvalidInput { name: "t", .. }));
            }
            for (a, b, name) in [(point, 1.0, "a"), (1.0, point, "b")] {
                for error in [
                    linear.integral(a, b).unwrap_err(),
                    cubic.integral(a, b).unwrap_err(),
                ] {
                    assert!(
                        matches!(error, Error::InvalidInput { name: field, .. } if field == name)
                    );
                }
            }
            let mut out = [0.0];
            for error in [
                ricemath_interp::batch::linear_values_sorted(&linear, &[point], &mut out)
                    .unwrap_err(),
                ricemath_interp::batch::cubic_values_sorted(&cubic, &[point], &mut out)
                    .unwrap_err(),
            ] {
                assert!(matches!(error, Error::InvalidInput { name: "t", .. }));
            }
        }
    }
}

// Given either outside rule, when a query is an endpoint or its exterior
// neighbor, then endpoints pass and exterior queries follow that rule.
#[test]
fn evaluation_endpoint_and_exterior_matrix() {
    let (x, y, d) = ([0.5, 1.5, 2.5], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    for ext in [Extrapolate::Error, Extrapolate::EndPiece] {
        let linear = Linear::new(&x, &y, ext).unwrap();
        let cubic = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
        for knot in [x[0], x[2]] {
            assert!(linear.eval(knot).is_ok());
            assert!(cubic.eval(knot).is_ok());
        }
        let neighbors = neighboring_points(&[x[0], x[2]]);
        for point in [neighbors[0], neighbors[7]] {
            for result in [
                linear.value(point),
                cubic.value(point),
                linear.integral(point, 1.0),
                cubic.integral(1.0, point),
            ] {
                if ext == Extrapolate::Error {
                    assert_eq!(result, Err(Error::OutsideGrid));
                } else {
                    assert!(result.unwrap().is_finite());
                }
            }
        }
    }
}

// Given a nonsquare fresh grid, when its axes and row-major data transpose,
// then both interpolators preserve values and exchange gradient components.
fn transpose_grid<T: Float>() {
    use ricemath_interp::bicubic::{bicubic, bicubic_slopes};
    let x = [-1.25, -0.125, 0.75, 2.0].map(T::from_f64);
    let y = [-0.75, 0.25, 1.5].map(T::from_f64);
    let z: Vec<_> = x
        .iter()
        .flat_map(|&a| y.iter().map(move |&b| a * a + a * b + b * b * b))
        .collect();
    let transposed: Vec<_> = (0..y.len())
        .flat_map(|j| {
            (0..x.len()).map({
                let z = &z;
                move |i| z[i * y.len() + j]
            })
        })
        .collect();
    let mut d = vec![T::ZERO; 3 * z.len()];
    let mut dt = d.clone();
    bicubic_slopes(&x, &y, &z, &mut [T::ZERO; 12], &mut d).unwrap();
    bicubic_slopes(&y, &x, &transposed, &mut [T::ZERO; 12], &mut dt).unwrap();
    for p in [[-0.5, 0.5], [1.25, 1.0], [-1.5, 2.0]].map(|p| p.map(T::from_f64)) {
        for cubic in [false, true] {
            let evaluate = |swap: bool| {
                let (a, b, values, slopes, point) = if swap {
                    (&y[..], &x[..], &transposed, &dt, [p[1], p[0]])
                } else {
                    (&x[..], &y[..], &z, &d, p)
                };
                if cubic {
                    bicubic(a, b, values, slopes, point, Extrapolate::EndPiece)
                } else {
                    ricemath_interp::bilinear::bilinear(a, b, values, point, Extrapolate::EndPiece)
                }
                .unwrap()
            };
            let a = evaluate(false);
            let b = evaluate(true);
            for (v, w) in a.into_iter().zip([b[0], b[2], b[1]]) {
                assert!(
                    (v - w).abs() <= T::from_f64(64.0) * T::EPSILON * (T::ONE + v.abs() + w.abs())
                );
            }
        }
    }
}

#[test]
fn axis_transpose_both_precisions() {
    transpose_grid::<f64>();
    transpose_grid::<f32>();
}

// Given a grid exceeding 100000 knots, when every slope method runs,
// then it completes without stack recursion and reproduces constant data.
#[test]
fn large_grid_all_slope_methods() {
    let n = 100_003;
    let x: Vec<_> = (0..n).map(|i| f64::from(i) / 16.0).collect();
    let y = vec![0.0; x.len()];
    let mut d = y.clone();
    let mut work = vec![0.0; 2 * x.len()];
    for method in 0..5 {
        slope_call(method, &x, &y, &mut work, &mut d).unwrap();
        assert!(d.iter().all(|&v| v == 0.0));
    }
}

// Given conflicting 2-D grid, value and buffer faults, when either evaluator
// or slope builder runs, then the earliest fault includes its complete fields.
#[test]
fn grid2d_error_fields_and_precedence() {
    use ricemath_interp::bicubic::{bicubic, bicubic_slopes};
    use ricemath_interp::bilinear::bilinear;
    let axis = [0.5, 1.5, 2.5];
    let z = [0.0; 9];
    let slopes = [0.0; 27];
    let calls = |x: &[f64], y: &[f64], values: &[f64]| {
        [
            bilinear(x, y, values, [1.0, 1.0], Extrapolate::Error).map(|_| ()),
            bicubic(x, y, values, &[], [1.0, 1.0], Extrapolate::Error).map(|_| ()),
            bicubic_slopes(x, y, values, &mut [], &mut []),
        ]
    };
    for count in 0..2 {
        for result in calls(&axis[..count], &[], &[]) {
            assert_eq!(
                result,
                Err(Error::TooFewPoints {
                    name: "x",
                    count,
                    needed: 2
                })
            );
        }
        for result in calls(&axis, &axis[..count], &[]) {
            assert_eq!(
                result,
                Err(Error::TooFewPoints {
                    name: "y",
                    count,
                    needed: 2
                })
            );
        }
    }
    for result in calls(&axis, &axis, &z[..8]) {
        assert_eq!(
            result,
            Err(Error::LengthMismatch {
                name: "z",
                expected: 9,
                got: 8
            })
        );
    }
    let mut bad = z;
    bad[8] = f64::NAN;
    for result in calls(&axis, &axis, &bad) {
        assert_eq!(
            result,
            Err(Error::NotFinite {
                name: "z",
                index: 8
            })
        );
    }
    assert_eq!(
        bicubic(
            &axis,
            &axis,
            &z,
            &slopes[..26],
            [1.0, 1.0],
            Extrapolate::Error
        ),
        Err(Error::LengthMismatch {
            name: "slopes",
            expected: 27,
            got: 26
        })
    );
    let mut out = slopes;
    assert_eq!(
        bicubic_slopes(&axis, &axis, &z, &mut [0.0; 8], &mut out),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 9,
            got: 8
        })
    );
    bicubic_slopes(&axis, &axis, &z, &mut [0.0; 9], &mut out).unwrap();
    assert_eq!(out, slopes);
}

// Given nonfinite or unordered axis entries, when all 2-D operations run,
// then they report the first bad axis and index before invalid data buffers.
#[test]
fn grid2d_axis_error_fields() {
    use ricemath_interp::bicubic::{bicubic, bicubic_slopes};
    use ricemath_interp::bilinear::bilinear;
    let axis = [0.5, 1.5, 2.5];
    let calls = |x: &[f64], y: &[f64], values: &[f64]| {
        [
            bilinear(x, y, values, [1.0, 1.0], Extrapolate::Error).map(|_| ()),
            bicubic(x, y, values, &[], [1.0, 1.0], Extrapolate::Error).map(|_| ()),
            bicubic_slopes(x, y, values, &mut [], &mut []),
        ]
    };
    for name in ["x", "y"] {
        for index in [1, 2] {
            let mut bad = axis;
            bad[index] = bad[index - 1];
            let (x, y) = if name == "x" {
                (&bad, &axis)
            } else {
                (&axis, &bad)
            };
            for result in calls(x, y, &[]) {
                assert_eq!(result, Err(Error::NotIncreasing { name, index }));
            }
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                bad[index] = value;
                let (x, y) = if name == "x" {
                    (&bad, &axis)
                } else {
                    (&axis, &bad)
                };
                for result in calls(x, y, &[]) {
                    assert_eq!(result, Err(Error::NotFinite { name, index }));
                }
            }
        }
    }
}

// Given finite 2-D input data and either extrapolation rule, when either
// coordinate is nonfinite, then both evaluators identify p before arithmetic.
#[test]
fn grid2d_nonfinite_queries() {
    let axis = [0.0, 1.0];
    let z = [0.0; 4];
    let slopes = [0.0; 12];
    for ext in [Extrapolate::Error, Extrapolate::EndPiece] {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for point in [[value, 0.5], [0.5, value]] {
                for error in [
                    ricemath_interp::bilinear::bilinear(&axis, &axis, &z, point, ext).unwrap_err(),
                    ricemath_interp::bicubic::bicubic(&axis, &axis, &z, &slopes, point, ext)
                        .unwrap_err(),
                ] {
                    assert!(matches!(error, Error::InvalidInput { name: "p", .. }));
                }
            }
        }
    }
}
