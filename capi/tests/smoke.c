/* C99 ABI checks for both floating-point types. */
#include "ricemath_interp.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static int failed;
static void check(const char *name, int condition)
{
    ++checks;
    if (!condition) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(name, condition) check(name, !!(condition))
#define CALL(name, expression) CHECK(name, (expression) == RM_INTERP_OK)
#define DEFINE_FINITE(T, S) static int all_finite##S(const T *array, size_t count) \
{ \
    size_t fi; \
    for (fi = 0; fi < count; ++fi) { \
        if (!isfinite(array[fi])) { return 0; } \
    } \
    return 1; \
}
#define FINITE(S, name, array, count) CHECK(name, all_finite##S(array, count))
static int all_true(const int *flags, size_t count)
{
    size_t k;
    for (k = 0; k < count; ++k) {
        if (!flags[k]) { return 0; }
    }
    return 1;
}
#define ALL(...) all_true((const int[]){__VA_ARGS__}, sizeof((const int[]){__VA_ARGS__}) / sizeof(int))
#define DEFINE_RUN(T, S) static void run##S(void) { \
    const T x[] = {0, 1, 3}; const T y[] = {1, 3, 2}; const T d[] = {2, 0.5, -1}; \
    const T sx[] = {0, 0.5, 2, 3, 4.5}; \
    const T sy[] = {1, -1, 2, 2, 0}; \
    const T periodic_y[] = {1, -1, 2, 2, 1}; \
    const T mono[] = {0, 1, 2}; \
    const T bad_y[] = {1, NAN, 2}; \
    const T t[] = {-0.5, 0, 0.5, 1, 2.5, 3, 3.5}; \
    const T gx[] = {0, 1}; \
    const T gy[] = {0, 2}; \
    const T gz[] = {2, 8, 1, 7}; \
    const T bx[] = {0, 1, 2, 3}; \
    const T by[] = {0, 0.5, 2}; \
    T bz[12]; T work[12]; T slopes[36]; T sd[5]; T out[7]; \
    rm_interp_curve##S curve = {x, y, d, 3, RM_INTERP_EXT_ERROR}; \
    rm_interp_end##S end = {RM_INTERP_END_NOT_A_KNOT, 0.5, -1}; \
    rm_interp_grid2##S grid = {gx, 2, gy, 2, gz}; \
    rm_interp_grid2##S bic = {bx, 4, by, 3, bz}; \
    size_t i; \
    size_t interval = 99; \
    CALL("check_grid" #S, rm_interp_check_grid##S(x, 3, 2, NULL)); \
    CALL("check_values" #S, rm_interp_check_values##S(y, 3, NULL)); \
    CALL("find_interval" #S, rm_interp_find_interval##S(x, 3, 1, &interval, NULL)); \
    CHECK("right interval" #S, interval == 1); \
    CALL("linear_eval" #S, rm_interp_linear_eval##S(&curve, 0.5, out, NULL)); \
    CHECK("linear exact" #S, ALL(out[0] == 2, out[1] == 2)); \
    CALL("linear_integral" #S, rm_interp_linear_integral##S(&curve, 0, 1, out, NULL)); \
    CHECK("integral exact" #S, out[0] == 2); \
    CALL("cubic_eval" #S, rm_interp_cubic_eval##S(&curve, 0.5, out, NULL)); \
    FINITE(S, "cubic outputs" #S, out, 3); \
    CALL("cubic_integral" #S, rm_interp_cubic_integral##S(&curve, 0, 3, out, NULL)); \
    FINITE(S, "cubic integral output" #S, out, 1); \
    for (end.kind = 0; end.kind <= 3; ++end.kind) { \
        CALL("spline slopes" #S, rm_interp_cubic_spline_slopes##S(sx, sy, 5, end, work, sd, NULL)); \
        FINITE(S, "spline output" #S, sd, 5); \
    } \
    CALL("periodic slopes" #S, rm_interp_periodic_spline_slopes##S(sx, periodic_y, 5, work, sd, NULL)); \
    FINITE(S, "periodic output" #S, sd, 5); \
    CALL("pchip slopes" #S, rm_interp_pchip_slopes##S(mono, mono, 3, sd, NULL)); \
    CHECK("pchip exact" #S, ALL(sd[0] == 1, sd[1] == 1, sd[2] == 1)); \
    CALL("akima slopes" #S, rm_interp_akima_slopes##S(sx, sy, 5, sd, NULL)); \
    FINITE(S, "akima output" #S, sd, 5); \
    CALL("makima slopes" #S, rm_interp_makima_slopes##S(sx, sy, 5, sd, NULL)); \
    FINITE(S, "makima output" #S, sd, 5); \
    curve.extrapolate = RM_INTERP_EXT_END_PIECE; \
    CALL("linear batch" #S, rm_interp_linear_values_sorted##S(&curve, t, 7, out, NULL)); \
    FINITE(S, "linear batch output" #S, out, 7); \
    CALL("cubic batch" #S, rm_interp_cubic_values_sorted##S(&curve, t, 7, out, NULL)); \
    FINITE(S, "cubic batch output" #S, out, 7); \
    CALL("bilinear" #S, rm_interp_bilinear##S(&grid, 0.5, 1, RM_INTERP_EXT_ERROR, out, NULL)); \
    CHECK("bilinear exact" #S, ALL(out[0] == (T)4.5, out[1] == -1, out[2] == 3)); \
    for (i = 0; i < 12; ++i) { bz[i] = bx[i / 3] * bx[i / 3] * by[i % 3] + by[i % 3]; } \
    CALL("bicubic slopes" #S, rm_interp_bicubic_slopes##S(&bic, work, slopes, NULL)); \
    FINITE(S, "bicubic slopes output" #S, slopes, 36); \
    CALL("bicubic" #S, rm_interp_bicubic##S(&bic, slopes, 1.5, 1, RM_INTERP_EXT_ERROR, out, NULL)); \
    FINITE(S, "bicubic output" #S, out, 3); \
    curve.extrapolate = RM_INTERP_EXT_ERROR; \
    out[0] = out[1] = out[2] = 99; \
    CHECK("outside status" #S, rm_interp_linear_eval##S(&curve, 4, out, NULL) == RM_INTERP_OUTSIDE_GRID); \
    CHECK("outside unchanged" #S, ALL(out[0] == 99, out[1] == 99, out[2] == 99)); \
    CHECK("cubic outside" #S, rm_interp_cubic_eval##S(&curve, 4, out, NULL) == RM_INTERP_OUTSIDE_GRID); \
    CHECK("cubic unchanged" #S, ALL(out[0] == 99, out[1] == 99, out[2] == 99)); \
    CHECK("integral outside" #S, rm_interp_linear_integral##S(&curve, 0, 4, out, NULL) == RM_INTERP_OUTSIDE_GRID); \
    CHECK("scalar unchanged" #S, out[0] == 99); \
    curve.y = bad_y; \
    CHECK("nan status" #S, rm_interp_linear_eval##S(&curve, 0.5, out, NULL) == 259); \
    curve.y = y; \
    end.kind = 4; \
    CHECK("invalid end" #S, rm_interp_cubic_spline_slopes##S(sx, sy, 5, end, work, sd, NULL) == 1030); \
    CHECK("null out" #S, rm_interp_linear_eval##S(&curve, 0.5, NULL, NULL) == 777); \
    CALL("success" #S, rm_interp_check_values##S(y, 3, NULL)); \
}

#define DEFINE_CODES(T, S) static void codes##S(void) { \
    const T x[] = {0, 1, 2, 3}; T work[4]; T sd[4]; T out[] = {99, 99, 99}; \
    rm_interp_curve##S curve = {x, x, x, 4, RM_INTERP_EXT_ERROR}; \
    rm_interp_grid2##S grid = {x, 2, x, 2, x}; \
    rm_interp_end##S end = {9, 0, 0}; \
    CHECK("grid code" #S, rm_interp_check_grid##S((const T[]){0, 0}, 2, 2, NULL) == 258); \
    CHECK("values code" #S, rm_interp_check_values##S((const T[]){NAN}, 1, NULL) == 259); \
    CHECK("end code" #S, rm_interp_cubic_spline_slopes##S(x, x, 4, end, work, sd, NULL) == 1030); \
    CHECK("work code" #S, rm_interp_cubic_spline_slopes##S(x, x, 4, end, NULL, sd, NULL) == 1289); \
    CHECK("d code" #S, rm_interp_cubic_spline_slopes##S(x, x, 4, end, work, NULL, NULL) == 1545); \
    CHECK("curve code" #S, rm_interp_cubic_eval##S(NULL, 0, out, NULL) == 265); \
    CHECK("t code" #S, rm_interp_cubic_eval##S(&curve, NAN, out, NULL) == 518); \
    curve.extrapolate = 5; \
    CHECK("curve extrapolate code" #S, rm_interp_cubic_eval##S(&curve, 0, out, NULL) == 262); \
    CHECK("px code" #S, rm_interp_bilinear##S(&grid, NAN, 0, 0, out, NULL) == 518); \
    CHECK("py code" #S, rm_interp_bilinear##S(&grid, 0, NAN, 0, out, NULL) == 774); \
    CHECK("grid extrapolate code" #S, rm_interp_bilinear##S(&grid, 0, 0, 5, out, NULL) == 1030); \
    CHECK("errors unchanged" #S, ALL(out[0] == 99, out[1] == 99, out[2] == 99)); \
}

DEFINE_CODES(double, )
DEFINE_CODES(float, _f32)

DEFINE_FINITE(double, )
DEFINE_FINITE(float, _f32)
DEFINE_RUN(double, )
DEFINE_RUN(float, _f32)

static void details(void)
{
    const double bad[] = {NAN};
    const double x[] = {0, 1};
    double work[2];
    double d[2];
    rm_interp_end end = {9, 0, 0};
    rm_interp_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    size_t i;
    CHECK("detail size", sizeof(rm_interp_error_detail) == 208);
    CHECK("detail code offset", offsetof(rm_interp_error_detail, code) == 0);
    CHECK("detail set offset", offsetof(rm_interp_error_detail, set) == 4);
    CHECK("detail expected offset", offsetof(rm_interp_error_detail, expected) == 8);
    CHECK("detail found offset", offsetof(rm_interp_error_detail, found) == 16);
    CHECK("detail index offset", offsetof(rm_interp_error_detail, index) == 24);
    CHECK("detail expected value offset", offsetof(rm_interp_error_detail, expected_value) == 32);
    CHECK("detail found value offset", offsetof(rm_interp_error_detail, found_value) == 40);
    CHECK("detail field offset", offsetof(rm_interp_error_detail, field) == 48);
    CHECK("detail reason offset", offsetof(rm_interp_error_detail, reason) == 80);
    memset(&detail, 0xA5, sizeof(detail));
    CHECK("detail values code", rm_interp_check_values(bad, 1, &detail) == 259);
    CHECK("detail values", ALL(detail.code == 259, strcmp(detail.field, "y") == 0,
          detail.index == 0, detail.set == RM_INTERP_DETAIL_INDEX));
    CHECK("detail end code", rm_interp_cubic_spline_slopes(x, x, 2, end, work, d, &detail) == 1030);
    CHECK("detail end", ALL(detail.code == 1030, strcmp(detail.field, "end") == 0,
          strcmp(detail.reason, "kind must be 0 to 3") == 0));
    CALL("detail success", rm_interp_check_values(x, 2, &detail));
    for (i = 0; i < sizeof(detail); ++i) { CHECK("detail cleared", bytes[i] == 0); }
}

int main(void)
{
    const char *names[] = {"ok", "too_few_points", "not_increasing", "not_finite",
        "length_mismatch", "buffer_too_short", "invalid_input", "outside_grid",
        "out_of_range", "null_pointer", "panic", "unknown_error"};
    size_t status;
    CHECK("end size", sizeof(rm_interp_end) == 24);
    CHECK("end left offset", offsetof(rm_interp_end, left) == 8);
    CHECK("end f32 size", sizeof(rm_interp_end_f32) == 12);
    CHECK("end f32 left offset", offsetof(rm_interp_end_f32, left) == 4);
    details();
    run();
    run_f32();
    codes();
    codes_f32();
    for (status = 0; status < 12; ++status) {
        CHECK("kind", rm_interp_error_kind((int32_t)status + 256) == (int32_t)status);
        CHECK("kind name", strcmp(rm_interp_error_kind_name((int32_t)status), names[status]) == 0);
        CHECK("encoded name", strcmp(rm_interp_error_kind_name((int32_t)status + 256), names[status]) == 0);
        CHECK("status name", strcmp(rm_interp_status_name((int32_t)status), names[status]) == 0);
    }
    CHECK("513 kind", rm_interp_error_kind(513) == 1);
    CHECK("unknown kind", strcmp(rm_interp_error_kind_name(99), "unknown") == 0);
    CHECK("unknown status", strcmp(rm_interp_status_name(99), "unknown") == 0);
    CHECK("version", rm_interp_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
