# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes a plain C ABI for JavaScript users through WebAssembly linear memory.
It builds with cargo and `wasm32-unknown-unknown`, with no imports, wasm-bindgen, wasm-pack or npm.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/`, call exports, grid checks and curves | done |
| 2 | slope routines, batch, 2-D grids | planned |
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

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | check_grid | min_points, x... | none |
| 1 | check_values | v... | none |
| 2 | find_interval | t, x... | index |
| 3 | linear_eval | t, n, x..., y... | value, d1 |
| 4 | linear_integral | a, b, n, x..., y... | integral |
| 5 | cubic_eval | t, n, x..., y..., d... | value, d1, d2 |
| 6 | cubic_integral | a, b, n, x..., y..., d... | integral |
| 7 | cubic_spline_slopes | reserved | bad_call |
| 8 | periodic_spline_slopes | reserved | bad_call |
| 9 | pchip_slopes | reserved | bad_call |
| 10 | akima_slopes | reserved | bad_call |
| 11 | makima_slopes | reserved | bad_call |
| 12 | linear_values_sorted | reserved | bad_call |
| 13 | cubic_values_sorted | reserved | bad_call |
| 14 | bilinear | reserved | bad_call |
| 15 | bicubic_slopes | reserved | bad_call |
| 16 | bicubic | reserved | bad_call |

For calls 3 through 6, code 0 rejects points outside the grid and code 1 extends the end piece;
other codes give bad_call. Calls 0 through 2 ignore code. After fixed arguments, take up to n
values for x, then up to n for y when d follows; the final slice consumes the remainder.
Malformed lengths therefore reach the core checks. Missing fixed arguments give bad_call.
