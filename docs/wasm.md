# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes a plain C ABI for JavaScript users through WebAssembly linear memory.
It builds with cargo and `wasm32-unknown-unknown`, with no imports, wasm-bindgen, wasm-pack or npm.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/`, call exports, grid checks and curves | done |
| 2 | slope routines, batch, 2-D grids | done |
| 3 | JavaScript wrapper `wasm/js/` with types | planned |
| 4 | gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | document, Node example, README | planned |

## Module ABI

Addresses are u32 byte offsets in exported `memory`; counts and function numbers are u32, statuses and rule codes are i32.
All argument and result elements occupy eight bytes (f64, little endian), including single-precision calls.
The f32 call rounds each float argument to f32 before invoking the core and widens results to f64.
Counts must be integers from 0 through 16777216; counts are not rounded to f32.
| Export | Parameters | Result |
|---|---|---|
| `rm_interp_wasm_args` | count | argument address; 0 if count exceeds 16777216 |
| `rm_interp_wasm_call` | function, code | f64 call status |
| `rm_interp_wasm_call_f32` | function, code | f32 call status |
| `rm_interp_wasm_result_ptr` | none | result address |
| `rm_interp_wasm_result_len` | none | result count |
| `rm_interp_wasm_error_ptr` | none | error record address |
| `rm_interp_wasm_function_count` | none | 17 |
| `rm_interp_wasm_function_name` | function | static NUL-terminated name address; 0 above 16 |
| `rm_interp_wasm_status_name` | status | static NUL-terminated status name address |
| `rm_interp_wasm_version` | none | static NUL-terminated core version address |

Call order: allocate arguments with `args(count)`, refresh views of memory, fill the argument list,
then call `call` or `call_f32`. Refresh memory views again after calls that may allocate, and read
results on status 0 or the error record otherwise. Consume results before the next call; argument
addresses remain valid only until the next argument allocation. Do not retain JavaScript views
across memory growth. One instance is for one thread; a Rust panic is a trap. The module allocates
its lists. Success clears the error record; every error empties the result list.

| Error field | Byte offset | Type |
|---|---|---|
| expected | 0 | u64 |
| found | 8 | u64 |
| index | 16 | u64 |
| status | 24 | i32 |
| name | 28 | 20 NUL-terminated bytes |
| reason | 48 | 80 NUL-terminated bytes |

The record is 128 bytes, with the fill rules of `capi/`: required/supplied counts, first invalid index,
argument name and reason as appropriate. Bad calls set status and reason only; unused fields are zero.
Statuses match `capi/`: 0 `ok`, 1 `too_few_points`, 2 `not_increasing`, 3 `not_finite`,
4 `length_mismatch`, 5 `buffer_too_short`, 6 `invalid_input`, 7 `outside_grid`, 8 `out_of_range`,
9 `null_pointer`, 10 `panic`, 11 `unknown_error`; 100 is `bad_call`. Other status names are `unknown`.
A wasm panic traps rather than returning status 10.
| Number | Function | Arguments | Results | `code` |
|---|---|---|---|---|
| 0 | check_grid | min_points, x... | none | not read |
| 1 | check_values | v... | none | not read |
| 2 | find_interval | t, x... | index | not read |
| 3 | linear_eval | t, n, x..., y... | value, d1 | outside rule |
| 4 | linear_integral | a, b, n, x..., y... | integral | outside rule |
| 5 | cubic_eval | t, n, x..., y..., d... | value, d1, d2 | outside rule |
| 6 | cubic_integral | a, b, n, x..., y..., d... | integral | outside rule |
| 7 | cubic_spline_slopes | left, right, n, x..., y... | n slopes | end kind |
| 8 | periodic_spline_slopes | n, x..., y... | n slopes | not read |
| 9 | pchip_slopes | n, x..., y... | n slopes | not read |
| 10 | akima_slopes | n, x..., y... | n slopes | not read |
| 11 | makima_slopes | n, x..., y... | n slopes | not read |
| 12 | linear_values_sorted | n, x..., y..., t... | one value per t | outside rule |
| 13 | cubic_values_sorted | n, x..., y..., d..., t... | one value per t | outside rule |
| 14 | bilinear | px, py, nx, ny, x..., y..., z... | value, dz/dx, dz/dy | outside rule |
| 15 | bicubic_slopes | nx, ny, x..., y..., z... | 3 nx ny slopes | not read |
| 16 | bicubic | px, py, nx, ny, x..., y..., z..., slopes... | value, dz/dx, dz/dy | outside rule |

The outside rule is 0 to reject points outside the grid or 1 to extend the end piece.
The end kind is 0 for not-a-knot, 1 for natural, 2 for clamped first derivatives,
or 3 for given second derivatives; the latter two use left and right.
Other codes give bad_call for calls that read code.

After fixed arguments, each slice except the last takes min(count, remaining values);
the last consumes the remainder. The count is n for 1-D x, y and d; nx for 2-D x,
ny for 2-D y, and nx ny for z when slopes follows. Malformed lengths therefore
reach the core checks. Missing fixed arguments give bad_call. Counts, products,
argument lists, result lists and work lists are limited to 16777216 values;
length arithmetic is checked before allocating results or work. Overflow or an
excessive length gives bad_call. The module allocates n work values for call 7,
2 n for call 8, and 3 max(nx, ny) for call 15. Slopes from call 15 are in the core's
layout: nx ny values of dz/dx, then nx ny of dz/dy, then nx ny mixed derivatives;
z uses index i ny + j for node (x[i], y[j]). Batch errors leave no results.
