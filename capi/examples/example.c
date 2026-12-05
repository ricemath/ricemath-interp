/* Build and run instructions: docs/c-api.md. */
#include "ricemath_interp.h"
#include <stdio.h>

#define OK(call) do { if ((call) != RM_INTERP_OK) return 1; } while (0)

static int report_outside(const rm_interp_curve *curve)
{
    double out[3];
    rm_interp_error_detail detail;
    int32_t status = rm_interp_cubic_eval(curve, 5, out, &detail);
    printf("outside: code=%d kind=%d %s position=%d\n", (int)status,
           (int)rm_interp_error_kind(status), rm_interp_error_kind_name(status),
           (int)((status >> 8) - 1));
    printf("outside detail: code=%d field=%s reason=%s\n",
           (int)detail.code, detail.field, detail.reason);
    return 0;
}

int main(void)
{
    const double x[] = {0, 1, 2, 4};
    const double y[] = {1, 3, 2, 5};
    const double t[] = {0.5, 1.5, 3};
    const double gx[] = {0, 1};
    const double gy[] = {0, 2};
    const double z[] = {2, 8, 1, 7};
    const float xf[] = {0, 1, 2, 4};
    const float yf[] = {1, 3, 2, 5};
    double work[4];
    double d[4];
    double out[3];
    double integral;
    float df[4];
    rm_interp_end end = {RM_INTERP_END_NOT_A_KNOT, 0, 0};
    rm_interp_curve curve = {x, y, d, 4, RM_INTERP_EXT_ERROR};
    rm_interp_grid2 grid = {gx, 2, gy, 2, z};

    OK(rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL));
    printf("spline slopes: %.15g %.15g %.15g %.15g\n", d[0], d[1], d[2], d[3]);
    OK(rm_interp_cubic_eval(&curve, 3, out, NULL));
    printf("cubic value, d1, d2: %.15g %.15g %.15g\n", out[0], out[1], out[2]);
    OK(rm_interp_cubic_integral(&curve, 0, 4, &integral, NULL));
    printf("cubic integral: %.15g\n", integral);
    OK(rm_interp_pchip_slopes_f32(xf, yf, 4, df, NULL));
    printf("pchip f32 slopes: %.6g %.6g %.6g %.6g\n", (double)df[0], (double)df[1], (double)df[2], (double)df[3]);
    OK(rm_interp_linear_values_sorted(&curve, t, 3, out, NULL));
    printf("linear values: %.15g %.15g %.15g\n", out[0], out[1], out[2]);
    OK(rm_interp_bilinear(&grid, 0.5, 1, RM_INTERP_EXT_ERROR, out, NULL));
    printf("bilinear value, dx, dy: %.15g %.15g %.15g\n", out[0], out[1], out[2]);
    return report_outside(&curve);
}
