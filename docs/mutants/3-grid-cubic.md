6 mutants not caught before this row; 0 killed by this row; 6 equivalent.

The six supplied survivors have no observable difference for the documented inputs.
Locations refer to the supplied mutation report; the expressions identify them if lines move.
The new tests in `tests/mutants_3_grid_cubic.rs` check the relevant boundary behavior and
an exact cubic integral without reproducing the implementation formula.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/cubic.rs:405`, `PiecewiseCubic::part` | `T::TWO + T::TWO` to `T::TWO * T::TWO` | Both expressions are exactly 4 for both sealed `Float` implementations (`f32` and `f64`), so the fourth-degree term has the same divisor. |
| `src/grid.rs:156`, `find_interval` | `n < 2` to `n <= 2` | A two-knot grid has only piece 0, and the original function returns 0 through either an endpoint branch or a search with initial width 1. |
| `src/grid.rs:156`, `find_interval` | `t < x[0]` to `t <= x[0]` | At the first knot of a strictly increasing grid the original search keeps `lo = 0`, so the added early return gives the same index. |
| `src/grid.rs:156`, `find_interval` | `t < x[0]` to `t == x[0]` | At the first knot both paths yield 0, and below it every midpoint exceeds `t`, leaving `lo = 0` until the original search terminates. |
| `src/grid.rs:162`, `find_interval` | Initial `hi = n - 1` to `hi = n + 1` | For a finite valid grid, the preceding last-knot branch leaves `t < x[n - 1]`, and every midpoint is in bounds and either reduces the oversized upper bound or adv <<cut 66 chars by kit>>
| `src/grid.rs:162`, `find_interval` | Initial `hi = n - 1` to `hi = n / 1` | Starting `hi` at `n` changes only the search path because each midpoint is at most `n - 1` and the last knot exceeds every remaining finite query. |

For both oversized upper bounds, an initial midpoint is at most `n - 1` for `n >= 2`;
once `lo` advances it is at most `n - 2`, which preserves that bound on subsequent
midpoints even with `hi = n + 1`. Each iteration strictly shrinks the width.
The maximum possible length of a nonempty `f32` or `f64` slice prevents `n + 1`
overflow. NaN queries leave `lo = 0` because every `<=` comparison is false;
positive infinity takes the last-knot branch and negative infinity returns piece 0.
Invalid unsorted or nonfinite grids are outside the function's precondition.

## Timeout mutations

The original loop has no explicit iteration limit. Its valid binary-search updates
strictly reduce `hi - lo` until it is 1. Each mutation below can break that progress;
production code is unchanged by this row.

| Location | Mutation | Iteration limit and failure mechanism |
| --- | --- | --- |
| `src/grid.rs:163`, `find_interval` | Loop `hi - lo > 1` to `hi + lo > 1` | No iteration limit; on `[0, 1, 2]` at `t = 1`, the search reaches `(lo, hi) = (1, 2)` and repeats with `mid = lo`. |
| `src/grid.rs:163`, `find_interval` | Loop `hi - lo > 1` to `hi - lo >= 1` | No iteration limit; on `[0, 1]` at `t = 0`, width 1 is accepted and `mid = lo` never advances. |
| `src/grid.rs:164`, `find_interval` | Midpoint `lo + (hi - lo) / 2` to `lo * (hi - lo) / 2` | No iteration limit; on `[0, 1, 2]` at `t = 0`, initial `lo = 0` forces `mid = 0` forever. |
| `src/grid.rs:164`, `find_interval` | Midpoint `lo + (hi - lo) / 2` to `lo + (hi - lo) % 2` | No iteration limit; on `[0, 1, 2]` at `t = 0`, initial width 2 gives remainder 0 and `mid = lo` forever. |

## Regression checks

- Given short grids and the first knot, when lookup runs, then piece 0 is returned:
  `short_grids_and_first_knot_have_piece_zero`.
- Given increasing grids of lengths 2 through 65, when lookup runs at knots, midpoints
  and the representable value just below each right knot, then it returns the correct
  piece: `binary_search_returns_each_piece_at_knots_and_between_them`.
- Given the exact cubic `t^3`, when integrated from 0 to 1 and back, then the results
  have exactly the bits of 1/4 and -1/4 for both float types:
  `cubic_integral_retains_nonzero_fourth_degree_term`.

- Given the generated fixtures, when grid consumers replay them in both float types,
  then oracle values, error rows and scaling properties pass:
  `fixture_routes_cover_grid_consumers_without_lint_exceptions`.

All tests named above are in `tests/mutants_3_grid_cubic.rs`.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 42 bytes)

## Validation

The initial cargo-mutants 27.1.0 sweep tested 241 mutations: 207 caught,
6 missed, 24 unviable and 4 timeouts. Its six MISSED entries are exactly
the six equivalents in the table above. The timeout threshold was automatically
set to 20 seconds from the passing baseline.

The four new regression tests pass in 0.39 seconds total on the focused run.
Focused clippy passes with warnings denied and no new lint exceptions.

The project gate exits 0 and ends with `GATE GREEN`, including workspace and
no-default-features tests, clippy, C, WebAssembly, Go, Perl and Octave checks.
The gate uses `XDG_CACHE_HOME=$PWD/target/tool-cache` and
`GOLANGCI_LINT_CACHE=$PWD/target/tool-cache/golangci-lint` because the default
staticcheck cache directory is read-only; no repository configuration changes.

The final sweep, with the new tests present, has the same result: 241 tested,
207 caught, 6 missed, 24 unviable and 4 timeouts. Its automatic timeout is
22 seconds. Every final MISSED entry is listed in the equivalence table;
no additional survivors or production defects were found.

The gate was run again after the final mutation sweep; it exits 0 and its last
line is `GATE GREEN`.
