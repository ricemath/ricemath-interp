import { load } from "../../wasm/js/interp.js";
import * as functions from "./functions.ts";
import * as rational from "./rational.ts";
import * as aaa from "./rational_aaa.ts";
import * as splines from "./splines.ts";
import * as derivatives from "./uncertainty.ts";
import { setEngine, setErrorFactory } from "./engine.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  CHECK_GRID: functions.check_grid,
  CHECK_VALUES: functions.check_values,
  FIND_INTERVAL: functions.find_interval,
  AKIMA_SLOPES: functions.akima_slopes,
  MAKIMA_SLOPES: functions.makima_slopes,
  PCHIP_SLOPES: functions.pchip_slopes,
  PERIODIC_SPLINE_SLOPES: functions.periodic_spline_slopes,
  CUBIC_SPLINE_SLOPES: functions.cubic_spline_slopes,
  BICUBIC_SLOPES: functions.bicubic_slopes,
  BILINEAR: functions.bilinear,
  BICUBIC: functions.bicubic,
  LINEAR_EVAL: functions.linear_eval,
  LINEAR_INTEGRAL: functions.linear_integral,
  LINEAR_VALUES_SORTED: functions.linear_values_sorted,
  CUBIC_EVAL: functions.cubic_eval,
  CUBIC_INTEGRAL: functions.cubic_integral,
  CUBIC_VALUES_SORTED: functions.cubic_values_sorted,
  LINEAR_ND: functions.linear_nd,
  LINEAR_ND_GRAD: functions.linear_nd_grad,
  NEAREST_ND: functions.nearest_nd,
  LINEAR3: functions.linear3,
  TRICUBIC_SLOPES: functions.tricubic_slopes,
  TRICUBIC: functions.tricubic,
  RBF_FIT: functions.rbf_fit,
  RBF_VALUE: functions.rbf_value,
  IDW_VALUE: functions.idw_value,
  BSPLINE_BASIS: splines.bspline_basis,
  BSPLINE_BASIS_DERIVS: splines.bspline_basis_derivs,
  BSPLINE_VALUE: splines.bspline_value,
  BSPLINE_DERIVATIVE: splines.bspline_derivative,
  BSPLINE_INTEGRAL: splines.bspline_integral,
  BSPLINE_INSERT_KNOT: splines.bspline_insert_knot,
  BSPLINE_INTERPOLATE_KNOTS: splines.bspline_interpolate_knots,
  BSPLINE_INTERPOLATE: splines.bspline_interpolate,
  BSPLINE_INTERPOLATE_END: splines.bspline_interpolate_end,
  BSPLINE_LEAST_SQUARES: splines.bspline_least_squares,
  SMOOTHING_SPLINE_LAMBDA: splines.smoothing_spline_lambda,
  SMOOTHING_SPLINE_SSE: splines.smoothing_spline_sse,
  SMOOTHING_SPLINE_GCV: splines.smoothing_spline_gcv,
  FLOATER_HORMANN_WEIGHTS: rational.floater_hormann_weights,
  BARYCENTRIC_RATIONAL_EVAL: rational.barycentric_rational_eval,
  BARYCENTRIC_RATIONAL_DERIVATIVE: rational.barycentric_rational_derivative,
  FLOATER_HORMANN: rational.floater_hormann,
  AAA_FIT: aaa.aaa_fit,
  AAA_EVAL: aaa.aaa_eval,
  FD_WEIGHTS: derivatives.fd_weights,
  INTERPOLATE_U: derivatives.interpolate_u,
  FD_WEIGHTS_ALL_ORDERS: derivatives.fd_weights_all_orders,
  FD_STENCIL_UNIFORM: derivatives.fd_stencil_uniform,
  DERIVATIVE_SAMPLED: derivatives.derivative_sampled,
  DERIVATIVE_SAMPLED_U: derivatives.derivative_sampled_u,
  DERIVATIVE_AT: derivatives.derivative_at,
  DERIVATIVE_AT_U: derivatives.derivative_at_u,
  NOISE_GAIN: derivatives.noise_gain,
  INFLUENCE_WEIGHTS_LINEAR: derivatives.influence_weights_linear,
  INFLUENCE_WEIGHTS_CUBIC: derivatives.influence_weights_cubic,
  LINEAR_U_COV: derivatives.linear_u_cov,
  LINEAR_U_XQ: derivatives.linear_u_xq,
  COVARIANCE_BETWEEN_LINEAR: derivatives.covariance_between_linear,
  CUBIC_U_COV: derivatives.cubic_u_cov,
  CUBIC_U_XQ: derivatives.cubic_u_xq,
  COVARIANCE_BETWEEN_CUBIC: derivatives.covariance_between_cubic,
  PCHIP_U_XQ: derivatives.pchip_u_xq,
  AKIMA_U_XQ: derivatives.akima_u_xq,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_interp_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`WebAssembly request failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory(
    (code, message): Error =>
      new CustomFunctions.Error(
        {
          "#NUM!": codes.invalidNumber,
          "#N/A": codes.notAvailable,
          "#VALUE!": codes.invalidValue,
        }[code],
        message,
      ),
  );
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
