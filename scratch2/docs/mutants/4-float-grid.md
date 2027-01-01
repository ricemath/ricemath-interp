11 mutants not caught before this row; 2 killed by this row; 9 equivalent.

Locations are from the supplied mutation report; the function and the operator find
each place if lines move. The new tests are in `tests/mutants_4_float_grid.rs`.

## Killed

| Location | Mutation | Test that kills it |
| --- | --- | --- |
| `src/float.rs:149`, `narrow_f64` | `fraction >> 29` to `fraction << 29` | `nan_payload_keeps_the_top_23_fraction_bits`: a NaN with fraction bit 29 set must narrow to bits `0x7fc0_0001`. |
| `src/float.rs:153`, `narrow_f64` | `exponent < 873` to `exponent <= 873` | `values_just_above_half_the_smallest_subnormal_round_up`: the binary64 value just above 2^-150 must round up to bits 1, not flush to 0. |

## Equivalent

| Location | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `src/float.rs:156`, `narrow_f64` | `fraction \| (1_u64 << 52)` to `fraction ^ (1_u64 << 52)` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is always 0 and OR and XOR give the same value. |
| `src/float.rs:157`, `narrow_f64` | `exponent < 897` to `exponent <= 897` | At `exponent == 897` the subnormal branch shifts by `29 + 897 - 897 = 29` and the normal branch adds `(897 - 897) << 23 = 0` to the same `round_shift(significand, 29)`, so both branches give the same bits. |
| `src/float.rs:163`, `narrow_f64` | `sign \| magnitude` to `sign ^ magnitude` | `sign` holds only bit 31 and every `magnitude` branch is at most `0x7fff_ffff` (NaN `0x7fc0_0000` plus 23 payload bits; finite values at most `0x7f80_0000` because `exponent <= 1150`), so the bits never overlap. |
| `src/grid.rs:152`, `find_interval` | `n < 2` to `n <= 2` | A two-knot grid has only piece 0, and the original code also returns 0 for it, through the end branches or through a search that starts with width 1 and does not loop. |
| `src/grid.rs:152`, `find_interval` | `t < first` to `t <= first` | At `t == x[0]` the original search on an increasing grid never moves `lo` from 0, so the earlier return gives the same index 0. |
| `src/grid.rs:152`, `find_interval` | `t < first` to `t == first` | At `t == x[0]` both paths give 0, and for `t < x[0]` every midpoint value is above `t`, so the original search also keeps `lo = 0`. |
| `src/grid.rs:158`, `find_interval` | `hi = n - 1` to `hi = n + 1` | After the last-knot branch `t < x[n-1]`, so each midpoint (at most `n - 1`, and its `get` gives `None` or a value above `t` when out of the old range) only lowers `hi`, and the search ends at the same `lo`. |
| `src/grid.rs:158`, `find_interval` | `hi = n - 1` to `hi = n / 1` | Starting at `hi = n` changes only the search path: each midpoint is at most `n - 1`, where `x[n-1] > t`, so `hi` drops and the same `lo` results. |
| `src/cubic.rs:404`, `PiecewiseCubic::part` | `T::TWO + T::TWO` to `T::TWO * T::TWO` | Both expressions are exactly 4 in `f32` and `f64`, the only `Float` types, so the divisor of the fourth-degree term is unchanged. |

## Timeout mutants

The real loop `while hi - lo > 1` in `find_interval` has no iteration limit. It ends
because each step sets `lo` or `hi` to a midpoint strictly between them, so `hi - lo`
shrinks to 1. Each mutant below breaks that progress, so the loop can run with no
limit; the test run is stopped only by the cargo-mutants timeout. The real code is not
changed by this row.

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| `src/grid.rs:159`, `find_interval` | `hi - lo` to `hi + lo` | No limit: with `lo = 1, hi = 2` the test `3 > 1` stays true and `mid = lo` changes nothing. |
| `src/grid.rs:159`, `find_interval` | `> 1` to `>= 1` | No limit: at width 1 `mid = lo` and `x[lo] <= t` sets `lo = lo` again and again. |
| `src/grid.rs:160`, `find_interval` | `lo + (hi - lo) / 2` to `lo * ((hi - lo) / 2)` | No limit: with `lo = 0` every `mid` is 0 and `x[0] <= t` keeps `lo = 0`. |
| `src/grid.rs:160`, `find_interval` | `(hi - lo)` to `(hi + lo)` | No limit: once `lo > 0` the midpoint can pass `hi` or the end of `x`, `hi` can grow, and the width need not shrink. |
| `src/grid.rs:160`, `find_interval` | `(hi - lo) / 2` to `(hi - lo) % 2` | No limit: for an even width `mid = lo`, and `x[lo] <= t` keeps `lo` unchanged. |
