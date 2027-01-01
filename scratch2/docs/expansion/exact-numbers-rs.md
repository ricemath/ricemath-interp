# Exact numbers in Rust source

The owner rule of 2026-12-24 keeps exact numbers exact until one rounding to the
float type. An exact number has no measurement in it: an integer, a fraction of
integers in a formula, a number defined by a standard, or a mathematical constant.
The rules are:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never rounded decimal text.
- b. Combine exact factors before rounding. For example, `(2/3) * (9/4)` becomes
  the one fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt`
  for `1/3`, and `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or use one
  constant with 17 significant digits and its exact formula in a comment.
  A number defined by a standard retains all its digits. This rule does not
  authorize reading a standard prohibited by the repository source rules.
- f. Write a power of ten as `1eN` with nonnegative `N`. Divide instead of using
  a negative power of ten: `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as the source
  prints it, with the mark `cited` and the citation of its documentation.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests,
then `python3 -I tools/check_exact_numbers.py` for the scope. The gate step
`tools/gate.d/15-exact-numbers.sh` runs both in that order.

The check recognizes decimal Rust number tokens with a point, exponent or float
suffix. It computes their values with exact rational arithmetic. An integer value
or a reduced denominator that is a power of two passes. Underscores and float
suffixes do not affect the value. Integers, integer suffixes, base-prefixed
integers, tuple indices, ranges and method calls on integers are not decimal
literals. Comments, including nested block comments, strings, raw strings and
character literals are ignored. Lifetimes remain code. Checking stops before a
code line containing only `#[cfg(test)]` apart from whitespace.

Only a `//` comment whose text starts with a mark grants an exception. The marks
are:

- `// cited: <source>` permits measured, fitted or chosen numbers on that line.
- `// cited-begin: <source>` through `// cited-end` permits a region of such
  numbers, with the citation of their documentation.
- `// exact-ok: <reason>` permits only a tolerance or an algorithm limit on that
  line, never a number of a formula.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under rule e. Give the exact formula or generator as
  the reason.

Every colon mark requires nonempty text. `// note: cited: x` grants no exception.
The checker validates tokens and marks; review must enforce the meaning of each
exception and the algebraic rules a to g. It does not transform existing code.
An unmarked nonexact decimal reports
`<file>:<line>: literal <literal> is not exact; use a fraction or mark` and exits 1.
A missing scope file also fails. A successful run prints
`check_exact_numbers: ok` and exits 0.

## Initial scope

`tools/exact_scope.txt` has 23 sorted paths. These are the tracked, hand-written
Rust files that pass without changes. A file in a `generated` folder, or whose
first comment identifies it as written by a tool, is not eligible. The current
tracked `src/` set has 25 hand-written Rust files and no generated Rust files.
New source files with new functions must be added to the scope by their task.

These source files stay outside the scope for a later task:

| Source file | Refused literals | Location and literal |
|---|---:|---|
| `src/scattered.rs` | 1 | Line 493: `0.01` |
| `src/uncertain.rs` | 1 | Line 816: `0.1` |

No library source, result bit or public name changes in this task.
