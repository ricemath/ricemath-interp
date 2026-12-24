!> B-splines and smoothing splines for Fortran: raw C interfaces and thin wrappers.
!> Double precision names are rm_<name>; single precision names end in _f32.
!> Each function returns a status (0 is success; see rm_status_message in ricemath_interp).
!> Arrays are plain Fortran arrays. A span index counts from 1. Work arrays are made inside.
!> Sizes: a spline of degree k with n coefficients has n + k + 1 knots. Not-a-knot interpolation
!> has n coefficients; natural and clamped ends have n + k - 1 coefficients and n + 2k knots.
module ricemath_interp_splines
  use, intrinsic :: iso_c_binding
  implicit none
  private

  public :: rm_bspline_basis, rm_bspline_basis_f32
  public :: rm_bspline_basis_derivs, rm_bspline_basis_derivs_f32
  public :: rm_bspline_value, rm_bspline_value_f32
  public :: rm_bspline_derivative, rm_bspline_derivative_f32
  public :: rm_bspline_integral, rm_bspline_integral_f32
  public :: rm_bspline_insert_knot, rm_bspline_insert_knot_f32
  public :: rm_bspline_interpolate_knots, rm_bspline_interpolate_knots_f32
  public :: rm_bspline_interpolate, rm_bspline_interpolate_f32
  public :: rm_bspline_interpolate_end, rm_bspline_interpolate_end_f32
  public :: rm_bspline_least_squares, rm_bspline_least_squares_f32
  public :: rm_smoothing_spline_lambda, rm_smoothing_spline_lambda_f32
  public :: rm_smoothing_spline_sse, rm_smoothing_spline_sse_f32
  public :: rm_smoothing_spline_gcv, rm_smoothing_spline_gcv_f32
  public :: rm_bspline_work_len, rm_smoothing_spline_work_len

  interface
    function rm_interp_bspline_work_len(n_coef, k) bind(c, name="rm_interp_bspline_work_len")
      import
      integer(c_size_t), value :: n_coef, k
      integer(c_size_t) :: rm_interp_bspline_work_len
    end function
    function rm_interp_smoothing_spline_work_len(n) bind(c, name="rm_interp_smoothing_spline_work_len")
      import
      integer(c_size_t), value :: n
      integer(c_size_t) :: rm_interp_smoothing_spline_work_len
    end function
    function rm_interp_bspline_basis(t, nt, k, x, out, nout, span, detail) bind(c, name="rm_interp_bspline_basis")
      import
      type(c_ptr), value :: t, out, span, detail
      integer(c_size_t), value :: nt, k, nout
      real(c_double), value :: x
      integer(c_int32_t) :: rm_interp_bspline_basis
    end function
    function rm_interp_bspline_basis_derivs(t, nt, k, x, order, out, nout, span, detail) bind(c, name="rm_interp_bspline_basis_derivs")
      import
      type(c_ptr), value :: t, out, span, detail
      integer(c_size_t), value :: nt, k, order, nout
      real(c_double), value :: x
      integer(c_int32_t) :: rm_interp_bspline_basis_derivs
    end function
    function rm_interp_bspline_value(t, nt, c, nc, k, x, out, detail) bind(c, name="rm_interp_bspline_value")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k
      real(c_double), value :: x
      integer(c_int32_t) :: rm_interp_bspline_value
    end function
    function rm_interp_bspline_derivative(t, nt, c, nc, k, x, order, ext, out, detail) bind(c, name="rm_interp_bspline_derivative")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k, order
      real(c_double), value :: x
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_bspline_derivative
    end function
    function rm_interp_bspline_integral(t, nt, c, nc, k, a, b, out, detail) bind(c, name="rm_interp_bspline_integral")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k
      real(c_double), value :: a, b
      integer(c_int32_t) :: rm_interp_bspline_integral
    end function
    function rm_interp_bspline_insert_knot(t, nt, c, nc, k, x, t_out, nt_out, c_out, nc_out, detail) bind(c, name="rm_interp_bspline_insert_knot")
      import
      type(c_ptr), value :: t, c, t_out, c_out, detail
      integer(c_size_t), value :: nt, nc, k, nt_out, nc_out
      real(c_double), value :: x
      integer(c_int32_t) :: rm_interp_bspline_insert_knot
    end function
    function rm_interp_bspline_interpolate_knots(t, nt, x, y, n, k, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate_knots")
      import
      type(c_ptr), value :: t, x, y, c, work, detail
      integer(c_size_t), value :: nt, n, k, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_interpolate_knots
    end function
    function rm_interp_bspline_interpolate(x, y, n, k, t, nt, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate")
      import
      type(c_ptr), value :: x, y, t, c, work, detail
      integer(c_size_t), value :: n, k, nt, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_interpolate
    end function
    function rm_interp_bspline_interpolate_end(x, y, n, k, end, left, right, nend, t, nt, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate_end")
      import
      type(c_ptr), value :: x, y, left, right, t, c, work, detail
      integer(c_size_t), value :: n, k, nend, nt, nc, nwork
      integer(c_int32_t), value :: end
      integer(c_int32_t) :: rm_interp_bspline_interpolate_end
    end function
    function rm_interp_bspline_least_squares(t, nt, x, y, n, k, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_least_squares")
      import
      type(c_ptr), value :: t, x, y, c, work, detail
      integer(c_size_t), value :: nt, n, k, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_least_squares
    end function
    function rm_interp_smoothing_spline_lambda(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_lambda")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_double), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_lambda
    end function
    function rm_interp_smoothing_spline_sse(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_sse")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_double), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_sse
    end function
    function rm_interp_smoothing_spline_gcv(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_gcv")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_double), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_gcv
    end function
    function rm_interp_bspline_basis_f32(t, nt, k, x, out, nout, span, detail) bind(c, name="rm_interp_bspline_basis_f32")
      import
      type(c_ptr), value :: t, out, span, detail
      integer(c_size_t), value :: nt, k, nout
      real(c_float), value :: x
      integer(c_int32_t) :: rm_interp_bspline_basis_f32
    end function
    function rm_interp_bspline_basis_derivs_f32(t, nt, k, x, order, out, nout, span, detail) bind(c, name="rm_interp_bspline_basis_derivs_f32")
      import
      type(c_ptr), value :: t, out, span, detail
      integer(c_size_t), value :: nt, k, order, nout
      real(c_float), value :: x
      integer(c_int32_t) :: rm_interp_bspline_basis_derivs_f32
    end function
    function rm_interp_bspline_value_f32(t, nt, c, nc, k, x, out, detail) bind(c, name="rm_interp_bspline_value_f32")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k
      real(c_float), value :: x
      integer(c_int32_t) :: rm_interp_bspline_value_f32
    end function
    function rm_interp_bspline_derivative_f32(t, nt, c, nc, k, x, order, ext, out, detail) bind(c, name="rm_interp_bspline_derivative_f32")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k, order
      real(c_float), value :: x
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_bspline_derivative_f32
    end function
    function rm_interp_bspline_integral_f32(t, nt, c, nc, k, a, b, out, detail) bind(c, name="rm_interp_bspline_integral_f32")
      import
      type(c_ptr), value :: t, c, out, detail
      integer(c_size_t), value :: nt, nc, k
      real(c_float), value :: a, b
      integer(c_int32_t) :: rm_interp_bspline_integral_f32
    end function
    function rm_interp_bspline_insert_knot_f32(t, nt, c, nc, k, x, t_out, nt_out, c_out, nc_out, detail) bind(c, name="rm_interp_bspline_insert_knot_f32")
      import
      type(c_ptr), value :: t, c, t_out, c_out, detail
      integer(c_size_t), value :: nt, nc, k, nt_out, nc_out
      real(c_float), value :: x
      integer(c_int32_t) :: rm_interp_bspline_insert_knot_f32
    end function
    function rm_interp_bspline_interpolate_knots_f32(t, nt, x, y, n, k, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate_knots_f32")
      import
      type(c_ptr), value :: t, x, y, c, work, detail
      integer(c_size_t), value :: nt, n, k, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_interpolate_knots_f32
    end function
    function rm_interp_bspline_interpolate_f32(x, y, n, k, t, nt, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate_f32")
      import
      type(c_ptr), value :: x, y, t, c, work, detail
      integer(c_size_t), value :: n, k, nt, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_interpolate_f32
    end function
    function rm_interp_bspline_interpolate_end_f32(x, y, n, k, end, left, right, nend, t, nt, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_interpolate_end_f32")
      import
      type(c_ptr), value :: x, y, left, right, t, c, work, detail
      integer(c_size_t), value :: n, k, nend, nt, nc, nwork
      integer(c_int32_t), value :: end
      integer(c_int32_t) :: rm_interp_bspline_interpolate_end_f32
    end function
    function rm_interp_bspline_least_squares_f32(t, nt, x, y, n, k, c, nc, work, nwork, detail) bind(c, name="rm_interp_bspline_least_squares_f32")
      import
      type(c_ptr), value :: t, x, y, c, work, detail
      integer(c_size_t), value :: nt, n, k, nc, nwork
      integer(c_int32_t) :: rm_interp_bspline_least_squares_f32
    end function
    function rm_interp_smoothing_spline_lambda_f32(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_lambda_f32")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_float), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_lambda_f32
    end function
    function rm_interp_smoothing_spline_sse_f32(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_sse_f32")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_float), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_sse_f32
    end function
    function rm_interp_smoothing_spline_gcv_f32(x, y, w, n, param, fit, slopes, work, nwork, info, detail) bind(c, name="rm_interp_smoothing_spline_gcv_f32")
      import
      type(c_ptr), value :: x, y, w, fit, slopes, work, info, detail
      integer(c_size_t), value :: n, nwork
      real(c_float), value :: param
      integer(c_int32_t) :: rm_interp_smoothing_spline_gcv_f32
    end function
  end interface

contains

  pure function ext_flag(extrapolate) result(f)
    logical, intent(in), optional :: extrapolate
    integer(c_int32_t) :: f
    f = 0
    if (present(extrapolate)) then
      if (extrapolate) f = 1
    end if
  end function

  !> Length of the work array for n_coef coefficients and degree k.
  integer function rm_bspline_work_len(n_coef, k) result(n)
    integer, intent(in) :: n_coef, k
    n = int(rm_interp_bspline_work_len(int(n_coef, c_size_t), int(k, c_size_t)))
  end function

  !> Length of the work array of a smoothing spline of n points.
  integer function rm_smoothing_spline_work_len(n) result(m)
    integer, intent(in) :: n
    m = int(rm_interp_smoothing_spline_work_len(int(n, c_size_t)))
  end function

  integer function rm_bspline_basis(t, k, x, values, span) result(status)
    real(c_double), intent(in), contiguous, target :: t(:)
    integer, intent(in) :: k
    real(c_double), intent(in) :: x
    real(c_double), intent(out), contiguous, target :: values(:)
    integer, intent(out) :: span
    integer(c_size_t), target :: sp
    sp = 0
    status = int(rm_interp_bspline_basis(c_loc(t), int(size(t), c_size_t), int(k, c_size_t), x, c_loc(values), &
                 int(size(values), c_size_t), c_loc(sp), c_null_ptr))
    span = int(sp) + 1
  end function

  integer function rm_bspline_basis_derivs(t, k, x, order, values, span) result(status)
    real(c_double), intent(in), contiguous, target :: t(:)
    integer, intent(in) :: k, order
    real(c_double), intent(in) :: x
    real(c_double), intent(out), contiguous, target :: values(:)
    integer, intent(out) :: span
    integer(c_size_t), target :: sp
    sp = 0
    status = int(rm_interp_bspline_basis_derivs(c_loc(t), int(size(t), c_size_t), int(k, c_size_t), x, &
                 int(order, c_size_t), c_loc(values), int(size(values), c_size_t), c_loc(sp), c_null_ptr))
    span = int(sp) + 1
  end function

  integer function rm_bspline_value(t, c, k, x, v) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_double), intent(in) :: x
    real(c_double), intent(out), target :: v
    v = 0
    status = int(rm_interp_bspline_value(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_derivative(t, c, k, x, order, v, extrapolate) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k, order
    real(c_double), intent(in) :: x
    real(c_double), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_bspline_derivative(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, int(order, c_size_t), ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_integral(t, c, k, a, b, v) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_double), intent(in) :: a, b
    real(c_double), intent(out), target :: v
    v = 0
    status = int(rm_interp_bspline_integral(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), a, b, c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_insert_knot(t, c, k, x, t_out, c_out) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_double), intent(in) :: x
    real(c_double), intent(out), contiguous, target :: t_out(:), c_out(:)
    status = int(rm_interp_bspline_insert_knot(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, c_loc(t_out), int(size(t_out), c_size_t), c_loc(c_out), &
                 int(size(c_out), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate_knots(t, x, y, k, c) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), x(:), y(:)
    integer, intent(in) :: k
    real(c_double), intent(out), contiguous, target :: c(:)
    real(c_double), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate_knots(c_loc(t), int(size(t), c_size_t), c_loc(x), c_loc(y), &
                 int(size(x), c_size_t), int(k, c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate(x, y, k, t, c) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: k
    real(c_double), intent(out), contiguous, target :: t(:), c(:)
    real(c_double), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate(c_loc(x), c_loc(y), int(size(x), c_size_t), int(k, c_size_t), &
                 c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate_end(x, y, k, end, t, c, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: k, end
    real(c_double), intent(out), contiguous, target :: t(:), c(:)
    real(c_double), intent(in), contiguous, target, optional :: left(:), right(:)
    real(c_double), allocatable, target :: work(:)
    type(c_ptr) :: lp, rp
    integer(c_size_t) :: nend
    lp = c_null_ptr
    rp = c_null_ptr
    nend = 0
    if (present(left) .and. present(right)) then
      if (size(left) > 0) then
        lp = c_loc(left)
        rp = c_loc(right)
        nend = int(size(left), c_size_t)
      end if
    end if
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate_end(c_loc(x), c_loc(y), int(size(x), c_size_t), int(k, c_size_t), &
                 int(end, c_int32_t), lp, rp, nend, c_loc(t), int(size(t), c_size_t), c_loc(c), &
                 int(size(c), c_size_t), c_loc(work), int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_least_squares(t, x, y, k, c) result(status)
    real(c_double), intent(in), contiguous, target :: t(:), x(:), y(:)
    integer, intent(in) :: k
    real(c_double), intent(out), contiguous, target :: c(:)
    real(c_double), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_least_squares(c_loc(t), int(size(t), c_size_t), c_loc(x), c_loc(y), &
                 int(size(x), c_size_t), int(k, c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_smoothing_spline_lambda(x, y, lambda, fit, slopes, info, w) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: lambda
    real(c_double), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_double), intent(out), target :: info(3)
    real(c_double), intent(in), contiguous, target, optional :: w(:)
    real(c_double), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_lambda(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), lambda, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function

  integer function rm_smoothing_spline_sse(x, y, target, fit, slopes, info, w) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: target
    real(c_double), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_double), intent(out), target :: info(3)
    real(c_double), intent(in), contiguous, target, optional :: w(:)
    real(c_double), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_sse(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), target, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function

  integer function rm_smoothing_spline_gcv(x, y, fit, slopes, info, w) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_double), intent(out), target :: info(3)
    real(c_double), intent(in), contiguous, target, optional :: w(:)
    real(c_double), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_gcv(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), 0.0_c_double, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function

  integer function rm_bspline_basis_f32(t, k, x, values, span) result(status)
    real(c_float), intent(in), contiguous, target :: t(:)
    integer, intent(in) :: k
    real(c_float), intent(in) :: x
    real(c_float), intent(out), contiguous, target :: values(:)
    integer, intent(out) :: span
    integer(c_size_t), target :: sp
    sp = 0
    status = int(rm_interp_bspline_basis_f32(c_loc(t), int(size(t), c_size_t), int(k, c_size_t), x, c_loc(values), &
                 int(size(values), c_size_t), c_loc(sp), c_null_ptr))
    span = int(sp) + 1
  end function

  integer function rm_bspline_basis_derivs_f32(t, k, x, order, values, span) result(status)
    real(c_float), intent(in), contiguous, target :: t(:)
    integer, intent(in) :: k, order
    real(c_float), intent(in) :: x
    real(c_float), intent(out), contiguous, target :: values(:)
    integer, intent(out) :: span
    integer(c_size_t), target :: sp
    sp = 0
    status = int(rm_interp_bspline_basis_derivs_f32(c_loc(t), int(size(t), c_size_t), int(k, c_size_t), x, &
                 int(order, c_size_t), c_loc(values), int(size(values), c_size_t), c_loc(sp), c_null_ptr))
    span = int(sp) + 1
  end function

  integer function rm_bspline_value_f32(t, c, k, x, v) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_float), intent(in) :: x
    real(c_float), intent(out), target :: v
    v = 0
    status = int(rm_interp_bspline_value_f32(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_derivative_f32(t, c, k, x, order, v, extrapolate) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k, order
    real(c_float), intent(in) :: x
    real(c_float), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_bspline_derivative_f32(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, int(order, c_size_t), ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_integral_f32(t, c, k, a, b, v) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_float), intent(in) :: a, b
    real(c_float), intent(out), target :: v
    v = 0
    status = int(rm_interp_bspline_integral_f32(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), a, b, c_loc(v), c_null_ptr))
  end function

  integer function rm_bspline_insert_knot_f32(t, c, k, x, t_out, c_out) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), c(:)
    integer, intent(in) :: k
    real(c_float), intent(in) :: x
    real(c_float), intent(out), contiguous, target :: t_out(:), c_out(:)
    status = int(rm_interp_bspline_insert_knot_f32(c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), &
                 int(k, c_size_t), x, c_loc(t_out), int(size(t_out), c_size_t), c_loc(c_out), &
                 int(size(c_out), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate_knots_f32(t, x, y, k, c) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), x(:), y(:)
    integer, intent(in) :: k
    real(c_float), intent(out), contiguous, target :: c(:)
    real(c_float), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate_knots_f32(c_loc(t), int(size(t), c_size_t), c_loc(x), c_loc(y), &
                 int(size(x), c_size_t), int(k, c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate_f32(x, y, k, t, c) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: k
    real(c_float), intent(out), contiguous, target :: t(:), c(:)
    real(c_float), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate_f32(c_loc(x), c_loc(y), int(size(x), c_size_t), int(k, c_size_t), &
                 c_loc(t), int(size(t), c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_interpolate_end_f32(x, y, k, end, t, c, left, right) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: k, end
    real(c_float), intent(out), contiguous, target :: t(:), c(:)
    real(c_float), intent(in), contiguous, target, optional :: left(:), right(:)
    real(c_float), allocatable, target :: work(:)
    type(c_ptr) :: lp, rp
    integer(c_size_t) :: nend
    lp = c_null_ptr
    rp = c_null_ptr
    nend = 0
    if (present(left) .and. present(right)) then
      if (size(left) > 0) then
        lp = c_loc(left)
        rp = c_loc(right)
        nend = int(size(left), c_size_t)
      end if
    end if
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_interpolate_end_f32(c_loc(x), c_loc(y), int(size(x), c_size_t), int(k, c_size_t), &
                 int(end, c_int32_t), lp, rp, nend, c_loc(t), int(size(t), c_size_t), c_loc(c), &
                 int(size(c), c_size_t), c_loc(work), int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_bspline_least_squares_f32(t, x, y, k, c) result(status)
    real(c_float), intent(in), contiguous, target :: t(:), x(:), y(:)
    integer, intent(in) :: k
    real(c_float), intent(out), contiguous, target :: c(:)
    real(c_float), allocatable, target :: work(:)
    allocate (work(max(1, int(rm_interp_bspline_work_len(int(size(c), c_size_t), int(k, c_size_t))))))
    status = int(rm_interp_bspline_least_squares_f32(c_loc(t), int(size(t), c_size_t), c_loc(x), c_loc(y), &
                 int(size(x), c_size_t), int(k, c_size_t), c_loc(c), int(size(c), c_size_t), c_loc(work), &
                 int(size(work), c_size_t), c_null_ptr))
  end function

  integer function rm_smoothing_spline_lambda_f32(x, y, lambda, fit, slopes, info, w) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    real(c_float), intent(in) :: lambda
    real(c_float), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_float), intent(out), target :: info(3)
    real(c_float), intent(in), contiguous, target, optional :: w(:)
    real(c_float), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_lambda_f32(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), lambda, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function

  integer function rm_smoothing_spline_sse_f32(x, y, target, fit, slopes, info, w) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    real(c_float), intent(in) :: target
    real(c_float), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_float), intent(out), target :: info(3)
    real(c_float), intent(in), contiguous, target, optional :: w(:)
    real(c_float), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_sse_f32(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), target, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function

  integer function rm_smoothing_spline_gcv_f32(x, y, fit, slopes, info, w) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    real(c_float), intent(out), contiguous, target :: fit(:), slopes(:)
    real(c_float), intent(out), target :: info(3)
    real(c_float), intent(in), contiguous, target, optional :: w(:)
    real(c_float), allocatable, target :: work(:)
    type(c_ptr) :: wp
    wp = c_null_ptr
    if (present(w)) wp = c_loc(w)
    allocate (work(max(1, int(rm_interp_smoothing_spline_work_len(int(size(x), c_size_t))))))
    status = int(rm_interp_smoothing_spline_gcv_f32(c_loc(x), c_loc(y), wp, int(size(x), c_size_t), 0.0_c_float, c_loc(fit), &
                 c_loc(slopes), c_loc(work), int(size(work), c_size_t), c_loc(info), c_null_ptr))
  end function
end module ricemath_interp_splines
