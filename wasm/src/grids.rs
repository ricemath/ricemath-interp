//! Functions 17 to 25: grids in 3 and more dimensions, and scattered points.
//! Every call takes one list of f64 numbers: counts and the point first, then the lists.
use super::{Fault, count, length};
use ricemath_interp::{
    Error, Float,
    ndgrid::{self, Outside},
    scattered::{self, Kernel},
};

/// Most points that a radial-basis fit accepts here (the fit stores an N x N matrix).
const MAX_FIT_POINTS: usize = 4096;

fn outside(code: i32) -> Result<Outside, Fault> {
    match code {
        0 => Ok(Outside::Error),
        1 => Ok(Outside::Edge),
        2 => Ok(Outside::Extend),
        _ => Err(Fault::BadCall("outside rule must be 0, 1 or 2")),
    }
}
fn kernel(code: i32) -> Result<Kernel, Fault> {
    match code {
        0 => Ok(Kernel::ThinPlate),
        1 => Ok(Kernel::Cubic),
        2 => Ok(Kernel::Gaussian),
        3 => Ok(Kernel::Multiquadric),
        _ => Err(Fault::BadCall("kernel must be from 0 to 3")),
    }
}
fn cut<T>(values: &[T], n: usize) -> (&[T], &[T]) {
    values.split_at(n.min(values.len()))
}
fn convert<T: Float>(values: &[f64]) -> Vec<T> {
    values.iter().map(|&v| T::from_f64(v)).collect()
}
fn at(args: &[f64], i: usize) -> f64 {
    args.get(i).copied().unwrap_or(0.0)
}
fn span(args: &[f64], from: usize, to: usize) -> &[f64] {
    args.get(from..to).unwrap_or_default()
}
fn tail(args: &[f64], from: usize) -> &[f64] {
    args.get(from..).unwrap_or_default()
}
fn need(args: &[f64], n: usize) -> Result<(), Fault> {
    if args.len() < n {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    Ok(())
}
fn bad_length(name: &'static str, expected: usize, got: usize) -> Fault {
    Fault::Core(Error::LengthMismatch {
        name,
        expected,
        got,
    })
}
fn bad_input(name: &'static str, reason: &'static str) -> Fault {
    Fault::Core(Error::InvalidInput { name, reason })
}

/// Dispatch functions 17 to 25.
pub(crate) fn call<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    length(Some(args.len()))?;
    match function {
        17 | 18 | 20 => call_nd::<T>(function, code, args, out),
        19 | 21 | 22 => call_three::<T>(function, code, args, out),
        _ => call_scattered::<T>(function, code, args, out),
    }
}

/// Functions 17, 18 and 20. Arguments: ndim, the ndim axis lengths, the point, the axes, the values.
fn call_nd<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    need(args, 1)?;
    let ndim = count(at(args, 0))?;
    if !(1..=8).contains(&ndim) {
        return Err(bad_input("axes", "the number of axes must be from 1 to 8"));
    }
    need(args, 1 + 2 * ndim)?;
    let rule = outside(code)?;
    let lengths: Vec<usize> = span(args, 1, ndim + 1)
        .iter()
        .map(|&v| count(v))
        .collect::<Result<_, _>>()?;
    let p = convert::<T>(span(args, 1 + ndim, 1 + 2 * ndim));
    let values = convert::<T>(tail(args, 1 + 2 * ndim));
    let mut rest = values.as_slice();
    let mut axes: Vec<&[T]> = Vec::with_capacity(ndim);
    for &n in &lengths {
        let (axis, after) = cut(rest, n);
        axes.push(axis);
        rest = after;
    }
    match function {
        17 => out.push(ndgrid::linear_nd(&axes, rest, &p, rule)?.to_f64()),
        20 => out.push(ndgrid::nearest_nd(&axes, rest, &p, rule)?.to_f64()),
        _ => {
            let mut grad = vec![T::ZERO; ndim];
            let value = ndgrid::linear_nd_grad(&axes, rest, &p, rule, &mut grad)?;
            out.push(value.to_f64());
            out.extend(grad.into_iter().map(T::to_f64));
        }
    }
    Ok(())
}

