//! Tests of the N-dimensional grid functions against `tests/ndgrid_data/ndgrid.tsv` (route O of
//! `tools/oracle/gen_ndgrid.py`: exact rational arithmetic) and the properties of the methods.
mod common;

use ricemath_interp::ndgrid::{
    Outside, linear_nd, linear_nd_grad, linear3, nearest_nd, tricubic, tricubic_slopes,
    tricubic_slopes_len,
};
use ricemath_interp::{Error, Extrapolate, Linear, bilinear};

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

struct Row {
    kind: String,
    axes: Vec<Vec<f64>>,
    z: Vec<f64>,
    p: Vec<f64>,
    expect: Vec<f64>,
}

fn rows() -> Vec<Row> {
    let path = format!(
        "{}/tests/ndgrid_data/ndgrid.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Row {
                kind: c[0].to_string(),
                axes: c[1].split('|').map(list).collect(),
                z: list(c[2]),
                p: list(c[3]),
                expect: list(c[4]),
            }
        })
        .collect()
}

fn scale(r: &Row) -> f64 {
    1.0 + r.z.iter().fold(0.0_f64, |m, v| m.max(v.abs())) * 16.0
}

fn close(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol,
        "{what}: got {got}, want {want}, tol {tol}"
    );
}

#[test]
fn given_exact_rational_rows_when_linear_nd_then_value_and_gradient_agree() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "linear") {
        let axes: Vec<&[f64]> = r.axes.iter().map(Vec::as_slice).collect();
        let mut g = vec![0.0; axes.len()];
        let v = linear_nd_grad(&axes, &r.z, &r.p, Outside::Error, &mut g).unwrap();
        let tol = 1e-13 * scale(r);
        close(v, r.expect[0], tol, "value");
        for k in 0..g.len() {
            close(g[k], r.expect[1 + k], tol * 8.0, "gradient");
        }
        close(
            linear_nd(&axes, &r.z, &r.p, Outside::Error).unwrap(),
            r.expect[0],
            tol,
            "value only",
        );
        count += 1;
    }
    assert!(count >= 10);
}

#[test]
fn given_exact_rational_rows_when_nearest_nd_then_value_is_the_knot_value() {
    for r in rows().iter().filter(|r| r.kind == "nearest") {
        let axes: Vec<&[f64]> = r.axes.iter().map(Vec::as_slice).collect();
        assert_eq!(
            nearest_nd(&axes, &r.z, &r.p, Outside::Error).unwrap(),
            r.expect[0]
        );
    }
}

#[test]
fn given_product_of_cubics_when_tricubic_then_value_and_gradient_are_exact_within_rounding() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "cubic3") {
        let (x, y, w) = (&r.axes[0], &r.axes[1], &r.axes[2]);
        let mut slopes = vec![0.0; tricubic_slopes_len(x.len(), y.len(), w.len())];
        let mut work = vec![0.0; 3 * 8];
        tricubic_slopes(x, y, w, &r.z, &mut work, &mut slopes).unwrap();
        let out = tricubic(
            x,
            y,
            w,
            &r.z,
            &slopes,
            [r.p[0], r.p[1], r.p[2]],
            Outside::Error,
        )
        .unwrap();
        let tol = 1e-11 * scale(r);
        for k in 0..4 {
            close(out[k], r.expect[k], tol, "tricubic");
        }
        count += 1;
    }
    assert_eq!(count, 4);
}

#[test]
fn given_two_axes_when_linear_nd_then_equals_bilinear_bit_for_bit() {
    let x = [0.0_f64, 0.5, 2.0, 2.25];
    let y = [-1.0, 0.25, 3.0];
    let z: Vec<f64> = (0..12).map(|i| f64::from(i * i % 7) - 2.5).collect();
    for p in [
        [0.1, -0.5],
        [1.3, 2.9],
        [2.25, 3.0],
        [0.0, -1.0],
        [2.0, 0.25],
    ] {
        let b = bilinear(&x, &y, &z, p, Extrapolate::Error).unwrap();
        let mut g = [0.0; 2];
        let v = linear_nd_grad(&[&x, &y], &z, &p, Outside::Error, &mut g).unwrap();
        assert_eq!([v, g[0], g[1]], b, "point {p:?}");
    }
}

#[test]
fn given_one_axis_when_linear_nd_then_equals_linear() {
    let x = [0.0_f64, 1.0, 3.0];
    let y = [2.0, 5.0, 4.0];
    let l = Linear::new(&x, &y, Extrapolate::Error).unwrap();
    assert_eq!(
        linear_nd(&[&x], &y, &[2.0], Outside::Error).unwrap(),
        l.value(2.0).unwrap()
    );
}

