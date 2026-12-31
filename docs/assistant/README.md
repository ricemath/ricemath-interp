# Function descriptions for assistants

`functions.json` describes the plain public Python functions. Precision and uncertainty
forms with an existing base function appear in `forms`. A function such as `linear_u`
is an entry because there is no plain function named `linear` in the Python package.
The catalog is sorted by function name. `questions.tsv` tests searches across all groups.

The unit symbols describe relationships, not a choice of physical units:

- `1` means a pure number, index, code, flag, or a successful check with no numerical result.
- `U` is the unit of one-dimensional coordinates and `V` is the unit of their values.
- `X`, `Y`, and `W` are coordinate units for surfaces and volumes; `Z` is their value unit.
- For smoothing fits, `W` instead means the unit of the fitting weights. The penalty is
  `U^3*W` and the weighted squared residual is `W*V^2`.
- `Phi` is the unit of the radial kernel. Kernel coefficients have unit `V/Phi`,
  constant tail coefficients `V`, and linear tail coefficients `V/U`.
- A mixed unit lists the units of consecutive components or describes derivative blocks.
  For all-order derivative tables, row `j` has unit `U^-j`.

These units follow the argument and result descriptions in
[the function pages](../pages/functions.md), [the Excel XLL table](../excel-xll.md),
and the model equations in [smoothing](../methods/smoothing.md) and
[scattered points](../methods/scattered.md). Smoothing uses the model equation's
penalty unit, also stated in the XLL table: the function page currently says
"cubed per weight", which differs from that equation.

`source` is a bibliography work key when the function register identifies a formula
source; otherwise it is `derivation` or `definition`, following that register.
It does not claim that a source marked unread in the bibliography was read.
`whole_task` identifies calls that directly return a requested reading, rate, area,
fit, check or diagnostic. Preparing weights, knots, or tangents for a later call
sets it to false.

With the C library built, regenerate the executable examples and package copy with:

```sh
PYTHONPATH=python RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so" \
  python3 tools/check_assistant.py pyrmathinterp --write
```

The checker includes compiled PyO3 functions, resolves sequence annotations of the
Python wrappers, and serializes dataclass and named-tuple results as field objects.
Each field stays on one line so the two copies stay within the task's line budget.
The gate runs the checker normally and with deliberate corruptions, the Node
criteria tests, and the installed-wheel resource comparison.
