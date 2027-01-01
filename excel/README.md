# Excel (Office.js)

The add-in exposes worksheet functions in the `INTERP` namespace over the
WebAssembly wrapper. See the [Excel guide](../docs/excel.md) for installation,
function calls, examples, errors and build instructions.

## C buffer-length helpers

Worksheet formulas take ranges and return values or spill arrays. They cannot
provide writable C buffers: the wrapper manages scratch space and output storage.
The following C allocation helpers therefore have no worksheet counterpart. Each
has an explicit row in [language coverage](../docs/language-coverage.md).

| C helper                    | Worksheet interface                                                                                                                          |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `aaa_work_len`              | `INTERP.AAA_FIT` manages its workspace internally.                                                                                           |
| `bspline_work_len`          | The `INTERP.BSPLINE_*` functions manage their workspace internally.                                                                          |
| `rbf_coef_len`              | `INTERP.RBF_FIT` spills the condition estimate followed by all coefficients. No coefficient output buffer is supplied.                       |
| `rbf_tail_len`              | `INTERP.RBF_FIT` includes polynomial coefficients in the same result column as the radial coefficients. No separate tail buffer is supplied. |
| `rbf_work_len`              | `INTERP.RBF_FIT` manages its workspace internally.                                                                                           |
| `smoothing_spline_work_len` | The `INTERP.SMOOTHING_SPLINE_*` functions manage their workspace internally.                                                                 |
| `tricubic_slopes_len`       | `INTERP.TRICUBIC_SLOPES` spills all derivative entries. No derivative output buffer is supplied.                                             |

The existing spline and grid replay tests exercise the managed-array calls.
`tests/coverage.test.ts` checks these seven technical exclusions, their README
entries, and their absence from both worksheet metadata and the generated gap list.
