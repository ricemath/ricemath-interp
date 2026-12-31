//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! // not here: batch_kernel: the text names the CPU kernel of the machine, so it differs between machines
//! // not here: force_scalar: sets a switch and returns nothing
//! // not here: error_kind: C-only wrapper that maps an error to a number
//! // not here: error_kind_name: C-only wrapper that gives a text
//! // not here: status_name: C-only wrapper that gives a text
//! // not here: version: C-only wrapper that gives a text
//! // not here: cubic_eval: C-only wrapper of `PiecewiseCubic::eval`
//! // not here: cubic_integral: C-only wrapper of `PiecewiseCubic::integral`
//! // not here: linear_eval: C-only wrapper of `Linear::eval`
//! // not here: linear_integral: C-only wrapper of `Linear::integral`

use core::fmt::Debug;
use ricemath_interp::aaa::*;
use ricemath_interp::akima::*;
use ricemath_interp::batch::*;
use ricemath_interp::bicubic::*;
use ricemath_interp::bilinear::*;
use ricemath_interp::bspline::*;
use ricemath_interp::cubic::*;
use ricemath_interp::fd_weights::*;
use ricemath_interp::grid::*;
use ricemath_interp::linear::*;
use ricemath_interp::ndgrid::*;
use ricemath_interp::pchip::*;
use ricemath_interp::periodic::*;
use ricemath_interp::rational::*;
use ricemath_interp::scattered::*;
use ricemath_interp::smoothing::*;
use ricemath_interp::spline::*;
use ricemath_interp::uncertain::*;
use std::collections::BTreeMap;

static X: [f64; 6] = [0.13, 0.71, 1.93, 3.07, 4.31, 5.89];
static Y: [f64; 6] = [0.37, 1.13, 0.41, 2.71, 1.87, 3.29];
static U: [f64; 6] = [0.053, 0.117, 0.071, 0.139, 0.097, 0.061];
static D: [f64; 6] = [0.41, 0.97, -0.63, 1.31, 0.29, 0.83];
static W: [f64; 6] = [1.1, 0.9, 1.3, 0.7, 1.7, 0.8];
static GX: [f64; 3] = [0.13, 1.71, 3.37];
static GY: [f64; 4] = [0.23, 1.19, 2.43, 3.61];
static GW: [f64; 3] = [0.31, 0.93, 2.17];
static GZ2: [f64; 12] = [
    0.37, 1.13, 0.41, 2.71, 1.87, 3.29, 0.57, 1.43, 2.11, 0.79, 1.61, 2.39,
];
static GZ3: [f64; 36] = [
    0.37, 1.13, 0.41, 2.71, 1.87, 3.29, 0.57, 1.43, 2.11, 0.79, 1.61, 2.39, 0.47, 1.33, 0.91, 2.17,
    1.57, 2.99, 0.67, 1.23, 1.81, 0.69, 1.31, 2.09, 0.43, 1.37, 0.97, 2.23, 1.51, 3.07, 0.61, 1.29,
    1.87, 0.73, 1.41, 2.19,
];
static PTS: [f64; 10] = [0.13, 0.27, 1.71, 0.93, 3.37, 2.11, 0.59, 3.01, 2.23, 1.77];
static PY: [f64; 5] = [0.37, 1.13, 0.41, 2.71, 1.87];
static KNOTS: [f64; 10] = [0.13, 0.13, 0.13, 0.13, 1.93, 3.07, 5.89, 5.89, 5.89, 5.89];
static COEF: [f64; 6] = [0.37, 1.13, 0.41, 2.71, 1.87, 3.29];

