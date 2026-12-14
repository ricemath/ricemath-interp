//! AVX2 kernels: 4 lanes of `f64` and 8 lanes of `f32`, each lane as the scalar code.
//!
//! The intrinsics are plain `+ - * /` and comparisons. No `fma` feature is enabled, so no
//! multiply and add is fused. A lane that the scalar code would send to the normalized
//! form is flagged, and the caller computes it with the scalar code.

use super::{Done, Lanes};
use core::arch::x86_64::*;

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $n:expr, $set:ident, $add:ident, $sub:ident, $mul:ident, $div:ident,
     $cmp:ident, $abs_mask:expr, $mv:ident, $splat:ident, $and:ident, $or:ident, $zero:ident,
     $conv_in:ident, $conv_out:ident) => {
        #[target_feature(enable = "avx2")]
        fn $name(cubic: bool, l: &Lanes) -> Done {
            let ld = |a: &[f64; 8]| -> $v { $conv_in(a) };
            let (x0, x1, y0, y1) = (ld(&l.x0), ld(&l.x1), ld(&l.y0), ld(&l.y1));
            let (d0, d1, t) = (ld(&l.d0), ld(&l.d1), ld(&l.t));
            let abs = |v: $v| -> $v { $and(v, $abs_mask) };
            let h = $sub(x1, x0);
            let dy = $sub(y1, y0);
            let u = $sub(t, x0);
            let mut bad = $zero();
            let value = if cubic {
                let c = |a: $t| -> $v { $splat(a) };
                let (two, three, tiny, max) = (c(2.0), c(3.0), c(<$t>::MIN_POSITIVE), c(<$t>::MAX));
                let ne = |a: $v, b: $v| -> $v { $cmp::<_CMP_NEQ_UQ>(a, b) };
                let lt = |a: $v, b: $v| -> $v { $cmp::<_CMP_LT_OQ>(a, b) };
                let fin = |v: $v| -> $v { $cmp::<_CMP_LE_OQ>(abs(v), max) };
                let delta = $div(dy, h);
                let n2 = $sub($sub($mul(three, delta), $mul(two, d0)), d1);
                let n3 = $sub($add(d0, d1), $mul(two, delta));
                let square = $mul(h, h);
                let (c2, c3) = ($div(n2, h), $div(n3, square));
                let nofin = |v: $v| -> $v { $sub(c(0.0), $sub(c(0.0), $and(fin(v), $zero()))) };
                let _ = nofin;
                let not = |m: $v| -> $v { $cmp::<_CMP_EQ_OQ>(m, $zero()) };
                let small = |v: $v, n: $v| -> $v { $and(lt(abs(v), tiny), ne(n, $zero())) };
                let mut b = $or(not(fin(square)), lt(square, tiny));
                b = $or(b, $and(ne(y1, y0), lt(abs(delta), tiny)));
                b = $or(b, $or(not(fin(c2)), not(fin(c3))));
                b = $or(b, $or(small(c2, n2), small(c3, n3)));
                bad = b;
                $add(y0, $mul(u, $add(d0, $mul(u, $add(c2, $mul(u, c3))))))
            } else {
                let s = $div(u, h);
                $add(y0, $mul(s, dy))
            };
            let mut out = [0.0_f64; 8];
            $conv_out(value, &mut out);
            let mut m = [0.0_f64; 8];
            $conv_out(bad, &mut m);
            let mut mask = 0_u8;
            for (k, w) in m.iter().enumerate().take($n) {
                if w.to_bits() != 0 {
                    mask |= 1 << k;
                }
            }
            let _ = $mv;
            (out, mask)
        }
    };
}