#[test]
fn given_linear_function_when_eight_axes_then_value_is_exact_within_rounding() {
    // Axis k has the knots 0 and k + 1; z = sum over k of (k + 1) * (coordinate k).
    let ends: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let axes_data: Vec<[f64; 2]> = ends.iter().map(|&e| [0.0, e]).collect();
    let axes: Vec<&[f64]> = axes_data.iter().map(|a| a.as_slice()).collect();
    let z: Vec<f64> = (0..256_usize)
        .map(|i| {
            ends.iter()
                .enumerate()
                .map(|(k, &e)| if (i >> (7 - k)) & 1 == 1 { e * e } else { 0.0 })
                .sum()
        })
        .collect();
    let p: Vec<f64> = ends.iter().map(|&e| e / 2.0).collect();
    let want: f64 = ends.iter().map(|&e| e * e / 2.0).sum();
    close(
        linear_nd(&axes, &z, &p, Outside::Error).unwrap(),
        want,
        1e-12,
        "8-D",
    );
}

#[test]
fn given_uneven_3d_grid_when_linear3_then_plane_is_reproduced_with_gradient() {
    let x = [0.0_f64, 0.25, 1.5];
    let y = [1.0, 2.0];
    let w = [-1.0, 0.0, 0.5, 4.0];
    let mut z = Vec::new();
    for &a in &x {
        for &b in &y {
            for &c in &w {
                z.push(1.0 + 2.0 * a - 3.0 * b + 0.5 * c);
            }
        }
    }
    let r = linear3(&x, &y, &w, &z, [0.9, 1.3, 0.1], Outside::Error).unwrap();
    close(r[0], 1.0 + 1.8 - 3.9 + 0.05, 1e-13, "value");
    assert_eq!(&r[1..], &[2.0, -3.0, 0.5]);
    let mut g = [0.0; 3];
    let v = linear_nd_grad(&[&x, &y, &w], &z, &[0.9, 1.3, 0.1], Outside::Error, &mut g).unwrap();
    assert_eq!([v, g[0], g[1], g[2]], r);
}

#[test]
fn given_point_outside_when_each_mode_then_error_edge_or_extension() {
    let x = [0.0_f64, 1.0];
    let z = [0.0, 1.0, 2.0, 5.0, 6.0, 7.0, 8.0, 9.0]; // 2 x 2 x 2
    let p = [2.0, 0.5, 0.5];
    assert_eq!(
        linear3(&x, &x, &x, &z, p, Outside::Error),
        Err(Error::OutsideGrid)
    );
    let edge = linear3(&x, &x, &x, &z, p, Outside::Edge).unwrap();
    let at_edge = linear3(&x, &x, &x, &z, [1.0, 0.5, 0.5], Outside::Error).unwrap();
    assert_eq!(edge[0], at_edge[0]);
    assert_eq!(edge[1], 0.0);
    assert_eq!(&edge[2..], &at_edge[2..]);
    let ext = linear3(&x, &x, &x, &z, p, Outside::Extend).unwrap();
    let inner = linear3(&x, &x, &x, &z, [0.0, 0.5, 0.5], Outside::Error).unwrap();
    close(
        ext[0],
        inner[0] + 2.0 * ext[1],
        1e-12,
        "extension is linear",
    );
    assert_eq!(
        nearest_nd(&[&x, &x, &x], &z, &p, Outside::Error),
        Err(Error::OutsideGrid)
    );
    assert_eq!(nearest_nd(&[&x, &x, &x], &z, &p, Outside::Edge), Ok(6.0));
    let a = [0.0_f64, 1.0, 2.0, 3.0];
    let zc = vec![1.0; 64];
    let mut s = vec![0.0; 448];
    tricubic_slopes(&a, &a, &a, &zc, &mut [0.0; 12], &mut s).unwrap();
    assert_eq!(
        tricubic(&a, &a, &a, &zc, &s, [4.0, 1.0, 1.0], Outside::Error),
        Err(Error::OutsideGrid)
    );
    assert_eq!(
        tricubic(&a, &a, &a, &zc, &s, [4.0, 1.0, 1.0], Outside::Edge).unwrap(),
        [1.0, 0.0, 0.0, 0.0]
    );
    assert_eq!(
        tricubic(&a, &a, &a, &zc, &s, [4.0, 1.0, 1.0], Outside::Extend).unwrap()[0],
        1.0
    );
}

