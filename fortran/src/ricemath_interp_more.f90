!> More interpolation functions for Fortran: derivatives and finite-difference weights, values with an
!> uncertainty, AAA rational approximation, grids in 3 and more dimensions and scattered points.
!> Double precision, a thin layer over the C library. Every function returns a status. Zero means
!> success. A non-zero status is an error and the program goes on (see rm_status_message in
!> ricemath_interp). Arrays are plain Fortran arrays; a grid or a point table is passed flat, as the
!> C library reads it (last index fastest for a grid, point by point for scattered points).
!> Names: rm_<C name without the prefix rm_interp_>.
module ricemath_interp_more
  use, intrinsic :: iso_c_binding
  use ricemath_interp_c, only: rm_interp_end
  implicit none
  private

  integer, parameter :: st_invalid = 6
  integer, parameter :: st_buffer = 5
  integer, parameter :: st_length = 4

  public :: rm_aaa_fit, rm_aaa_eval
  public :: rm_fd_weights, rm_fd_weights_all_orders, rm_fd_stencil_uniform
  public :: rm_derivative_sampled, rm_derivative_at, rm_derivative_sampled_u, rm_derivative_at_u
  public :: rm_noise_gain, rm_influence_weights_linear, rm_influence_weights_cubic
  public :: rm_linear_u, rm_linear_u_cov, rm_linear_u_xq, rm_covariance_between_linear
  public :: rm_cubic_u, rm_cubic_u_cov, rm_cubic_u_xq, rm_covariance_between_cubic
  public :: rm_pchip_u, rm_pchip_u_xq, rm_akima_u, rm_akima_u_xq
  public :: rm_linear_nd, rm_linear_nd_grad, rm_linear3, rm_nearest_nd
  public :: rm_tricubic_slopes, rm_tricubic, rm_tricubic_slopes_len
  public :: rm_rbf_fit, rm_rbf_value, rm_idw_value, rm_rbf_coef_len, rm_rbf_tail_len, rm_rbf_work_len

  interface
    function rm_interp_aaa_work_len(n, max_degree) &
        bind(c, name="rm_interp_aaa_work_len")
      import
      integer(c_size_t), value :: n, max_degree
      integer(c_size_t) :: rm_interp_aaa_work_len
    end function
    function rm_interp_aaa_fit(z, f, n, tolerance, max_degree, out, nout, work, nwork, m, detail) &
        bind(c, name="rm_interp_aaa_fit")
      import
      type(c_ptr), value :: z, f, out, work, m, detail
      integer(c_size_t), value :: n, max_degree, nout, nwork
      real(c_double), value :: tolerance
      integer(c_int32_t) :: rm_interp_aaa_fit
    end function
    function rm_interp_aaa_eval(fit, nfit, x, out, detail) &
        bind(c, name="rm_interp_aaa_eval")
      import
      type(c_ptr), value :: fit, out, detail
      integer(c_size_t), value :: nfit
      real(c_double), value :: x
      integer(c_int32_t) :: rm_interp_aaa_eval
    end function
    function rm_interp_fd_weights(x0, nodes, n_nodes, derivative_order, out, n_out, work, n_work, detail) &
        bind(c, name="rm_interp_fd_weights")
      import
      type(c_ptr), value :: nodes, out, work, detail
      integer(c_size_t), value :: n_nodes, derivative_order, n_out, n_work
      real(c_double), value :: x0
      integer(c_int32_t) :: rm_interp_fd_weights
    end function
    function rm_interp_fd_weights_all_orders(x0, nodes, n_nodes, max_order, out, n_out, detail) &
        bind(c, name="rm_interp_fd_weights_all_orders")
      import
      type(c_ptr), value :: nodes, out, detail
      integer(c_size_t), value :: n_nodes, max_order, n_out
      real(c_double), value :: x0
      integer(c_int32_t) :: rm_interp_fd_weights_all_orders
    end function
    function rm_interp_fd_stencil_uniform(derivative_order, accuracy_order, kind, out, n_out, count, detail) &
        bind(c, name="rm_interp_fd_stencil_uniform")
      import
      type(c_ptr), value :: out, count, detail
      integer(c_size_t), value :: derivative_order, accuracy_order, n_out
      integer(c_int32_t), value :: kind
      integer(c_int32_t) :: rm_interp_fd_stencil_uniform
    end function
    function rm_interp_derivative_sampled(x, n_x, y, n_y, derivative_order, points, out, n_out, detail) &
        bind(c, name="rm_interp_derivative_sampled")
      import
      type(c_ptr), value :: x, y, out, detail
      integer(c_size_t), value :: n_x, n_y, derivative_order, points, n_out
      integer(c_int32_t) :: rm_interp_derivative_sampled
    end function
    function rm_interp_derivative_at(x, n_x, y, n_y, xq, derivative_order, points, out, detail) &
        bind(c, name="rm_interp_derivative_at")
      import
      type(c_ptr), value :: x, y, out, detail
      integer(c_size_t), value :: n_x, n_y, derivative_order, points
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_derivative_at
    end function
    function rm_interp_derivative_sampled_u(x, n_x, y, n_y, u_y, n_u_y, derivative_order, points, out, n_out, out_u, n_out_u, detail) &
        bind(c, name="rm_interp_derivative_sampled_u")
      import
      type(c_ptr), value :: x, y, u_y, out, out_u, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, derivative_order, points, n_out, n_out_u
      integer(c_int32_t) :: rm_interp_derivative_sampled_u
    end function
    function rm_interp_derivative_at_u(x, n_x, y, n_y, u_y, n_u_y, xq, derivative_order, points, out, detail) &
        bind(c, name="rm_interp_derivative_at_u")
      import
      type(c_ptr), value :: x, y, u_y, out, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, derivative_order, points
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_derivative_at_u
    end function
    function rm_interp_noise_gain(weights, n_weights, out, detail) &
        bind(c, name="rm_interp_noise_gain")
      import
      type(c_ptr), value :: weights, out, detail
      integer(c_size_t), value :: n_weights
      integer(c_int32_t) :: rm_interp_noise_gain
    end function
    function rm_interp_influence_weights_linear(x, n_x, xq, out, n_out, detail) &
        bind(c, name="rm_interp_influence_weights_linear")
      import
      type(c_ptr), value :: x, out, detail
      integer(c_size_t), value :: n_x, n_out
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_influence_weights_linear
    end function
    function rm_interp_influence_weights_cubic(x, n_x, end_, xq, out, n_out, work, n_work, detail) &
        bind(c, name="rm_interp_influence_weights_cubic")
      import
      type(c_ptr), value :: x, out, work, detail
      integer(c_size_t), value :: n_x, n_out, n_work
      real(c_double), value :: xq
      type(rm_interp_end), value :: end_
      integer(c_int32_t) :: rm_interp_influence_weights_cubic
    end function
    function rm_interp_linear_u(x, n_x, y, n_y, u_y, n_u_y, xq, out, detail) &
        bind(c, name="rm_interp_linear_u")
      import
      type(c_ptr), value :: x, y, u_y, out, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_linear_u
    end function
    function rm_interp_linear_u_cov(x, n_x, y, n_y, cov, n_cov, xq, out, detail) &
        bind(c, name="rm_interp_linear_u_cov")
      import
      type(c_ptr), value :: x, y, cov, out, detail
      integer(c_size_t), value :: n_x, n_y, n_cov
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_linear_u_cov
    end function
    function rm_interp_linear_u_xq(x, n_x, y, n_y, u_y, n_u_y, xq, u_xq, out, detail) &
        bind(c, name="rm_interp_linear_u_xq")
      import
      type(c_ptr), value :: x, y, u_y, out, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y
      real(c_double), value :: xq, u_xq
      integer(c_int32_t) :: rm_interp_linear_u_xq
    end function
    function rm_interp_covariance_between_linear(x, n_x, u_y, n_u_y, xq1, xq2, out, detail) &
        bind(c, name="rm_interp_covariance_between_linear")
      import
      type(c_ptr), value :: x, u_y, out, detail
      integer(c_size_t), value :: n_x, n_u_y
      real(c_double), value :: xq1, xq2
      integer(c_int32_t) :: rm_interp_covariance_between_linear
    end function
    function rm_interp_cubic_u(x, n_x, y, n_y, u_y, n_u_y, end_, xq, work, n_work, out, detail) &
        bind(c, name="rm_interp_cubic_u")
      import
      type(c_ptr), value :: x, y, u_y, work, out, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq
      type(rm_interp_end), value :: end_
      integer(c_int32_t) :: rm_interp_cubic_u
    end function
    function rm_interp_cubic_u_cov(x, n_x, y, n_y, cov, n_cov, end_, xq, work, n_work, out, detail) &
        bind(c, name="rm_interp_cubic_u_cov")
      import
      type(c_ptr), value :: x, y, cov, work, out, detail
      integer(c_size_t), value :: n_x, n_y, n_cov, n_work
      real(c_double), value :: xq
      type(rm_interp_end), value :: end_
      integer(c_int32_t) :: rm_interp_cubic_u_cov
    end function
    function rm_interp_cubic_u_xq(x, n_x, y, n_y, u_y, n_u_y, end_, xq, u_xq, work, n_work, out, detail) &
        bind(c, name="rm_interp_cubic_u_xq")
      import
      type(c_ptr), value :: x, y, u_y, work, out, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq, u_xq
      type(rm_interp_end), value :: end_
      integer(c_int32_t) :: rm_interp_cubic_u_xq
    end function
    function rm_interp_covariance_between_cubic(x, n_x, u_y, n_u_y, end_, xq1, xq2, work, n_work, out, detail) &
        bind(c, name="rm_interp_covariance_between_cubic")
      import
      type(c_ptr), value :: x, u_y, work, out, detail
      integer(c_size_t), value :: n_x, n_u_y, n_work
      real(c_double), value :: xq1, xq2
      type(rm_interp_end), value :: end_
      integer(c_int32_t) :: rm_interp_covariance_between_cubic
    end function
    function rm_interp_pchip_u(x, n_x, y, n_y, u_y, n_u_y, xq, work, n_work, out, rule_switch, detail) &
        bind(c, name="rm_interp_pchip_u")
      import
      type(c_ptr), value :: x, y, u_y, work, out, rule_switch, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_pchip_u
    end function
    function rm_interp_pchip_u_xq(x, n_x, y, n_y, u_y, n_u_y, xq, u_xq, work, n_work, out, rule_switch, detail) &
        bind(c, name="rm_interp_pchip_u_xq")
      import
      type(c_ptr), value :: x, y, u_y, work, out, rule_switch, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq, u_xq
      integer(c_int32_t) :: rm_interp_pchip_u_xq
    end function
    function rm_interp_akima_u(x, n_x, y, n_y, u_y, n_u_y, xq, work, n_work, out, rule_switch, detail) &
        bind(c, name="rm_interp_akima_u")
      import
      type(c_ptr), value :: x, y, u_y, work, out, rule_switch, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq
      integer(c_int32_t) :: rm_interp_akima_u
    end function
    function rm_interp_akima_u_xq(x, n_x, y, n_y, u_y, n_u_y, xq, u_xq, work, n_work, out, rule_switch, detail) &
        bind(c, name="rm_interp_akima_u_xq")
      import
      type(c_ptr), value :: x, y, u_y, work, out, rule_switch, detail
      integer(c_size_t), value :: n_x, n_y, n_u_y, n_work
      real(c_double), value :: xq, u_xq
      integer(c_int32_t) :: rm_interp_akima_u_xq
    end function
    function rm_interp_tricubic_slopes_len(nx, ny, nw) &
        bind(c, name="rm_interp_tricubic_slopes_len")
      import
      integer(c_size_t), value :: nx, ny, nw
      integer(c_size_t) :: rm_interp_tricubic_slopes_len
    end function
    function rm_interp_rbf_tail_len(kernel, dim) &
        bind(c, name="rm_interp_rbf_tail_len")
      import
      integer(c_size_t), value :: dim
      integer(c_int32_t), value :: kernel
      integer(c_size_t) :: rm_interp_rbf_tail_len
    end function
    function rm_interp_rbf_coef_len(kernel, dim, n) &
        bind(c, name="rm_interp_rbf_coef_len")
      import
      integer(c_size_t), value :: dim, n
      integer(c_int32_t), value :: kernel
      integer(c_size_t) :: rm_interp_rbf_coef_len
    end function
    function rm_interp_rbf_work_len(kernel, dim, n) &
        bind(c, name="rm_interp_rbf_work_len")
      import
      integer(c_size_t), value :: dim, n
      integer(c_int32_t), value :: kernel
      integer(c_size_t) :: rm_interp_rbf_work_len
    end function
    function rm_interp_linear_nd(axes, axis_len, ndim, z, nz, p, np, outside, out, detail) &
        bind(c, name="rm_interp_linear_nd")
      import
      type(c_ptr), value :: axes, axis_len, z, p, out, detail
      integer(c_size_t), value :: ndim, nz, np
      integer(c_int32_t), value :: outside
      integer(c_int32_t) :: rm_interp_linear_nd
    end function
    function rm_interp_linear_nd_grad(axes, axis_len, ndim, z, nz, p, np, outside, out, grad, ngrad, detail) &
        bind(c, name="rm_interp_linear_nd_grad")
      import
      type(c_ptr), value :: axes, axis_len, z, p, out, grad, detail
      integer(c_size_t), value :: ndim, nz, np, ngrad
      integer(c_int32_t), value :: outside
      integer(c_int32_t) :: rm_interp_linear_nd_grad
    end function
    function rm_interp_linear3(x, nx, y, ny, w, nw, z, nz, p, outside, out, detail) &
        bind(c, name="rm_interp_linear3")
      import
      type(c_ptr), value :: x, y, w, z, p, out, detail
      integer(c_size_t), value :: nx, ny, nw, nz
      integer(c_int32_t), value :: outside
      integer(c_int32_t) :: rm_interp_linear3
    end function
    function rm_interp_nearest_nd(axes, axis_len, ndim, z, nz, p, np, outside, out, detail) &
        bind(c, name="rm_interp_nearest_nd")
      import
      type(c_ptr), value :: axes, axis_len, z, p, out, detail
      integer(c_size_t), value :: ndim, nz, np
      integer(c_int32_t), value :: outside
      integer(c_int32_t) :: rm_interp_nearest_nd
    end function
    function rm_interp_tricubic_slopes(x, nx, y, ny, w, nw, z, nz, work, nwork, slopes, nslopes, detail) &
        bind(c, name="rm_interp_tricubic_slopes")
      import
      type(c_ptr), value :: x, y, w, z, work, slopes, detail
      integer(c_size_t), value :: nx, ny, nw, nz, nwork, nslopes
      integer(c_int32_t) :: rm_interp_tricubic_slopes
    end function
    function rm_interp_tricubic(x, nx, y, ny, w, nw, z, nz, slopes, nslopes, p, outside, out, detail) &
        bind(c, name="rm_interp_tricubic")
      import
      type(c_ptr), value :: x, y, w, z, slopes, p, out, detail
      integer(c_size_t), value :: nx, ny, nw, nz, nslopes
      integer(c_int32_t), value :: outside
      integer(c_int32_t) :: rm_interp_tricubic
    end function
    function rm_interp_rbf_fit(kernel, dim, pts, y, n, shape, smoothing, work, nwork, coef, ncoef, cond, detail) &
        bind(c, name="rm_interp_rbf_fit")
      import
      type(c_ptr), value :: pts, y, work, coef, cond, detail
      integer(c_size_t), value :: dim, n, nwork, ncoef
      real(c_double), value :: shape, smoothing
      integer(c_int32_t), value :: kernel
      integer(c_int32_t) :: rm_interp_rbf_fit
    end function
    function rm_interp_rbf_value(kernel, dim, pts, n, coef, ncoef, shape, p, out, detail) &
        bind(c, name="rm_interp_rbf_value")
      import
      type(c_ptr), value :: pts, coef, p, out, detail
      integer(c_size_t), value :: dim, n, ncoef
      real(c_double), value :: shape
      integer(c_int32_t), value :: kernel
      integer(c_int32_t) :: rm_interp_rbf_value
    end function
    function rm_interp_idw_value(dim, pts, y, n, power, p, out, detail) &
        bind(c, name="rm_interp_idw_value")
      import
      type(c_ptr), value :: pts, y, p, out, detail
      integer(c_size_t), value :: dim, n
      integer(c_int32_t), value :: power
      integer(c_int32_t) :: rm_interp_idw_value
    end function
  end interface

