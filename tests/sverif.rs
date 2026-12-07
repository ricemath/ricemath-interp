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