/// Functions 19, 21 and 22 (3 axes).
/// 19 and 22: px, py, pw, nx, ny, nw, x, y, w, z (and the slopes for 22). 21: nx, ny, nw, x, y, w, z.
fn call_three<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let first = if function == 21 { 0 } else { 3 };
    need(args, first + 3)?;
    let [nx, ny, nw] = [0, 1, 2].map(|i| count(at(args, first + i)));
    let (nx, ny, nw) = (nx?, ny?, nw?);
    let nodes = length(nx.checked_mul(ny).and_then(|v| v.checked_mul(nw)))?;
    let values = convert::<T>(tail(args, first + 3));
    let (x, rest) = cut(&values, nx);
    let (y, rest) = cut(rest, ny);
    let (w, rest) = cut(rest, nw);
    if function == 21 {
        if rest.len() != nodes {
            return Err(bad_length("z", nodes, rest.len()));
        }
        let mut slopes = vec![T::ZERO; ndgrid::tricubic_slopes_len(nx, ny, nw)];
        let mut work = vec![T::ZERO; length(nx.max(ny).max(nw).checked_mul(3))?];
        ndgrid::tricubic_slopes(x, y, w, rest, &mut work, &mut slopes)?;
        out.extend(slopes.into_iter().map(T::to_f64));
        return Ok(());
    }
    let rule = outside(code)?;
    let p = [0, 1, 2].map(|i| T::from_f64(at(args, i)));
    let result = if function == 19 {
        ndgrid::linear3(x, y, w, rest, p, rule)?
    } else {
        let (z, slopes) = cut(rest, nodes);
        ndgrid::tricubic(x, y, w, z, slopes, p, rule)?
    };
    out.extend(result.map(T::to_f64));
    Ok(())
}

/// Functions 23 to 25. The dimension and the point count come first.
/// 23: dim, n, shape, smoothing, points, y. 24: dim, n, shape, p, points, coef.
/// 25: dim, n, power, p, points, y.
fn call_scattered<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    need(args, 3)?;
    let dim = count(at(args, 0))?;
    let n = count(at(args, 1))?;
    if !(1..=3).contains(&dim) {
        return Err(bad_input("dim", "dim must be 1, 2 or 3"));
    }
    let head = if function == 23 { 4 } else { 3 + dim };
    need(args, head)?;
    let values = convert::<T>(tail(args, head));
    let (pts, rest) = cut(&values, length(n.checked_mul(dim))?);
    let shape = T::from_f64(at(args, 2));
    if function == 25 {
        let power =
            u32::try_from(count(at(args, 2))?).map_err(|_| bad_input("power", "too large"))?;
        let p = convert::<T>(span(args, 3, head));
        out.push(scattered::idw_value(dim, pts, rest, power, &p)?.to_f64());
        return Ok(());
    }
    let kernel = kernel(code)?;
    if function == 24 {
        let p = convert::<T>(span(args, 3, head));
        out.push(scattered::rbf_value(kernel, dim, pts, rest, shape, &p)?.to_f64());
        return Ok(());
    }
    if n > MAX_FIT_POINTS {
        return Err(bad_input("n", "at most 4096 points"));
    }
    let mut coef = vec![T::ZERO; scattered::rbf_coef_len(kernel, dim, n)];
    let mut work = vec![T::ZERO; scattered::rbf_work_len(kernel, dim, n)];
    let smoothing = T::from_f64(at(args, 3));
    let condition = scattered::rbf_fit(
        kernel, dim, pts, rest, shape, smoothing, &mut work, &mut coef,
    )?;
    out.push(condition.to_f64());
    out.extend(coef.into_iter().map(T::to_f64));
    Ok(())
}