#[test]
fn given_tie_when_nearest_nd_then_lower_knot() {
    let x = [0.0_f64, 1.0, 2.0];
    assert_eq!(
        nearest_nd(&[&x], &[10.0, 20.0, 30.0], &[0.5], Outside::Error),
        Ok(10.0)
    );
    assert_eq!(
        nearest_nd(&[&x], &[10.0, 20.0, 30.0], &[1.5], Outside::Error),
        Ok(20.0)
    );
    assert_eq!(
        nearest_nd(&[&x], &[10.0, 20.0, 30.0], &[1.51], Outside::Error),
        Ok(30.0)
    );
}

#[test]
fn given_f32_when_linear3_then_plane_is_reproduced() {
    let a = [0.0_f32, 1.0];
    let z = [0.0_f32, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];
    assert_eq!(
        linear3(&a, &a, &a, &z, [0.5, 0.5, 0.5], Outside::Error),
        Ok([3.0, 1.0, 2.0, 3.0])
    );
}

#[test]
fn given_invalid_arguments_when_called_then_each_gives_its_error() {
    let a = [0.0_f64, 1.0];
    let z8 = [0.0; 8];
    let z4 = [0.0; 4];
    // axes: none, more than 8, too few knots, not increasing, not finite
    assert!(matches!(
        linear_nd::<f64>(&[], &[], &[], Outside::Error),
        Err(Error::InvalidInput { name: "axes", .. })
    ));
    let nine = [&a[..]; 9];
    assert!(matches!(
        linear_nd(&nine, &[0.0; 512], &[0.5; 9], Outside::Error),
        Err(Error::InvalidInput { name: "axes", .. })
    ));
    assert!(matches!(
        linear_nd(&[&a, &[1.0][..]], &z4, &[0.5, 1.0], Outside::Error),
        Err(Error::TooFewPoints { .. })
    ));
    assert!(matches!(
        linear_nd(&[&a, &[1.0, 1.0][..]], &z4, &[0.5, 1.0], Outside::Error),
        Err(Error::NotIncreasing { .. })
    ));
    assert!(matches!(
        linear_nd(
            &[&a, &[0.0, f64::NAN][..]],
            &z4,
            &[0.5, 1.0],
            Outside::Error
        ),
        Err(Error::NotFinite { .. })
    ));
    // z: length and value
    assert!(matches!(
        linear_nd(&[&a, &a], &z8, &[0.5, 0.5], Outside::Error),
        Err(Error::LengthMismatch { name: "z", .. })
    ));
    assert!(matches!(
        linear_nd(
            &[&a, &a],
            &[0.0, 0.0, 0.0, f64::INFINITY],
            &[0.5, 0.5],
            Outside::Error
        ),
        Err(Error::NotFinite { name: "z", .. })
    ));
}

#[test]
fn given_invalid_point_or_gradient_when_called_then_each_gives_its_error() {
    let a = [0.0_f64, 1.0];
    let z4 = [0.0; 4];
    let z8 = [0.0; 8];
    // p: length, not finite
    assert!(matches!(
        linear_nd(&[&a, &a], &z4, &[0.5], Outside::Error),
        Err(Error::LengthMismatch { name: "p", .. })
    ));
    assert!(matches!(
        linear_nd(&[&a, &a], &z4, &[0.5, f64::NAN], Outside::Error),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        nearest_nd(&[&a, &a], &z4, &[0.5, f64::NAN], Outside::Error),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let mut g = [0.0; 3];
    assert!(matches!(
        linear_nd_grad(&[&a, &a], &z4, &[0.5, 0.5], Outside::Error, &mut g),
        Err(Error::LengthMismatch { name: "grad", .. })
    ));
}

#[test]
fn given_invalid_tricubic_arguments_when_called_then_each_gives_its_error() {
    let a = [0.0_f64, 1.0];
    let z8 = [0.0; 8];
    // tricubic: slopes length, work length
    let mut s = [0.0; 55];
    assert!(matches!(
        tricubic_slopes(&a, &a, &a, &z8, &mut [0.0; 6], &mut s),
        Err(Error::LengthMismatch { name: "slopes", .. })
    ));
    let mut s = [0.0; 56];
    assert!(matches!(
        tricubic_slopes(&a, &a, &a, &z8, &mut [0.0; 5], &mut s),
        Err(Error::BufferTooShort { name: "work", .. })
    ));
    assert!(matches!(
        tricubic(&a, &a, &a, &z8, &s[..55], [0.5; 3], Outside::Error),
        Err(Error::LengthMismatch { name: "slopes", .. })
    ));
    assert!(matches!(
        tricubic(&a, &a, &a, &z8, &s, [0.5, f64::NAN, 0.5], Outside::Error),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    // overflow of the result
    let big = [f64::MAX, -f64::MAX];
    assert!(matches!(
        linear_nd(&[&a], &big, &[0.5], Outside::Error),
        Err(Error::OutOfRange { name: "value" })
    ));
}
