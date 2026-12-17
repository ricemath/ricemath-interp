!> Raw iso_c_binding interfaces of the C library (header capi/include/ricemath_interp.h).
!> Most callers use the module ricemath_interp instead.
module ricemath_interp_c
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_INTERP_OK = 0
  integer(c_int32_t), parameter :: RM_INTERP_TOO_FEW_POINTS = 1
  integer(c_int32_t), parameter :: RM_INTERP_NOT_INCREASING = 2
  integer(c_int32_t), parameter :: RM_INTERP_NOT_FINITE = 3
  integer(c_int32_t), parameter :: RM_INTERP_LENGTH_MISMATCH = 4
  integer(c_int32_t), parameter :: RM_INTERP_BUFFER_TOO_SHORT = 5
  integer(c_int32_t), parameter :: RM_INTERP_INVALID_INPUT = 6
  integer(c_int32_t), parameter :: RM_INTERP_OUTSIDE_GRID = 7
  integer(c_int32_t), parameter :: RM_INTERP_OUT_OF_RANGE = 8
  integer(c_int32_t), parameter :: RM_INTERP_NULL_POINTER = 9
  integer(c_int32_t), parameter :: RM_INTERP_PANIC = 10
  integer(c_int32_t), parameter :: RM_INTERP_UNKNOWN_ERROR = 11
  integer(c_int32_t), parameter :: RM_INTERP_EXT_ERROR = 0
  integer(c_int32_t), parameter :: RM_INTERP_EXT_END_PIECE = 1
  integer(c_int32_t), parameter :: RM_INTERP_END_NOT_A_KNOT = 0
  integer(c_int32_t), parameter :: RM_INTERP_END_NATURAL = 1
  integer(c_int32_t), parameter :: RM_INTERP_END_CLAMPED = 2
  integer(c_int32_t), parameter :: RM_INTERP_END_SECOND_DERIVATIVE = 3

  type, bind(c) :: rm_interp_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type

  type, bind(c) :: rm_interp_curve
    type(c_ptr) :: x, y, d
    integer(c_size_t) :: n
    integer(c_int32_t) :: extrapolate
  end type
  type, bind(c) :: rm_interp_end
    integer(c_int32_t) :: kind
    real(c_double) :: left, right
  end type
  type, bind(c) :: rm_interp_grid2
    type(c_ptr) :: x
    integer(c_size_t) :: nx
    type(c_ptr) :: y
    integer(c_size_t) :: ny
    type(c_ptr) :: z
  end type
  type, bind(c) :: rm_interp_curve_f32
    type(c_ptr) :: x, y, d
    integer(c_size_t) :: n
    integer(c_int32_t) :: extrapolate
  end type
  type, bind(c) :: rm_interp_end_f32
    integer(c_int32_t) :: kind
    real(c_float) :: left, right
  end type
  type, bind(c) :: rm_interp_grid2_f32
    type(c_ptr) :: x
    integer(c_size_t) :: nx
    type(c_ptr) :: y
    integer(c_size_t) :: ny
    type(c_ptr) :: z
  end type

  interface
    ! ---- double precision: slopes ----
    function rm_interp_cubic_spline_slopes(x, y, n, end, work, d, detail) bind(c, name="rm_interp_cubic_spline_slopes")
      import
      type(c_ptr), value :: x, y, work, d, detail
      integer(c_size_t), value :: n
      type(rm_interp_end), value :: end
      integer(c_int32_t) :: rm_interp_cubic_spline_slopes
    end function
    function rm_interp_periodic_spline_slopes(x, y, n, work, d, detail) bind(c, name="rm_interp_periodic_spline_slopes")
      import
      type(c_ptr), value :: x, y, work, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_periodic_spline_slopes
    end function
    function rm_interp_pchip_slopes(x, y, n, d, detail) bind(c, name="rm_interp_pchip_slopes")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_pchip_slopes
    end function
    function rm_interp_akima_slopes(x, y, n, d, detail) bind(c, name="rm_interp_akima_slopes")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_akima_slopes
    end function
    function rm_interp_makima_slopes(x, y, n, d, detail) bind(c, name="rm_interp_makima_slopes")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_makima_slopes
    end function
    ! ---- single precision: slopes ----
    function rm_interp_cubic_spline_slopes_f32(x, y, n, end, work, d, detail) bind(c, name="rm_interp_cubic_spline_slopes_f32")
      import
      type(c_ptr), value :: x, y, work, d, detail
      integer(c_size_t), value :: n
      type(rm_interp_end_f32), value :: end
      integer(c_int32_t) :: rm_interp_cubic_spline_slopes_f32
    end function
    function rm_interp_periodic_spline_slopes_f32(x, y, n, work, d, detail) bind(c, name="rm_interp_periodic_spline_slopes_f32")
      import
      type(c_ptr), value :: x, y, work, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_periodic_spline_slopes_f32
    end function
    function rm_interp_pchip_slopes_f32(x, y, n, d, detail) bind(c, name="rm_interp_pchip_slopes_f32")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_pchip_slopes_f32
    end function
    function rm_interp_akima_slopes_f32(x, y, n, d, detail) bind(c, name="rm_interp_akima_slopes_f32")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_akima_slopes_f32
    end function
    function rm_interp_makima_slopes_f32(x, y, n, d, detail) bind(c, name="rm_interp_makima_slopes_f32")
      import
      type(c_ptr), value :: x, y, d, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_makima_slopes_f32
    end function

    ! ---- double precision: grid, values, evaluation ----
    function rm_interp_check_grid(x, n, min_points, detail) bind(c, name="rm_interp_check_grid")
      import
      type(c_ptr), value :: x, detail
      integer(c_size_t), value :: n, min_points
      integer(c_int32_t) :: rm_interp_check_grid
    end function
    function rm_interp_check_values(v, n, detail) bind(c, name="rm_interp_check_values")
      import
      type(c_ptr), value :: v, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_check_values
    end function
    function rm_interp_find_interval(x, n, t, out, detail) bind(c, name="rm_interp_find_interval")
      import
      type(c_ptr), value :: x, out, detail
      integer(c_size_t), value :: n
      real(c_double), value :: t
      integer(c_int32_t) :: rm_interp_find_interval
    end function
    function rm_interp_linear_eval(curve, t, out, detail) bind(c, name="rm_interp_linear_eval")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_double), value :: t
      integer(c_int32_t) :: rm_interp_linear_eval
    end function
    function rm_interp_linear_integral(curve, a, b, out, detail) bind(c, name="rm_interp_linear_integral")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_double), value :: a, b
      integer(c_int32_t) :: rm_interp_linear_integral
    end function
    function rm_interp_cubic_eval(curve, t, out, detail) bind(c, name="rm_interp_cubic_eval")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_double), value :: t
      integer(c_int32_t) :: rm_interp_cubic_eval
    end function
    function rm_interp_cubic_integral(curve, a, b, out, detail) bind(c, name="rm_interp_cubic_integral")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_double), value :: a, b
      integer(c_int32_t) :: rm_interp_cubic_integral
    end function

    ! ---- single precision: grid, values, evaluation ----
    function rm_interp_check_grid_f32(x, n, min_points, detail) bind(c, name="rm_interp_check_grid_f32")
      import
      type(c_ptr), value :: x, detail
      integer(c_size_t), value :: n, min_points
      integer(c_int32_t) :: rm_interp_check_grid_f32
    end function
    function rm_interp_check_values_f32(v, n, detail) bind(c, name="rm_interp_check_values_f32")
      import
      type(c_ptr), value :: v, detail
      integer(c_size_t), value :: n
      integer(c_int32_t) :: rm_interp_check_values_f32
    end function
    function rm_interp_find_interval_f32(x, n, t, out, detail) bind(c, name="rm_interp_find_interval_f32")
      import
      type(c_ptr), value :: x, out, detail
      integer(c_size_t), value :: n
      real(c_float), value :: t
      integer(c_int32_t) :: rm_interp_find_interval_f32
    end function
    function rm_interp_linear_eval_f32(curve, t, out, detail) bind(c, name="rm_interp_linear_eval_f32")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_float), value :: t
      integer(c_int32_t) :: rm_interp_linear_eval_f32
    end function
    function rm_interp_linear_integral_f32(curve, a, b, out, detail) bind(c, name="rm_interp_linear_integral_f32")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_float), value :: a, b
      integer(c_int32_t) :: rm_interp_linear_integral_f32
    end function
    function rm_interp_cubic_eval_f32(curve, t, out, detail) bind(c, name="rm_interp_cubic_eval_f32")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_float), value :: t
      integer(c_int32_t) :: rm_interp_cubic_eval_f32
    end function
    function rm_interp_cubic_integral_f32(curve, a, b, out, detail) bind(c, name="rm_interp_cubic_integral_f32")
      import
      type(c_ptr), value :: curve, out, detail
      real(c_float), value :: a, b
      integer(c_int32_t) :: rm_interp_cubic_integral_f32
    end function

    ! ---- names and version ----
    function rm_interp_error_kind(code) bind(c, name="rm_interp_error_kind")
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: rm_interp_error_kind
    end function
    function rm_interp_error_kind_name(code) bind(c, name="rm_interp_error_kind_name")
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: rm_interp_error_kind_name
    end function
    function rm_interp_status_name(status) bind(c, name="rm_interp_status_name")
      import
      integer(c_int32_t), value :: status
      type(c_ptr) :: rm_interp_status_name
    end function
    function rm_interp_version() bind(c, name="rm_interp_version")
      import
      type(c_ptr) :: rm_interp_version
    end function

    ! ---- double precision: batches and two dimensions ----
    function rm_interp_linear_values_sorted(curve, t, m, out, detail) bind(c, name="rm_interp_linear_values_sorted")
      import
      type(c_ptr), value :: curve, t, out, detail
      integer(c_size_t), value :: m
      integer(c_int32_t) :: rm_interp_linear_values_sorted
    end function
    function rm_interp_cubic_values_sorted(curve, t, m, out, detail) bind(c, name="rm_interp_cubic_values_sorted")
      import
      type(c_ptr), value :: curve, t, out, detail
      integer(c_size_t), value :: m
      integer(c_int32_t) :: rm_interp_cubic_values_sorted
    end function
    function rm_interp_bilinear(grid, px, py, extrapolate, out, detail) bind(c, name="rm_interp_bilinear")
      import
      type(c_ptr), value :: grid, out, detail
      real(c_double), value :: px, py
      integer(c_int32_t), value :: extrapolate
      integer(c_int32_t) :: rm_interp_bilinear
    end function
    function rm_interp_bicubic_slopes(grid, work, slopes, detail) bind(c, name="rm_interp_bicubic_slopes")
      import
      type(c_ptr), value :: grid, work, slopes, detail
      integer(c_int32_t) :: rm_interp_bicubic_slopes
    end function
    function rm_interp_bicubic(grid, slopes, px, py, extrapolate, out, detail) bind(c, name="rm_interp_bicubic")
      import
      type(c_ptr), value :: grid, slopes, out, detail
      real(c_double), value :: px, py
      integer(c_int32_t), value :: extrapolate
      integer(c_int32_t) :: rm_interp_bicubic
    end function

    ! ---- single precision: batches and two dimensions ----
    function rm_interp_linear_values_sorted_f32(curve, t, m, out, detail) bind(c, name="rm_interp_linear_values_sorted_f32")
      import
      type(c_ptr), value :: curve, t, out, detail
      integer(c_size_t), value :: m
      integer(c_int32_t) :: rm_interp_linear_values_sorted_f32
    end function
    function rm_interp_cubic_values_sorted_f32(curve, t, m, out, detail) bind(c, name="rm_interp_cubic_values_sorted_f32")
      import
      type(c_ptr), value :: curve, t, out, detail
      integer(c_size_t), value :: m
      integer(c_int32_t) :: rm_interp_cubic_values_sorted_f32
    end function
    function rm_interp_bilinear_f32(grid, px, py, extrapolate, out, detail) bind(c, name="rm_interp_bilinear_f32")
      import
      type(c_ptr), value :: grid, out, detail
      real(c_float), value :: px, py
      integer(c_int32_t), value :: extrapolate
      integer(c_int32_t) :: rm_interp_bilinear_f32
    end function
    function rm_interp_bicubic_slopes_f32(grid, work, slopes, detail) bind(c, name="rm_interp_bicubic_slopes_f32")
      import
      type(c_ptr), value :: grid, work, slopes, detail
      integer(c_int32_t) :: rm_interp_bicubic_slopes_f32
    end function
    function rm_interp_bicubic_f32(grid, slopes, px, py, extrapolate, out, detail) bind(c, name="rm_interp_bicubic_f32")
      import
      type(c_ptr), value :: grid, slopes, out, detail
      real(c_float), value :: px, py
      integer(c_int32_t), value :: extrapolate
      integer(c_int32_t) :: rm_interp_bicubic_f32
    end function
  end interface
end module ricemath_interp_c
