# Language function coverage

The language packages use the functions declared in the C headers. Some use another name or choose precision from a type or namespace; the table explains those cases. The generated [gap report](../tools/language_gaps/) (one file `LANGUAGE.txt` for each language) lists the functions still absent from each package. The gate checks this report, refuses new gaps, and asks you to remove a gap when its function is added. Each language also keeps its own coverage tests.

| language | function | reason |
|---|---|---|
| ada | `aaa_eval` | the name is `Aaa.Eval` in the corresponding generic package. |
| ada | `aaa_eval_f32` | the name is `Aaa.Eval` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `aaa_fit` | the name is `Aaa.Fit` in the corresponding generic package. |
| ada | `aaa_fit_f32` | the name is `Aaa.Fit` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `aaa_work_len` | the name is `Aaa.Work_Len` in the corresponding generic package. |
| ada | `akima_slopes_f32` | the name is `akima_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `akima_u_xq_f32` | the name is `akima_u_xq` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `barycentric_rational_derivative_f32` | the name is `barycentric_rational_derivative` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `barycentric_rational_eval_f32` | the name is `barycentric_rational_eval` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bicubic_f32` | the name is `bicubic` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bicubic_slopes_f32` | the name is `bicubic_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bilinear_f32` | the name is `bilinear` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_basis` | the name is `Bspline.Basis` in the corresponding generic package. |
| ada | `bspline_basis_derivs` | the name is `Bspline.Basis_Derivs` in the corresponding generic package. |
| ada | `bspline_basis_derivs_f32` | the name is `Bspline.Basis_Derivs` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_basis_f32` | the name is `Bspline.Basis` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_derivative` | the name is `Bspline.Derivative` in the corresponding generic package. |
| ada | `bspline_derivative_f32` | the name is `Bspline.Derivative` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_insert_knot` | the name is `Bspline.Insert_Knot` in the corresponding generic package. |
| ada | `bspline_insert_knot_f32` | the name is `Bspline.Insert_Knot` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_integral` | the name is `Bspline.Integral` in the corresponding generic package. |
| ada | `bspline_integral_f32` | the name is `Bspline.Integral` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_interpolate` | the name is `Bspline.Interpolate` in the corresponding generic package. |
| ada | `bspline_interpolate_end` | the name is `Bspline.Interpolate_End` in the corresponding generic package. |
| ada | `bspline_interpolate_end_f32` | the name is `Bspline.Interpolate_End` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_interpolate_f32` | the name is `Bspline.Interpolate` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_interpolate_knots` | the name is `Bspline.Interpolate_Knots` in the corresponding generic package. |
| ada | `bspline_interpolate_knots_f32` | the name is `Bspline.Interpolate_Knots` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_least_squares` | the name is `Bspline.Least_Squares` in the corresponding generic package. |
| ada | `bspline_least_squares_f32` | the name is `Bspline.Least_Squares` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_value` | the name is `Bspline.Value_At` in the corresponding generic package. |
| ada | `bspline_value_f32` | the name is `Bspline.Value_At` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `bspline_work_len` | the name is `Bspline.Work_Len` in the corresponding generic package. |
| ada | `check_grid_f32` | the name is `check_grid` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `check_values_f32` | the name is `check_values` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `covariance_between_cubic_f32` | the name is `covariance_between_cubic` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `covariance_between_linear_f32` | the name is `covariance_between_linear` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_eval` | the name is `Cubic.Eval` in the corresponding generic package. |
| ada | `cubic_eval_f32` | the name is `Cubic.Eval` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_integral` | the name is `Cubic.Integral` in the corresponding generic package. |
| ada | `cubic_integral_f32` | the name is `Cubic.Integral` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_spline_slopes_f32` | the name is `cubic_spline_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_u_cov_f32` | the name is `cubic_u_cov` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_u_xq_f32` | the name is `cubic_u_xq` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `cubic_values_sorted_f32` | the name is `cubic_values_sorted` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `derivative_at_f32` | the name is `derivative_at` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `derivative_at_u_f32` | the name is `derivative_at_u` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `derivative_sampled_f32` | the name is `derivative_sampled` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `derivative_sampled_u_f32` | the name is `derivative_sampled_u` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `fd_stencil_uniform_f32` | the name is `fd_stencil_uniform` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `fd_weights_all_orders_f32` | the name is `fd_weights_all_orders` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `fd_weights_f32` | the name is `fd_weights` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `find_interval_f32` | the name is `find_interval` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `floater_hormann_f32` | the name is `floater_hormann` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `floater_hormann_weights_f32` | the name is `floater_hormann_weights` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `idw_value_f32` | the name is `idw_value` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `influence_weights_cubic_f32` | the name is `influence_weights_cubic` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `influence_weights_linear_f32` | the name is `influence_weights_linear` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear3_f32` | the name is `linear3` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear_eval` | Ada has no one-dimensional linear package; Bilinear and Grid.Locate provide the method (ada/tests/coverage_check.adb). |
| ada | `linear_integral` | Ada has no one-dimensional linear package; Bilinear and Grid.Locate provide the method (ada/tests/coverage_check.adb). |
| ada | `linear_nd_f32` | the name is `linear_nd` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear_nd_grad_f32` | the name is `linear_nd_grad` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear_u_cov_f32` | the name is `linear_u_cov` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear_u_xq_f32` | the name is `linear_u_xq` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `linear_values_sorted_f32` | the name is `linear_values_sorted` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `makima_slopes_f32` | the name is `makima_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `nearest_nd_f32` | the name is `nearest_nd` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `noise_gain_f32` | the name is `noise_gain` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `pchip_slopes_f32` | the name is `pchip_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `pchip_u_xq_f32` | the name is `pchip_u_xq` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `periodic_spline_slopes_f32` | the name is `periodic_spline_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `rbf_fit_f32` | the name is `rbf_fit` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `rbf_value_f32` | the name is `rbf_value` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `smoothing_spline_gcv` | the name is `Smoothing.Fit_Gcv` in the corresponding generic package. |
| ada | `smoothing_spline_gcv_f32` | the name is `Smoothing.Fit_Gcv` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `smoothing_spline_lambda` | the name is `Smoothing.Fit_Lambda` in the corresponding generic package. |
| ada | `smoothing_spline_lambda_f32` | the name is `Smoothing.Fit_Lambda` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `smoothing_spline_sse` | the name is `Smoothing.Fit_Sse` in the corresponding generic package. |
| ada | `smoothing_spline_sse_f32` | the name is `Smoothing.Fit_Sse` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `smoothing_spline_work_len` | the name is `Smoothing.Work_Len` in the corresponding generic package. |
| ada | `tricubic_f32` | the name is `tricubic` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| ada | `tricubic_slopes_f32` | the name is `tricubic_slopes` with the generic `Real` instantiated as `Float`; it has no precision suffix. |
| excel | `aaa_work_len` | Worksheet functions accept no caller-owned scratch buffer; `AAA_FIT` uses workspace managed by the WebAssembly wrapper. |
| excel | `bspline_work_len` | Worksheet functions accept no caller-owned scratch buffer; the B-spline calls use workspace managed by the WebAssembly wrapper. |
| excel | `rbf_coef_len` | `RBF_FIT` returns the complete coefficient column as a spill array; worksheet callers supply no coefficient output buffer to size. |
| excel | `rbf_tail_len` | `RBF_FIT` returns radial and polynomial coefficients together; worksheet callers supply no separate polynomial-tail buffer to size. |
| excel | `rbf_work_len` | Worksheet functions accept no caller-owned scratch buffer; `RBF_FIT` uses workspace managed by the WebAssembly wrapper. |
| excel | `smoothing_spline_work_len` | Worksheet functions accept no caller-owned scratch buffer; the smoothing-spline calls use workspace managed by the WebAssembly wrapper. |
| excel | `tricubic_slopes_len` | `TRICUBIC_SLOPES` returns the complete derivative column as a spill array; worksheet callers supply no derivative output buffer to size. |
| csharp | `bspline_work_len` | The binding sizes and allocates the work array inside each B-spline method; callers pass no work buffer. |
| csharp | `rbf_tail_len` | RbfFit allocates the complete coefficient array through rbf_coef_len; callers do not allocate a separate polynomial tail. |
| csharp | `smoothing_spline_work_len` | The binding sizes and allocates the work array inside each smoothing-spline method; callers pass no work buffer. |
| excel-xll | `rbf_tail_len` | The add-in allocates its own coefficient and work arrays; a worksheet caller supplies no polynomial-tail buffer (docs/excel-xll.md). |
| excel-xll | `version` | The worksheet API returns numeric scalars or arrays; the C version is a text string, outside those result forms (docs/excel-xll.md). |
| go | `aaa_eval_f32` | the name is `AaaEval[float32]`; the generic `Float` accepts `float32`. |
| go | `aaa_fit_f32` | the name is `AaaFit[float32]`; the generic `Float` accepts `float32`. |
| go | `akima_u_f32` | the name is `AkimaU[float32]`; the generic `Float` accepts `float32`. |
| go | `akima_u_xq_f32` | the name is `AkimaUXq[float32]`; the generic `Float` accepts `float32`. |
| go | `barycentric_rational_derivative_f32` | the name is `BarycentricRationalDerivative[float32]`; the generic `Float` accepts `float32`. |
| go | `barycentric_rational_eval_f32` | the name is `BarycentricRationalEval[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_basis_derivs_f32` | the name is `BsplineBasisDerivs[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_basis_f32` | the name is `BsplineBasis[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_derivative_f32` | the name is `BsplineDerivative[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_insert_knot_f32` | the name is `BsplineInsertKnot[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_integral_f32` | the name is `BsplineIntegral[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_interpolate_end_f32` | the name is `BsplineInterpolateEnd[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_interpolate_f32` | the name is `BsplineInterpolate[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_interpolate_knots_f32` | the name is `BsplineInterpolateKnots[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_least_squares_f32` | the name is `BsplineLeastSquares[float32]`; the generic `Float` accepts `float32`. |
| go | `bspline_value_f32` | the name is `BsplineValue[float32]`; the generic `Float` accepts `float32`. |
| go | `covariance_between_cubic_f32` | the name is `CovarianceBetweenCubic[float32]`; the generic `Float` accepts `float32`. |
| go | `covariance_between_linear_f32` | the name is `CovarianceBetweenLinear[float32]`; the generic `Float` accepts `float32`. |
| go | `cubic_eval_f32` | the name is `PiecewiseCubic[float32].Eval`; the generic `Float` accepts `float32`. |
| go | `cubic_integral_f32` | the name is `PiecewiseCubic[float32].Integral`; the generic `Float` accepts `float32`. |
| go | `cubic_u_cov_f32` | the name is `CubicUCov[float32]`; the generic `Float` accepts `float32`. |
| go | `cubic_u_f32` | the name is `CubicU[float32]`; the generic `Float` accepts `float32`. |
| go | `cubic_u_xq_f32` | the name is `CubicUXq[float32]`; the generic `Float` accepts `float32`. |
| go | `cubic_values_sorted_f32` | the name is `CubicValuesSorted[float32]`; the generic `Float` accepts `float32`. |
| go | `derivative_at_f32` | the name is `DerivativeAt[float32]`; the generic `Float` accepts `float32`. |
| go | `derivative_at_u_f32` | the name is `DerivativeAtU[float32]`; the generic `Float` accepts `float32`. |
| go | `derivative_sampled_f32` | the name is `DerivativeSampled[float32]`; the generic `Float` accepts `float32`. |
| go | `derivative_sampled_u_f32` | the name is `DerivativeSampledU[float32]`; the generic `Float` accepts `float32`. |
| go | `fd_stencil_uniform_f32` | the name is `FdStencilUniform[float32]`; the generic `Float` accepts `float32`. |
| go | `fd_weights_all_orders_f32` | the name is `FdWeightsAllOrders[float32]`; the generic `Float` accepts `float32`. |
| go | `fd_weights_f32` | the name is `FdWeights[float32]`; the generic `Float` accepts `float32`. |
| go | `floater_hormann_f32` | the name is `FloaterHormann[float32]`; the generic `Float` accepts `float32`. |
| go | `floater_hormann_weights_f32` | the name is `FloaterHormannWeights[float32]`; the generic `Float` accepts `float32`. |
| go | `idw_value_f32` | the name is `IDWValue[float32]`; the generic `Float` accepts `float32`. |
| go | `influence_weights_cubic_f32` | the name is `InfluenceWeightsCubic[float32]`; the generic `Float` accepts `float32`. |
| go | `influence_weights_linear_f32` | the name is `InfluenceWeightsLinear[float32]`; the generic `Float` accepts `float32`. |
| go | `linear3_f32` | the name is `Linear3[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_eval_f32` | the name is `Linear[float32].Eval`; the generic `Float` accepts `float32`. |
| go | `linear_integral_f32` | the name is `Linear[float32].Integral`; the generic `Float` accepts `float32`. |
| go | `linear_nd_f32` | the name is `LinearND[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_nd_grad_f32` | the name is `LinearNDGrad[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_u_cov_f32` | the name is `LinearUCov[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_u_f32` | the name is `LinearU[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_u_xq_f32` | the name is `LinearUXq[float32]`; the generic `Float` accepts `float32`. |
| go | `linear_values_sorted_f32` | the name is `LinearValuesSorted[float32]`; the generic `Float` accepts `float32`. |
| go | `nearest_nd_f32` | the name is `NearestND[float32]`; the generic `Float` accepts `float32`. |
| go | `noise_gain_f32` | the name is `NoiseGain[float32]`; the generic `Float` accepts `float32`. |
| go | `pchip_u_f32` | the name is `PchipU[float32]`; the generic `Float` accepts `float32`. |
| go | `pchip_u_xq_f32` | the name is `PchipUXq[float32]`; the generic `Float` accepts `float32`. |
| go | `rbf_fit_f32` | the name is `RBFFit[float32]`; the generic `Float` accepts `float32`. |
| go | `rbf_value_f32` | the name is `RBFValue[float32]`; the generic `Float` accepts `float32`. |
| go | `smoothing_spline_gcv_f32` | the name is `SmoothingSplineGcv[float32]`; the generic `Float` accepts `float32`. |
| go | `smoothing_spline_lambda_f32` | the name is `SmoothingSplineLambda[float32]`; the generic `Float` accepts `float32`. |
| go | `smoothing_spline_sse_f32` | the name is `SmoothingSplineSse[float32]`; the generic `Float` accepts `float32`. |
| go | `tricubic_f32` | the name is `Tricubic[float32]`; the generic `Float` accepts `float32`. |
| go | `tricubic_slopes_f32` | the name is `TricubicSlopes[float32]`; the generic `Float` accepts `float32`. |
| java | `aaa_eval_f32` | the name is `aaa_eval` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `aaa_fit_f32` | the name is `aaa_fit` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `akima_slopes_f32` | the name is `akima_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `akima_u_f32` | the name is `akima_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `akima_u_xq_f32` | the name is `akima_u_xq` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `barycentric_rational_derivative_f32` | the name is `barycentric_rational_derivative` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `barycentric_rational_eval_f32` | the name is `barycentric_rational_eval` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bicubic_f32` | the name is `bicubic` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bicubic_slopes_f32` | the name is `bicubic_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bilinear_f32` | the name is `bilinear` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_basis_derivs_f32` | the name is `bspline_basis_derivs` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_basis_f32` | the name is `bspline_basis` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_derivative_f32` | the name is `bspline_derivative` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_insert_knot_f32` | the name is `bspline_insert_knot` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_integral_f32` | the name is `bspline_integral` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_interpolate_end_f32` | the name is `bspline_interpolate_end` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_interpolate_f32` | the name is `bspline_interpolate` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_interpolate_knots_f32` | the name is `bspline_interpolate_knots` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_least_squares_f32` | the name is `bspline_least_squares` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `bspline_value_f32` | the name is `bspline_value` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `check_grid_f32` | the name is `check_grid` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `check_values_f32` | the name is `check_values` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `covariance_between_cubic_f32` | the name is `covariance_between_cubic` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `covariance_between_linear_f32` | the name is `covariance_between_linear` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_eval_f32` | the name is `cubic_eval` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_integral_f32` | the name is `cubic_integral` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_spline_slopes_f32` | the name is `cubic_spline_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_u_cov_f32` | the name is `cubic_u_cov` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_u_f32` | the name is `cubic_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_u_xq_f32` | the name is `cubic_u_xq` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `cubic_values_sorted_f32` | the name is `cubic_values_sorted` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `derivative_at_f32` | the name is `derivative_at` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `derivative_at_u_f32` | the name is `derivative_at_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `derivative_sampled_f32` | the name is `derivative_sampled` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `derivative_sampled_u_f32` | the name is `derivative_sampled_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `fd_stencil_uniform_f32` | the name is `fd_stencil_uniform` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `fd_weights_all_orders_f32` | the name is `fd_weights_all_orders` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `fd_weights_f32` | the name is `fd_weights` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `find_interval_f32` | the name is `find_interval` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `floater_hormann_f32` | the name is `floater_hormann` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `floater_hormann_weights_f32` | the name is `floater_hormann_weights` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `idw_value_f32` | the name is `idw_value` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `influence_weights_cubic_f32` | the name is `influence_weights_cubic` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `influence_weights_linear_f32` | the name is `influence_weights_linear` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear3_f32` | the name is `linear3` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_eval_f32` | the name is `linear_eval` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_integral_f32` | the name is `linear_integral` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_nd_f32` | the name is `linear_nd` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_nd_grad_f32` | the name is `linear_nd_grad` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_u_cov_f32` | the name is `linear_u_cov` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_u_f32` | the name is `linear_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_u_xq_f32` | the name is `linear_u_xq` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `linear_values_sorted_f32` | the name is `linear_values_sorted` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `makima_slopes_f32` | the name is `makima_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `nearest_nd_f32` | the name is `nearest_nd` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `noise_gain_f32` | the name is `noise_gain` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `pchip_slopes_f32` | the name is `pchip_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `pchip_u_f32` | the name is `pchip_u` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `pchip_u_xq_f32` | the name is `pchip_u_xq` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `periodic_spline_slopes_f32` | the name is `periodic_spline_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `rbf_value_f32` | the name is `rbf_value` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `smoothing_spline_gcv_f32` | the name is `smoothing_spline_gcv` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `smoothing_spline_lambda_f32` | the name is `smoothing_spline_lambda` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `smoothing_spline_sse_f32` | the name is `smoothing_spline_sse` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `tricubic_f32` | the name is `tricubic` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| java | `tricubic_slopes_f32` | the name is `tricubic_slopes` in the native dispatcher for the `float[]` overload; `Call.run` appends `_f32`. |
| matlab | `aaa_eval_f32` | the name is `aaa_eval` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `aaa_fit_f32` | the name is `aaa_fit` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `aaa_work_len` | The MEX gateway calls this helper and allocates the AAA work buffer internally; MATLAB callers supply no work slice. |
| matlab | `akima_slopes_f32` | the name is `akima_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `akima_u_f32` | the name is `akima_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `akima_u_xq_f32` | the name is `akima_u_xq` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `barycentric_rational_derivative_f32` | the name is `barycentric_rational_derivative` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `barycentric_rational_eval_f32` | the name is `barycentric_rational_eval` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bicubic_f32` | the name is `bicubic` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bicubic_slopes_f32` | the name is `bicubic_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bilinear_f32` | the name is `bilinear` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_basis_derivs_f32` | the name is `bspline_basis_derivs` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_basis_f32` | the name is `bspline_basis` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_derivative_f32` | the name is `bspline_derivative` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_insert_knot_f32` | the name is `bspline_insert_knot` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_integral_f32` | the name is `bspline_integral` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_interpolate_end_f32` | the name is `bspline_interpolate_end` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_interpolate_f32` | the name is `bspline_interpolate` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_interpolate_knots_f32` | the name is `bspline_interpolate_knots` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_least_squares_f32` | the name is `bspline_least_squares` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_value_f32` | the name is `bspline_value` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `bspline_work_len` | The MEX gateway calls this helper and allocates B-spline work buffers internally; MATLAB callers supply no work slice. |
| matlab | `check_values_f32` | the name is `check_values` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `covariance_between_cubic_f32` | the name is `covariance_between_cubic` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `covariance_between_linear_f32` | the name is `covariance_between_linear` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_eval_f32` | the name is `cubic_eval` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_integral_f32` | the name is `cubic_integral` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_spline_slopes_f32` | the name is `cubic_spline_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_u_cov_f32` | the name is `cubic_u_cov` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_u_f32` | the name is `cubic_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_u_xq_f32` | the name is `cubic_u_xq` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `cubic_values_sorted_f32` | the name is `cubic_values_sorted` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `derivative_at_f32` | the name is `derivative_at` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `derivative_at_u_f32` | the name is `derivative_at_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `derivative_sampled_f32` | the name is `derivative_sampled` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `derivative_sampled_u_f32` | the name is `derivative_sampled_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `fd_stencil_uniform_f32` | the name is `fd_stencil_uniform` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `fd_weights_all_orders_f32` | the name is `fd_weights_all_orders` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `fd_weights_f32` | the name is `fd_weights` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `find_interval_f32` | the name is `find_interval` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `floater_hormann_f32` | the name is `floater_hormann` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `floater_hormann_weights_f32` | the name is `floater_hormann_weights` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `idw_value_f32` | the name is `idw_value` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `influence_weights_cubic_f32` | the name is `influence_weights_cubic` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `influence_weights_linear_f32` | the name is `influence_weights_linear` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear3_f32` | the name is `linear3` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_eval_f32` | the name is `linear_eval` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_integral_f32` | the name is `linear_integral` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_nd_f32` | the name is `linear_nd` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_nd_grad_f32` | the name is `linear_nd_grad` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_u_cov_f32` | the name is `linear_u_cov` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_u_f32` | the name is `linear_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_u_xq_f32` | the name is `linear_u_xq` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `linear_values_sorted_f32` | the name is `linear_values_sorted` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `makima_slopes_f32` | the name is `makima_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `nearest_nd_f32` | the name is `nearest_nd` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `noise_gain_f32` | the name is `noise_gain` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `pchip_slopes_f32` | the name is `pchip_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `pchip_u_f32` | the name is `pchip_u` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `pchip_u_xq_f32` | the name is `pchip_u_xq` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `periodic_spline_slopes_f32` | the name is `periodic_spline_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `rbf_coef_len` | The MEX gateway calls this helper and allocates the complete RBF coefficient vector returned by `rbf_fit`; MATLAB callers supply no output buffer. |
| matlab | `rbf_fit_f32` | the name is `rbf_fit` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `rbf_tail_len` | The MEX gateway allocates the complete RBF coefficient vector using `rm_interp_rbf_coef_len`, including the polynomial tail; MATLAB callers supply no separate tail buffer. |
| matlab | `rbf_value_f32` | the name is `rbf_value` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `rbf_work_len` | The MEX gateway calls this helper and allocates the RBF fit work buffer internally; MATLAB callers supply no work slice. |
| matlab | `smoothing_spline_gcv_f32` | the name is `smoothing_spline_gcv` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `smoothing_spline_lambda_f32` | the name is `smoothing_spline_lambda` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `smoothing_spline_sse_f32` | the name is `smoothing_spline_sse` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `smoothing_spline_work_len` | The MEX gateway calls this helper and allocates smoothing-spline work buffers internally; MATLAB callers supply no work slice. |
| matlab | `tricubic_f32` | the name is `tricubic` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `tricubic_slopes_f32` | the name is `tricubic_slopes` with single-precision inputs; the MEX `SP_FN` macro appends `_f32`. |
| matlab | `tricubic_slopes_len` | The MEX gateway calls this helper and allocates the slopes vector returned by `tricubic_slopes`; MATLAB callers supply no output buffer. |
| perl | `aaa_eval_f32` | the name is `aaa_eval_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `aaa_fit_f32` | the name is `aaa_fit_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `akima_u_f32` | the name is `akima_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `akima_u_xq_f32` | the name is `akima_u_xq_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `barycentric_rational_derivative_f32` | the name is `barycentric_rational_derivative_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `barycentric_rational_eval_f32` | the name is `barycentric_rational_eval_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_basis_derivs_f32` | the name is `bspline_basis_derivs_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_basis_f32` | the name is `bspline_basis_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_derivative_f32` | the name is `bspline_derivative_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_insert_knot_f32` | the name is `bspline_insert_knot_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_integral_f32` | the name is `bspline_integral_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_interpolate_end_f32` | the name is `bspline_interpolate_end_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_interpolate_f32` | the name is `bspline_interpolate_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_interpolate_knots_f32` | the name is `bspline_interpolate_knots_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_least_squares_f32` | the name is `bspline_least_squares_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `bspline_value_f32` | the name is `bspline_value_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `covariance_between_cubic_f32` | the name is `covariance_between_cubic_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `covariance_between_linear_f32` | the name is `covariance_between_linear_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `cubic_eval_f32` | the name is `cubic_eval_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `cubic_integral_f32` | the name is `cubic_integral_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `cubic_u_cov_f32` | the name is `cubic_u_cov_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `cubic_u_f32` | the name is `cubic_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `cubic_u_xq_f32` | the name is `cubic_u_xq_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `derivative_at_f32` | the name is `derivative_at_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `derivative_at_u_f32` | the name is `derivative_at_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `derivative_sampled_f32` | the name is `derivative_sampled_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `derivative_sampled_u_f32` | the name is `derivative_sampled_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `fd_stencil_uniform_f32` | the name is `fd_stencil_uniform_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `fd_weights_all_orders_f32` | the name is `fd_weights_all_orders_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `fd_weights_f32` | the name is `fd_weights_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `floater_hormann_f32` | the name is `floater_hormann_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `floater_hormann_weights_f32` | the name is `floater_hormann_weights_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `idw_value_f32` | the name is `idw_value_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `influence_weights_cubic_f32` | the name is `influence_weights_cubic_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `influence_weights_linear_f32` | the name is `influence_weights_linear_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear3_f32` | the name is `linear3_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_eval_f32` | the name is `linear_eval_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_integral_f32` | the name is `linear_integral_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_nd_f32` | the name is `linear_nd_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_nd_grad_f32` | the name is `linear_nd_grad_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_u_cov_f32` | the name is `linear_u_cov_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_u_f32` | the name is `linear_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `linear_u_xq_f32` | the name is `linear_u_xq_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `nearest_nd_f32` | the name is `nearest_nd_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `noise_gain_f32` | the name is `noise_gain_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `pchip_u_f32` | the name is `pchip_u_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `pchip_u_xq_f32` | the name is `pchip_u_xq_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `rbf_fit_f32` | the name is `rbf_fit_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `rbf_tail_len` | The module sizes and allocates the arrays itself; callers supply no polynomial-tail buffer (perl/t/40-extra.t). |
| perl | `rbf_value_f32` | the name is `rbf_value_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `smoothing_spline_gcv_f32` | the name is `smoothing_spline_gcv_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `smoothing_spline_lambda_f32` | the name is `smoothing_spline_lambda_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `smoothing_spline_sse_f32` | the name is `smoothing_spline_sse_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `tricubic_f32` | the name is `tricubic_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| perl | `tricubic_slopes_f32` | the name is `tricubic_slopes_f32`; `Splines.pm` and `Extra.pm` generate suffixed exports from their function tables. |
| r | `rbf_tail_len` | Length helper; R allocates the coefficient array itself, with no caller-provided polynomial-tail buffer (r/tests/testthat/test-coverage.R). |
| wasm | `aaa_eval_f32` | the name is `f32.aaaEval`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `aaa_fit_f32` | the name is `f32.aaaFit`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `akima_slopes_f32` | the name is `f32.akimaSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `akima_u_f32` | the name is `f32.akimaU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `akima_u_xq_f32` | the name is `f32.akimaUXq`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `barycentric_rational_derivative_f32` | the name is `f32.barycentricRationalDerivative`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `barycentric_rational_eval_f32` | the name is `f32.barycentricRationalEval`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bicubic_f32` | the name is `f32.bicubic`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bicubic_slopes_f32` | the name is `f32.bicubicSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bilinear_f32` | the name is `f32.bilinear`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_basis_derivs_f32` | the name is `f32.bsplineBasisDerivs`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_basis_f32` | the name is `f32.bsplineBasis`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_derivative_f32` | the name is `f32.bsplineDerivative`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_insert_knot_f32` | the name is `f32.bsplineInsertKnot`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_integral_f32` | the name is `f32.bsplineIntegral`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_interpolate_end_f32` | the name is `f32.bsplineInterpolateEnd`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_interpolate_f32` | the name is `f32.bsplineInterpolate`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_interpolate_knots_f32` | the name is `f32.bsplineInterpolateKnots`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_least_squares_f32` | the name is `f32.bsplineLeastSquares`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `bspline_value_f32` | the name is `f32.bsplineValue`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `check_grid_f32` | the name is `f32.checkGrid`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `check_values_f32` | the name is `f32.checkValues`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `covariance_between_cubic_f32` | the name is `f32.covarianceBetweenCubic`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `covariance_between_linear_f32` | the name is `f32.covarianceBetweenLinear`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_eval_f32` | the name is `f32.cubicEval`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_integral_f32` | the name is `f32.cubicIntegral`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_spline_slopes_f32` | the name is `f32.cubicSplineSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_u_cov_f32` | the name is `f32.cubicUCov`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_u_f32` | the name is `f32.cubicU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_u_xq_f32` | the name is `f32.cubicUXq`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `cubic_values_sorted_f32` | the name is `f32.cubicValuesSorted`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `derivative_at_f32` | the name is `f32.derivativeAt`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `derivative_at_u_f32` | the name is `f32.derivativeAtU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `derivative_sampled_f32` | the name is `f32.derivativeSampled`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `derivative_sampled_u_f32` | the name is `f32.derivativeSampledU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `fd_stencil_uniform_f32` | the name is `f32.fdStencilUniform`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `fd_weights_all_orders_f32` | the name is `f32.fdWeightsAllOrders`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `fd_weights_f32` | the name is `f32.fdWeights`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `find_interval_f32` | the name is `f32.findInterval`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `floater_hormann_f32` | the name is `f32.floaterHormann`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `floater_hormann_weights_f32` | the name is `f32.floaterHormannWeights`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `idw_value_f32` | the name is `f32.idwValue`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `influence_weights_cubic_f32` | the name is `f32.influenceWeightsCubic`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `influence_weights_linear_f32` | the name is `f32.influenceWeightsLinear`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear3_f32` | the name is `f32.linear3`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_eval_f32` | the name is `f32.linearEval`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_integral_f32` | the name is `f32.linearIntegral`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_nd_f32` | the name is `f32.linearNd`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_nd_grad_f32` | the name is `f32.linearNdGrad`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_u_cov_f32` | the name is `f32.linearUCov`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_u_f32` | the name is `f32.linearU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_u_xq_f32` | the name is `f32.linearUXq`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `linear_values_sorted_f32` | the name is `f32.linearValuesSorted`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `makima_slopes_f32` | the name is `f32.makimaSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `nearest_nd_f32` | the name is `f32.nearestNd`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `noise_gain_f32` | the name is `f32.noiseGain`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `pchip_slopes_f32` | the name is `f32.pchipSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `pchip_u_f32` | the name is `f32.pchipU`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `pchip_u_xq_f32` | the name is `f32.pchipUXq`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `periodic_spline_slopes_f32` | the name is `f32.periodicSplineSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `rbf_fit_f32` | the name is `f32.rbfFit`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `rbf_value_f32` | the name is `f32.rbfValue`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `smoothing_spline_gcv_f32` | the name is `f32.smoothingSplineGcv`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `smoothing_spline_lambda_f32` | the name is `f32.smoothingSplineLambda`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `smoothing_spline_sse_f32` | the name is `f32.smoothingSplineSse`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `tricubic_f32` | the name is `f32.tricubic`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |
| wasm | `tricubic_slopes_f32` | the name is `f32.tricubicSlopes`; `load` builds the same wrapper methods in the `f64` and `f32` namespaces. |

The ratio and i64 forms of each language come with its own task.

| wasm | check_grid_ratio | the forms of this language come with its own task |
| wasm | check_grid_i64 | the forms of this language come with its own task |
| wasm | check_values_ratio | the forms of this language come with its own task |
| wasm | check_values_i64 | the forms of this language come with its own task |
| wasm | find_interval_ratio | the forms of this language come with its own task |
| wasm | find_interval_i64 | the forms of this language come with its own task |
| python | check_grid_ratio | the forms of this language come with its own task |
| python | check_grid_i64 | the forms of this language come with its own task |
| python | check_values_ratio | the forms of this language come with its own task |
| python | check_values_i64 | the forms of this language come with its own task |
| python | find_interval_ratio | the forms of this language come with its own task |
| python | find_interval_i64 | the forms of this language come with its own task |
| go | check_grid_ratio | the forms of this language come with its own task |
| go | check_grid_i64 | the forms of this language come with its own task |
| go | check_values_ratio | the forms of this language come with its own task |
| go | check_values_i64 | the forms of this language come with its own task |
| go | find_interval_ratio | the forms of this language come with its own task |
| go | find_interval_i64 | the forms of this language come with its own task |
| ada | check_grid_ratio | the forms of this language come with its own task |
| ada | check_grid_i64 | the forms of this language come with its own task |
| ada | check_values_ratio | the forms of this language come with its own task |
| ada | check_values_i64 | the forms of this language come with its own task |
| ada | find_interval_ratio | the forms of this language come with its own task |
| ada | find_interval_i64 | the forms of this language come with its own task |
| r | check_grid_ratio | the forms of this language come with its own task |
| r | check_grid_i64 | the forms of this language come with its own task |
| r | check_values_ratio | the forms of this language come with its own task |
| r | check_values_i64 | the forms of this language come with its own task |
| r | find_interval_ratio | the forms of this language come with its own task |
| r | find_interval_i64 | the forms of this language come with its own task |
| java | check_grid_ratio | the forms of this language come with its own task |
| java | check_grid_i64 | the forms of this language come with its own task |
| java | check_values_ratio | the forms of this language come with its own task |
| java | check_values_i64 | the forms of this language come with its own task |
| java | find_interval_ratio | the forms of this language come with its own task |
| java | find_interval_i64 | the forms of this language come with its own task |
| csharp | check_grid_ratio | the forms of this language come with its own task |
| csharp | check_grid_i64 | the forms of this language come with its own task |
| csharp | check_values_ratio | the forms of this language come with its own task |
| csharp | check_values_i64 | the forms of this language come with its own task |
| csharp | find_interval_ratio | the forms of this language come with its own task |
| csharp | find_interval_i64 | the forms of this language come with its own task |
| fortran | check_grid_ratio | the forms of this language come with its own task |
| fortran | check_grid_i64 | the forms of this language come with its own task |
| fortran | check_values_ratio | the forms of this language come with its own task |
| fortran | check_values_i64 | the forms of this language come with its own task |
| fortran | find_interval_ratio | the forms of this language come with its own task |
| fortran | find_interval_i64 | the forms of this language come with its own task |
| cobol | check_grid_ratio | the forms of this language come with its own task |
| cobol | check_grid_i64 | the forms of this language come with its own task |
| cobol | check_values_ratio | the forms of this language come with its own task |
| cobol | check_values_i64 | the forms of this language come with its own task |
| cobol | find_interval_ratio | the forms of this language come with its own task |
| cobol | find_interval_i64 | the forms of this language come with its own task |
| perl | check_grid_ratio | the forms of this language come with its own task |
| perl | check_grid_i64 | the forms of this language come with its own task |
| perl | check_values_ratio | the forms of this language come with its own task |
| perl | check_values_i64 | the forms of this language come with its own task |
| perl | find_interval_ratio | the forms of this language come with its own task |
| perl | find_interval_i64 | the forms of this language come with its own task |
| matlab | check_grid_ratio | the forms of this language come with its own task |
| matlab | check_grid_i64 | the forms of this language come with its own task |
| matlab | check_values_ratio | the forms of this language come with its own task |
| matlab | check_values_i64 | the forms of this language come with its own task |
| matlab | find_interval_ratio | the forms of this language come with its own task |
| matlab | find_interval_i64 | the forms of this language come with its own task |
| excel | check_grid_ratio | the forms of this language come with its own task |
| excel | check_grid_i64 | the forms of this language come with its own task |
| excel | check_values_ratio | the forms of this language come with its own task |
| excel | check_values_i64 | the forms of this language come with its own task |
| excel | find_interval_ratio | the forms of this language come with its own task |
| excel | find_interval_i64 | the forms of this language come with its own task |
| excel-xll | check_grid_ratio | the forms of this language come with its own task |
| excel-xll | check_grid_i64 | the forms of this language come with its own task |
| excel-xll | check_values_ratio | the forms of this language come with its own task |
| excel-xll | check_values_i64 | the forms of this language come with its own task |
| excel-xll | find_interval_ratio | the forms of this language come with its own task |
| excel-xll | find_interval_i64 | the forms of this language come with its own task |