contains

  ! ---------------- helpers ----------------

  pure function sz(n) result(r)
    integer, intent(in) :: n
    integer(c_size_t) :: r
    r = int(n, c_size_t)
  end function

  !> End condition for the cubic spline: kind 0 not-a-knot, 1 natural, 2 clamped (slopes),
  !> 3 second derivative.
  pure function mk_end(kind, left, right) result(e)
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    type(rm_interp_end) :: e
    e%kind = 0_c_int32_t
    e%left = 0.0_c_double
    e%right = 0.0_c_double
    if (present(kind)) e%kind = int(kind, c_int32_t)
    if (present(left)) e%left = left
    if (present(right)) e%right = right
  end function

  pure function outside_of(outside) result(o)
    integer, intent(in), optional :: outside
    integer(c_int32_t) :: o
    o = 0_c_int32_t
    if (present(outside)) o = int(outside, c_int32_t)
  end function

  !> Work memory for the routines of this module: a generous size, the C library needs at most 4 n.
  pure function work_size(n) result(w)
    integer, intent(in) :: n
    integer :: w
    w = 8 * max(n, 1) + 16
  end function

  !> Length of the slopes array of the tricubic function, or -1 when the sizes are not valid.
  function rm_tricubic_slopes_len(nx, ny, nw) result(n)
    integer, intent(in) :: nx, ny, nw
    integer :: n
    integer(c_size_t) :: r
    n = -1
    if (nx < 1 .or. ny < 1 .or. nw < 1) return
    r = rm_interp_tricubic_slopes_len(sz(nx), sz(ny), sz(nw))
    if (r < huge(n)) n = int(r)
  end function

  !> Length of the polynomial tail of a radial basis function fit, or -1 for a kernel or dim that is not valid.
  function rm_rbf_tail_len(kernel, dim) result(n)
    integer, intent(in) :: kernel, dim
    integer :: n
    integer(c_size_t) :: r
    n = -1
    if (dim < 1 .or. kernel < 0) return
    r = rm_interp_rbf_tail_len(int(kernel, c_int32_t), sz(dim))
    if (r < huge(n)) n = int(r)
  end function

  !> Length of the coefficient array of a radial basis function fit with n points, or -1.
  function rm_rbf_coef_len(kernel, dim, n) result(m)
    integer, intent(in) :: kernel, dim, n
    integer :: m
    integer(c_size_t) :: r
    m = -1
    if (dim < 1 .or. kernel < 0 .or. n < 1) return
    r = rm_interp_rbf_coef_len(int(kernel, c_int32_t), sz(dim), sz(n))
    if (r < huge(m)) m = int(r)
  end function

  !> Length of the work array of a radial basis function fit with n points, or -1.
  function rm_rbf_work_len(kernel, dim, n) result(m)
    integer, intent(in) :: kernel, dim, n
    integer :: m
    integer(c_size_t) :: r
    m = -1
    if (dim < 1 .or. kernel < 0 .or. n < 1) return
    r = rm_interp_rbf_work_len(int(kernel, c_int32_t), sz(dim), sz(n))
    if (r < huge(m)) m = int(r)
  end function

  ! ---------------- AAA ----------------

  !> AAA fit. z, f: the samples (z all different). fit: size at least 3 * max_degree (1 to 60);
  !> m: the support point count. Pass fit(1:3*m) to rm_aaa_eval.
  function rm_aaa_fit(z, f, tolerance, max_degree, fit, m) result(status)
    real(c_double), intent(in), contiguous, target :: z(:), f(:)
    real(c_double), intent(in) :: tolerance
    integer, intent(in) :: max_degree
    real(c_double), intent(out), contiguous, target :: fit(:)
    integer, intent(out) :: m
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_size_t), target :: cm
    m = 0
    cm = 0
    if (max_degree < 1 .or. max_degree > 60) then
      status = st_invalid
      return
    end if
    if (size(z) /= size(f)) then
      status = st_length
      return
    end if
    if (size(fit) < 3 * max_degree) then
      status = st_buffer
      return
    end if
    allocate (work(int(min(rm_interp_aaa_work_len(sz(size(z)), sz(max_degree)), 100000000_c_size_t)) + 1))
    status = int(rm_interp_aaa_fit(c_loc(z), c_loc(f), sz(size(z)), tolerance, sz(max_degree), c_loc(fit), &
                                   sz(size(fit)), c_loc(work), sz(size(work) - 1), c_loc(cm), c_null_ptr))
    if (status == 0) m = int(cm)
  end function

  !> Value of an AAA fit at x. fit: the first 3 * m values of rm_aaa_fit.
  function rm_aaa_eval(fit, x, out) result(status)
    real(c_double), intent(in), contiguous, target :: fit(:)
    real(c_double), intent(in) :: x
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_aaa_eval(c_loc(fit), sz(size(fit)), x, c_loc(out), c_null_ptr))
  end function

  ! ---------------- finite differences ----------------

  !> Weights of the derivative of order derivative_order at x0 for the nodes. out: size(nodes) values.
  function rm_fd_weights(x0, nodes, derivative_order, out) result(status)
    real(c_double), intent(in) :: x0
    real(c_double), intent(in), contiguous, target :: nodes(:)
    integer, intent(in) :: derivative_order
    real(c_double), intent(out), contiguous, target :: out(:)
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    if (derivative_order < 0) then
      status = st_invalid
      return
    end if
    allocate (work(work_size(size(nodes))))
    status = int(rm_interp_fd_weights(x0, c_loc(nodes), sz(size(nodes)), sz(derivative_order), c_loc(out), &
                                      sz(size(out)), c_loc(work), sz(size(work)), c_null_ptr))
  end function

  !> Weights of the orders 0 to max_order. out: (max_order + 1) * size(nodes) values, row m for order m.
  function rm_fd_weights_all_orders(x0, nodes, max_order, out) result(status)
    real(c_double), intent(in) :: x0
    real(c_double), intent(in), contiguous, target :: nodes(:)
    integer, intent(in) :: max_order
    real(c_double), intent(out), contiguous, target :: out(:)
    integer :: status
    out = 0.0_c_double
    if (max_order < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_fd_weights_all_orders(x0, c_loc(nodes), sz(size(nodes)), sz(max_order), c_loc(out), &
                                                 sz(size(out)), c_null_ptr))
  end function

  !> Stencil weights for uniform spacing (unit step). kind: 0 central, 1 forward, 2 backward.
  !> count: the number of weights written to out.
  function rm_fd_stencil_uniform(derivative_order, accuracy_order, kind, out, count) result(status)
    integer, intent(in) :: derivative_order, accuracy_order, kind
    real(c_double), intent(out), contiguous, target :: out(:)
    integer, intent(out) :: count
    integer :: status
    integer(c_size_t), target :: c
    out = 0.0_c_double
    count = 0
    c = 0
    if (derivative_order < 0 .or. accuracy_order < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_fd_stencil_uniform(sz(derivative_order), sz(accuracy_order), int(kind, c_int32_t), &
                                              c_loc(out), sz(size(out)), c_loc(c), c_null_ptr))
    if (status == 0) count = int(c)
  end function

  !> Derivative of sampled data at every sample. out: size(x) values. points: the stencil size.
  function rm_derivative_sampled(x, y, derivative_order, points, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: derivative_order, points
    real(c_double), intent(out), contiguous, target :: out(:)
    integer :: status
    out = 0.0_c_double
    if (derivative_order < 0 .or. points < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_derivative_sampled(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), sz(derivative_order), &
                                              sz(points), c_loc(out), sz(size(out)), c_null_ptr))
  end function

  !> Derivative of sampled data at xq (inside the data).
  function rm_derivative_at(x, y, xq, derivative_order, points, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: xq
    integer, intent(in) :: derivative_order, points
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    if (derivative_order < 0 .or. points < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_derivative_at(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), xq, sz(derivative_order), &
                                         sz(points), c_loc(out), c_null_ptr))
  end function

  !> Derivative and its uncertainty at every sample. out, out_u: size(x) values each.
  function rm_derivative_sampled_u(x, y, u_y, derivative_order, points, out, out_u) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    integer, intent(in) :: derivative_order, points
    real(c_double), intent(out), contiguous, target :: out(:), out_u(:)
    integer :: status
    out = 0.0_c_double
    out_u = 0.0_c_double
    if (derivative_order < 0 .or. points < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_derivative_sampled_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), &
                                                sz(size(u_y)), sz(derivative_order), sz(points), c_loc(out), &
                                                sz(size(out)), c_loc(out_u), sz(size(out_u)), c_null_ptr))
  end function

  !> Derivative and its uncertainty at xq. out(1:2): value, uncertainty.
  function rm_derivative_at_u(x, y, u_y, xq, derivative_order, points, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq
    integer, intent(in) :: derivative_order, points
    real(c_double), intent(out), target :: out(2)
    integer :: status
    out = 0.0_c_double
    if (derivative_order < 0 .or. points < 0) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_derivative_at_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), &
                                           sz(size(u_y)), xq, sz(derivative_order), sz(points), c_loc(out), c_null_ptr))
  end function

  !> Noise gain sqrt(sum w^2) of a weight table.
  function rm_noise_gain(weights, out) result(status)
    real(c_double), intent(in), contiguous, target :: weights(:)
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_noise_gain(c_loc(weights), sz(size(weights)), c_loc(out), c_null_ptr))
  end function

  !> Weights of the table values for linear interpolation at xq. out: size(x) values.
  function rm_influence_weights_linear(x, xq, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), contiguous, target :: out(:)
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_influence_weights_linear(c_loc(x), sz(size(x)), xq, c_loc(out), sz(size(out)), c_null_ptr))
  end function

  !> Weights of the table values for the cubic spline at xq. out: size(x) values.
  function rm_influence_weights_cubic(x, xq, out, kind, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), contiguous, target :: out(:)
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    allocate (work(work_size(size(x))))
    status = int(rm_interp_influence_weights_cubic(c_loc(x), sz(size(x)), mk_end(kind, left, right), xq, c_loc(out), &
                                                   sz(size(out)), c_loc(work), sz(size(work)), c_null_ptr))
  end function

  ! ---------------- values with an uncertainty ----------------

  !> Linear value with uncertainty from independent u_y. out(1:2): value, uncertainty.
  function rm_linear_u(x, y, u_y, xq, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_linear_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                    c_loc(out), c_null_ptr))
  end function

  !> Linear value with uncertainty from a covariance matrix (size(x) by size(x)).
  function rm_linear_u_cov(x, y, cov, xq, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), cov(:, :)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_linear_u_cov(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(cov), sz(size(cov)), xq, &
                                        c_loc(out), c_null_ptr))
  end function

  !> Linear value with uncertainty of the table and of xq (u_xq).
  function rm_linear_u_xq(x, y, u_y, xq, u_xq, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq, u_xq
    real(c_double), intent(out), target :: out(2)
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_linear_u_xq(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                       u_xq, c_loc(out), c_null_ptr))
  end function

  !> Covariance of the linear values at xq1 and xq2.
  function rm_covariance_between_linear(x, u_y, xq1, xq2, out) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), u_y(:)
    real(c_double), intent(in) :: xq1, xq2
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_covariance_between_linear(c_loc(x), sz(size(x)), c_loc(u_y), sz(size(u_y)), xq1, xq2, &
                                                     c_loc(out), c_null_ptr))
  end function

  !> Cubic spline value with uncertainty from independent u_y. kind, left, right: the end condition.
  function rm_cubic_u(x, y, u_y, xq, out, kind, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    allocate (work(work_size(size(x))))
    status = int(rm_interp_cubic_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), &
                                   mk_end(kind, left, right), xq, c_loc(work), sz(size(work)), c_loc(out), c_null_ptr))
  end function

  !> Cubic spline value with uncertainty from a covariance matrix.
  function rm_cubic_u_cov(x, y, cov, xq, out, kind, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), cov(:, :)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    allocate (work(work_size(size(x))))
    status = int(rm_interp_cubic_u_cov(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(cov), sz(size(cov)), &
                                       mk_end(kind, left, right), xq, c_loc(work), sz(size(work)), c_loc(out), &
                                       c_null_ptr))
  end function

  !> Cubic spline value with uncertainty of the table and of xq (u_xq).
  function rm_cubic_u_xq(x, y, u_y, xq, u_xq, out, kind, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq, u_xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    allocate (work(work_size(size(x))))
    status = int(rm_interp_cubic_u_xq(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), &
                                      mk_end(kind, left, right), xq, u_xq, c_loc(work), sz(size(work)), c_loc(out), &
                                      c_null_ptr))
  end function

  !> Covariance of the cubic spline values at xq1 and xq2.
  function rm_covariance_between_cubic(x, u_y, xq1, xq2, out, kind, left, right) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), u_y(:)
    real(c_double), intent(in) :: xq1, xq2
    real(c_double), intent(out), target :: out
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    integer :: status
    real(c_double), allocatable, target :: work(:)
    out = 0.0_c_double
    allocate (work(work_size(size(x))))
    status = int(rm_interp_covariance_between_cubic(c_loc(x), sz(size(x)), c_loc(u_y), sz(size(u_y)), &
                                                    mk_end(kind, left, right), xq1, xq2, c_loc(work), &
                                                    sz(size(work)), c_loc(out), c_null_ptr))
  end function

  !> PCHIP value with uncertainty. out(1:2): value, uncertainty. rule_switch: 1 when the slope rule switches.
  function rm_pchip_u(x, y, u_y, xq, out, rule_switch) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(out) :: rule_switch
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_int32_t), target :: rs
    out = 0.0_c_double
    rs = 0
    allocate (work(work_size(size(x))))
    status = int(rm_interp_pchip_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                   c_loc(work), sz(size(work)), c_loc(out), c_loc(rs), c_null_ptr))
    rule_switch = int(rs)
  end function

  !> PCHIP value with uncertainty of the table and of xq (u_xq).
  function rm_pchip_u_xq(x, y, u_y, xq, u_xq, out, rule_switch) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq, u_xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(out) :: rule_switch
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_int32_t), target :: rs
    out = 0.0_c_double
    rs = 0
    allocate (work(work_size(size(x))))
    status = int(rm_interp_pchip_u_xq(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                      u_xq, c_loc(work), sz(size(work)), c_loc(out), c_loc(rs), c_null_ptr))
    rule_switch = int(rs)
  end function

  !> Akima value with uncertainty. out(1:2): value, uncertainty. rule_switch: 1 when the slope rule switches.
  function rm_akima_u(x, y, u_y, xq, out, rule_switch) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(out) :: rule_switch
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_int32_t), target :: rs
    out = 0.0_c_double
    rs = 0
    allocate (work(work_size(size(x))))
    status = int(rm_interp_akima_u(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                   c_loc(work), sz(size(work)), c_loc(out), c_loc(rs), c_null_ptr))
    rule_switch = int(rs)
  end function

  !> Akima value with uncertainty of the table and of xq (u_xq).
  function rm_akima_u_xq(x, y, u_y, xq, u_xq, out, rule_switch) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), u_y(:)
    real(c_double), intent(in) :: xq, u_xq
    real(c_double), intent(out), target :: out(2)
    integer, intent(out) :: rule_switch
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_int32_t), target :: rs
    out = 0.0_c_double
    rs = 0
    allocate (work(work_size(size(x))))
    status = int(rm_interp_akima_u_xq(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(u_y), sz(size(u_y)), xq, &
                                      u_xq, c_loc(work), sz(size(work)), c_loc(out), c_loc(rs), c_null_ptr))
    rule_switch = int(rs)
  end function

  ! ---------------- grids in 3 and more dimensions ----------------

  !> Axes lengths as the C type.
  subroutine axis_lengths(axis_len, c)
    integer, intent(in) :: axis_len(:)
    integer(c_size_t), allocatable, intent(out) :: c(:)
    allocate (c(size(axis_len)))
    c = int(axis_len, c_size_t)
  end subroutine

  !> Multilinear value on a grid of size(axis_len) axes (1 to 8). axes: every axis one after the other;
  !> z: row-major, last axis fastest; p: one value per axis. outside: 0 error, 1 edge, 2 extend.
  function rm_linear_nd(axes, axis_len, z, p, out, outside) result(status)
    real(c_double), intent(in), contiguous, target :: axes(:), z(:), p(:)
    integer, intent(in) :: axis_len(:)
    real(c_double), intent(out), target :: out
    integer, intent(in), optional :: outside
    integer :: status
    integer(c_size_t), allocatable, target :: al(:)
    out = 0.0_c_double
    call axis_lengths(axis_len, al)
    status = int(rm_interp_linear_nd(c_loc(axes), c_loc(al), sz(size(axis_len)), c_loc(z), sz(size(z)), c_loc(p), &
                                     sz(size(p)), outside_of(outside), c_loc(out), c_null_ptr))
  end function

  !> As rm_linear_nd; grad: one partial derivative per axis.
  function rm_linear_nd_grad(axes, axis_len, z, p, out, grad, outside) result(status)
    real(c_double), intent(in), contiguous, target :: axes(:), z(:), p(:)
    integer, intent(in) :: axis_len(:)
    real(c_double), intent(out), target :: out
    real(c_double), intent(out), contiguous, target :: grad(:)
    integer, intent(in), optional :: outside
    integer :: status
    integer(c_size_t), allocatable, target :: al(:)
    out = 0.0_c_double
    grad = 0.0_c_double
    call axis_lengths(axis_len, al)
    status = int(rm_interp_linear_nd_grad(c_loc(axes), c_loc(al), sz(size(axis_len)), c_loc(z), sz(size(z)), &
                                          c_loc(p), sz(size(p)), outside_of(outside), c_loc(out), c_loc(grad), &
                                          sz(size(grad)), c_null_ptr))
  end function

  !> Value of the nearest knot.
  function rm_nearest_nd(axes, axis_len, z, p, out, outside) result(status)
    real(c_double), intent(in), contiguous, target :: axes(:), z(:), p(:)
    integer, intent(in) :: axis_len(:)
    real(c_double), intent(out), target :: out
    integer, intent(in), optional :: outside
    integer :: status
    integer(c_size_t), allocatable, target :: al(:)
    out = 0.0_c_double
    call axis_lengths(axis_len, al)
    status = int(rm_interp_nearest_nd(c_loc(axes), c_loc(al), sz(size(axis_len)), c_loc(z), sz(size(z)), c_loc(p), &
                                      sz(size(p)), outside_of(outside), c_loc(out), c_null_ptr))
  end function

  !> Trilinear value and gradient on the grid x, y, w. z(i, j, k) is passed flat as z((i-1)*ny*nw + (j-1)*nw + k).
  !> p: 3 values. out(1:4): value, d/dx, d/dy, d/dw.
  function rm_linear3(x, y, w, z, p, out, outside) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), w(:), z(:)
    real(c_double), intent(in), target :: p(3)
    real(c_double), intent(out), target :: out(4)
    integer, intent(in), optional :: outside
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_linear3(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(w), sz(size(w)), c_loc(z), &
                                   sz(size(z)), c_loc(p), outside_of(outside), c_loc(out), c_null_ptr))
  end function

  !> Slopes for the tricubic function. slopes: size at least rm_tricubic_slopes_len(nx, ny, nw); pass
  !> slopes(1:n) with that n to rm_tricubic.
  function rm_tricubic_slopes(x, y, w, z, slopes) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), w(:), z(:)
    real(c_double), intent(out), contiguous, target :: slopes(:)
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer :: n
    slopes = 0.0_c_double
    n = rm_tricubic_slopes_len(size(x), size(y), size(w))
    if (n < 0 .or. size(slopes) < n) then
      status = st_buffer
      return
    end if
    allocate (work(3 * max(size(x), size(y), size(w), 1) + 3))
    status = int(rm_interp_tricubic_slopes(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(w), sz(size(w)), &
                                           c_loc(z), sz(size(z)), c_loc(work), sz(size(work)), c_loc(slopes), &
                                           sz(n), c_null_ptr))
  end function

  !> Tricubic value and gradient. slopes: from rm_tricubic_slopes. p: 3 values. out(1:4): value, d/dx, d/dy, d/dw.
  function rm_tricubic(x, y, w, z, slopes, p, out, outside) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), w(:), z(:), slopes(:)
    real(c_double), intent(in), target :: p(3)
    real(c_double), intent(out), target :: out(4)
    integer, intent(in), optional :: outside
    integer :: status
    out = 0.0_c_double
    status = int(rm_interp_tricubic(c_loc(x), sz(size(x)), c_loc(y), sz(size(y)), c_loc(w), sz(size(w)), c_loc(z), &
                                    sz(size(z)), c_loc(slopes), sz(size(slopes)), c_loc(p), outside_of(outside), &
                                    c_loc(out), c_null_ptr))
  end function

  ! ---------------- scattered points ----------------

  !> Radial basis function fit. kernel: 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric. dim: 1 to 3.
  !> pts: size(y) * dim values, point by point. coef: the size that the kernel and dim need (at least
  !> size(y) + 4). cond: the condition estimate.
  function rm_rbf_fit(kernel, dim, pts, y, shape, smoothing, coef, cond) result(status)
    integer, intent(in) :: kernel, dim
    real(c_double), intent(in), contiguous, target :: pts(:), y(:)
    real(c_double), intent(in) :: shape, smoothing
    real(c_double), intent(out), contiguous, target :: coef(:)
    real(c_double), intent(out), target :: cond
    integer :: status
    real(c_double), allocatable, target :: work(:)
    integer(c_size_t) :: wl
    integer :: cl
    coef = 0.0_c_double
    cond = 0.0_c_double
    if (dim < 1 .or. dim > 3 .or. kernel < 0 .or. kernel > 3) then
      status = st_invalid
      return
    end if
    wl = rm_interp_rbf_work_len(int(kernel, c_int32_t), sz(dim), sz(size(y)))
    if (wl > 100000000_c_size_t) then
      status = st_invalid
      return
    end if
    cl = rm_rbf_coef_len(kernel, dim, size(y))
    if (cl < 0 .or. size(coef) < cl) then
      status = st_buffer
      return
    end if
    allocate (work(int(wl) + 1))
    status = int(rm_interp_rbf_fit(int(kernel, c_int32_t), sz(dim), c_loc(pts), c_loc(y), sz(size(y)), shape, &
                                   smoothing, c_loc(work), sz(size(work) - 1), c_loc(coef), sz(cl), &
                                   c_loc(cond), c_null_ptr))
  end function

  !> Value of a radial basis function fit at p (dim values). pts, coef: as for rm_rbf_fit.
  function rm_rbf_value(kernel, dim, pts, coef, shape, p, out) result(status)
    integer, intent(in) :: kernel, dim
    real(c_double), intent(in), contiguous, target :: pts(:), coef(:), p(:)
    real(c_double), intent(in) :: shape
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    if (dim < 1 .or. dim > 3) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_rbf_value(int(kernel, c_int32_t), sz(dim), c_loc(pts), sz(size(pts) / dim), c_loc(coef), &
                                     sz(size(coef)), shape, c_loc(p), c_loc(out), c_null_ptr))
  end function

  !> Inverse-distance weighting. power: 1 or more.
  function rm_idw_value(dim, pts, y, power, p, out) result(status)
    integer, intent(in) :: dim, power
    real(c_double), intent(in), contiguous, target :: pts(:), y(:), p(:)
    real(c_double), intent(out), target :: out
    integer :: status
    out = 0.0_c_double
    if (dim < 1 .or. power < 1) then
      status = st_invalid
      return
    end if
    status = int(rm_interp_idw_value(sz(dim), c_loc(pts), c_loc(y), sz(size(y)), int(power, c_int32_t), c_loc(p), &
                                     c_loc(out), c_null_ptr))
  end function

end module ricemath_interp_more
