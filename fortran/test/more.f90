!> Tests of the module ricemath_interp_more: the AAA and finite-difference tables of the repository
!> (tests/aaa_data, tests/fd_weights_data), exact cases for the other functions, and one invalid
!> input for each group.
program more
  use, intrinsic :: iso_c_binding
  use ricemath_interp
  use ricemath_interp_more
  use tsv
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none

  integer :: failures = 0, checked = 0

  call table_aaa()
  call table_fd()
  call exact_derivatives()
  call exact_uncertain()
  call exact_grids()
  call exact_scattered()
  print '(a,i0,a,i0,a)', 'more: ', checked, ' checks, ', failures, ' failures'
  if (failures > 0) error stop 1

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    checked = checked + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    near = abs(a - b) <= tol * max(1.0_c_double, abs(b))
  end function

  !> Read a table of the repository without a header row; call the handler for each row.
  subroutine rows(path, handler)
    character(len=*), intent(in) :: path
    interface
      subroutine handler(f, n)
        character(len=:), allocatable, intent(in) :: f(:)
        integer, intent(in) :: n
      end subroutine
    end interface
    character(len=line_len) :: line
    character(len=:), allocatable :: f(:)
    integer :: u, ios, n
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open table'
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split_tab(line(1:len_trim(line)), f, n)
      call handler(f, n)
    end do
    close (u)
  end subroutine

  !> A list of the tables of the repository: the values are split at semicolons.
  function plist(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double), allocatable :: v(:)
    character(len=len_trim(s)) :: t
    integer :: i
    t = s(1:len_trim(s))
    do i = 1, len(t)
      if (t(i:i) == ';') t(i:i) = ','
    end do
    v = parse_list(t)
  end function

  subroutine table_aaa()
    real(c_double) :: bad(2)
    real(c_double), allocatable :: fit(:)
    integer :: m, st
    call rows('../tests/aaa_data/aaa.tsv', aaa_row)
    st = rm_aaa_fit([0.0d0, 1.0d0, 2.0d0], [0.0d0, 1.0d0, 4.0d0], 1d-12, 0, bad, m)
    call check(st /= 0, 'aaa_fit: max_degree 0 is an error')
    allocate (fit(3))
    st = rm_aaa_fit([0.0d0, 1.0d0, 1.0d0], [0.0d0, 1.0d0, 4.0d0], 1d-12, 1, fit, m)
    call check(st /= 0, 'aaa_fit: repeated z is an error')
  end subroutine

  subroutine aaa_row(f, n)
    character(len=:), allocatable, intent(in) :: f(:)
    integer, intent(in) :: n
    real(c_double), allocatable :: z(:), fv(:), q(:), e(:), fit(:)
    real(c_double) :: v, tol, worst
    integer :: m, st, deg, i
    read (f(2), *) tol
    read (f(3), *) deg
    z = plist(f(4))
    fv = plist(f(5))
    q = plist(f(6))
    e = plist(f(7))
    allocate (fit(3 * deg))
    st = rm_aaa_fit(z, fv, tol, deg, fit, m)
    call check(st == 0 .and. m > 0, 'aaa_fit '//trim(f(1)))
    if (st /= 0) return
    worst = 0
    do i = 1, size(q)
      st = rm_aaa_eval(fit(1:3 * m), q(i), v)
      if (st /= 0) worst = huge(1.0d0)
      worst = max(worst, abs(v - e(i)))
    end do
    call check(worst < 1d-8, 'aaa_eval '//trim(f(1)))
  end subroutine

  subroutine table_fd()
    real(c_double) :: w(3)
    integer :: st
    call rows('../tests/fd_weights_data/fd_weights.tsv', fd_row)
    st = rm_fd_weights(0.5d0, [1.0d0, 1.0d0, 2.0d0], 1, w)
    call check(st /= 0, 'fd_weights: repeated nodes are an error')
    st = rm_fd_weights(0.5d0, [0.0d0, 1.0d0, 2.0d0], 1, w(1:2))
    call check(st /= 0, 'fd_weights: out too short is an error')
  end subroutine

  subroutine fd_row(f, n)
    character(len=:), allocatable, intent(in) :: f(:)
    integer, intent(in) :: n
    real(c_double), allocatable :: nodes(:), e(:), w(:)
    real(c_double) :: x0
    integer :: order, st
    if (n < 5) return
    read (f(4), *) order
    read (f(2), *) x0
    nodes = plist(f(3))
    e = plist(f(5))
    if (size(e) /= size(nodes)) return
    allocate (w(size(nodes)))
    st = rm_fd_weights(x0, nodes, order, w)
    call check(st == 0 .and. all(abs(w - e) <= 1d-9 * max(1.0d0, maxval(abs(e)))), 'fd_weights row '//trim(f(1)))
  end subroutine

  subroutine exact_derivatives()
    real(c_double) :: x(5), y(5), out(5), outu(5), w(6), allw(9), o2(2), g
    real(c_double) :: st3(3)
    integer :: st, count, i
    x = [0.0d0, 1.0d0, 2.0d0, 3.0d0, 4.0d0]
    y = x * x
    st = rm_fd_weights_all_orders(1.0d0, x(1:3), 2, allw)
    call check(st == 0 .and. near(sum(allw(1:3)), 1.0d0, 1d-12) .and. near(sum(allw(4:6)), 0.0d0, 1d-12), &
               'fd_weights_all_orders: order 0 sums to 1, order 1 to 0')
    st = rm_fd_weights_all_orders(1.0d0, x(1:3), 2, allw(1:4))
    call check(st /= 0, 'fd_weights_all_orders: out too short')
    st = rm_fd_stencil_uniform(1, 2, 0, st3, count)
    call check(st == 0 .and. count == 3 .and. near(st3(1), -0.5d0, 1d-12) .and. near(st3(3), 0.5d0, 1d-12), &
               'fd_stencil_uniform central')
    st = rm_fd_stencil_uniform(1, 2, 0, st3(1:1), count)
    call check(st /= 0, 'fd_stencil_uniform: out too short')
    st = rm_derivative_sampled(x, y, 1, 3, out)
    call check(st == 0 .and. all(abs(out - 2.0d0 * x) < 1d-10), 'derivative_sampled')
    st = rm_derivative_sampled(x, y, 1, 3, out(1:2))
    call check(st /= 0, 'derivative_sampled: out too short')
    st = rm_derivative_at(x, y, 2.0d0, 1, 3, g)
    call check(st == 0 .and. near(g, 4.0d0, 1d-10), 'derivative_at')
    st = rm_derivative_at(x, y, 9.0d0, 1, 3, g)
    call check(st /= 0, 'derivative_at: xq outside the data')
    st = rm_derivative_sampled_u(x, y, [(0.1d0, i=1, 5)], 1, 3, out, outu)
    call check(st == 0 .and. all(abs(out - 2.0d0 * x) < 1d-10) .and. all(outu > 0.0d0), 'derivative_sampled_u')
    st = rm_derivative_at_u(x, y, [(0.1d0, i=1, 5)], 2.0d0, 1, 3, o2)
    call check(st == 0 .and. near(o2(1), 4.0d0, 1d-10) .and. o2(2) > 0.0d0, 'derivative_at_u')
    st = rm_derivative_at_u(x, y, [0.1d0, 0.1d0], 2.0d0, 1, 3, o2)
    call check(st /= 0, 'derivative_at_u: u_y of the wrong length')
    st = rm_noise_gain([3.0d0, 4.0d0], g)
    call check(st == 0 .and. near(g, 5.0d0, 1d-12), 'noise_gain')
    st = rm_noise_gain([3.0d0, ieee_value(1.0d0, ieee_quiet_nan)], g)
    print *, 'DBG ng', st, g
    call check(st /= 0, 'noise_gain: a value that is not finite')
  end subroutine

  subroutine exact_uncertain()
    real(c_double) :: x(6), y(6), u(6), cov(6, 6), w(6), o(2), o2(2), c1, c2
    integer :: st, i, rs
    x = [0.0d0, 1.0d0, 2.0d0, 3.0d0, 4.0d0, 5.0d0]
    y = 2.0d0 * x + 1.0d0
    u = 0.1d0
    cov = 0.0d0
    do i = 1, 6
      cov(i, i) = 0.01d0
    end do
    st = rm_influence_weights_linear(x, 2.5d0, w)
    call check(st == 0 .and. near(w(3), 0.5d0, 1d-12) .and. near(w(4), 0.5d0, 1d-12), 'influence_weights_linear')
    st = rm_influence_weights_linear(x, 9.0d0, w)
    call check(st /= 0, 'influence_weights_linear: xq outside')
    st = rm_influence_weights_cubic(x, 2.5d0, w)
    call check(st == 0 .and. near(sum(w), 1.0d0, 1d-10), 'influence_weights_cubic sums to 1')
    st = rm_linear_u(x, y, u, 2.5d0, o)
    call check(st == 0 .and. near(o(1), 6.0d0, 1d-12) .and. near(o(2), 0.1d0 * sqrt(0.5d0), 1d-12), 'linear_u')
    st = rm_linear_u(x, y, u(1:3), 2.5d0, o)
    call check(st /= 0, 'linear_u: u_y of the wrong length')
    st = rm_linear_u_cov(x, y, cov, 2.5d0, o2)
    print *, 'DBG cov', st, rm_status_message(iand(st,255)), o2, o
    call check(st == 0 .and. near(o2(2), o(2), 1d-12), 'linear_u_cov')
    st = rm_linear_u_xq(x, y, u, 2.5d0, 0.0d0, o2)
    call check(st == 0 .and. near(o2(2), o(2), 1d-12), 'linear_u_xq, no uncertainty of xq')
    st = rm_linear_u_xq(x, y, u, 2.5d0, 0.2d0, o2)
    call check(st == 0 .and. near(o2(2), sqrt(o(2)**2 + (2.0d0 * 0.2d0)**2), 1d-10), 'linear_u_xq with u_xq')
    st = rm_covariance_between_linear(x, u, 2.5d0, 2.5d0, c1)
    call check(st == 0 .and. near(c1, o(2)**2, 1d-12), 'covariance_between_linear')
    st = rm_cubic_u(x, y, u, 2.5d0, o)
    call check(st == 0 .and. near(o(1), 6.0d0, 1d-9) .and. o(2) > 0.0d0, 'cubic_u')
    st = rm_cubic_u_cov(x, y, cov, 2.5d0, o2)
    call check(st == 0 .and. near(o2(2), o(2), 1d-9), 'cubic_u_cov')
    st = rm_cubic_u_xq(x, y, u, 2.5d0, 0.0d0, o2)
    call check(st == 0 .and. near(o2(2), o(2), 1d-9), 'cubic_u_xq, no uncertainty of xq')
    st = rm_covariance_between_cubic(x, u, 2.5d0, 2.5d0, c2)
    call check(st == 0 .and. near(c2, o(2)**2, 1d-9), 'covariance_between_cubic')
    st = rm_cubic_u(x, y, u, 9.0d0, o)
    call check(st /= 0, 'cubic_u: xq outside')
    st = rm_pchip_u(x, y, u, 2.5d0, o, rs)
    call check(st == 0 .and. near(o(1), 6.0d0, 1d-9) .and. o(2) > 0.0d0, 'pchip_u')
    st = rm_pchip_u_xq(x, y, u, 2.5d0, 0.0d0, o2, rs)
    call check(st == 0 .and. near(o2(2), o(2), 1d-9), 'pchip_u_xq')
    st = rm_akima_u(x, y, u, 2.5d0, o, rs)
    call check(st == 0 .and. near(o(1), 6.0d0, 1d-9) .and. o(2) > 0.0d0, 'akima_u')
    st = rm_akima_u_xq(x, y, u, 2.5d0, 0.0d0, o2, rs)
    call check(st == 0 .and. near(o2(2), o(2), 1d-9), 'akima_u_xq')
    st = rm_pchip_u(x, y, u, 9.0d0, o, rs)
    call check(st /= 0, 'pchip_u: xq outside')
    st = rm_akima_u(x, y, u, 9.0d0, o, rs)
    call check(st /= 0, 'akima_u: xq outside')
  end subroutine

  subroutine exact_grids()
    real(c_double) :: ax(4), z(4), o, g(2), o4(4)
    real(c_double) :: gx(4), gy(4), gw(4), z3(64), sl(500), z8(8)
    integer :: st, i, j, k
    ax = [0.0d0, 1.0d0, 0.0d0, 2.0d0]
    z = [0.0d0, 2.0d0, 1.0d0, 3.0d0]
    st = rm_linear_nd(ax, [2, 2], z, [0.5d0, 1.0d0], o)
    call check(st == 0 .and. near(o, 1.5d0, 1d-12), 'linear_nd')
    st = rm_linear_nd_grad(ax, [2, 2], z, [0.5d0, 1.0d0], o, g)
    call check(st == 0 .and. near(o, 1.5d0, 1d-12) .and. near(g(1), 1.0d0, 1d-12) .and. near(g(2), 1.0d0, 1d-12), &
               'linear_nd_grad')
    st = rm_nearest_nd(ax, [2, 2], z, [0.9d0, 1.9d0], o)
    call check(st == 0 .and. near(o, 3.0d0, 1d-12), 'nearest_nd')
    st = rm_linear_nd(ax, [2, 2], z, [5.0d0, 1.0d0], o)
    call check(st /= 0, 'linear_nd: p outside with outside = 0')
    st = rm_linear_nd(ax, [2, 2], z, [5.0d0, 1.0d0], o, outside=1)
    call check(st == 0, 'linear_nd: p outside with outside = 1')
    st = rm_linear_nd(ax, [2, 3], z, [0.5d0, 1.0d0], o)
    call check(st /= 0, 'linear_nd: axis lengths do not fit the axes')
    ! f = x + 2 y + 3 w on a 2 x 2 x 2 grid
    do i = 1, 2
      do j = 1, 2
        do k = 1, 2
          z8((i - 1) * 4 + (j - 1) * 2 + k) = real(i - 1, c_double) + 2.0d0 * real(j - 1, c_double) &
                                               + 3.0d0 * real(k - 1, c_double)
        end do
      end do
    end do
    st = rm_linear3([0.0d0, 1.0d0], [0.0d0, 1.0d0], [0.0d0, 1.0d0], z8, [0.5d0, 0.5d0, 0.5d0], o4)
    call check(st == 0 .and. near(o4(1), 3.0d0, 1d-12) .and. near(o4(2), 1.0d0, 1d-12) .and. near(o4(3), 2.0d0, 1d-12) &
               .and. near(o4(4), 3.0d0, 1d-12), 'linear3')
    st = rm_linear3([0.0d0, 1.0d0], [0.0d0, 1.0d0], [0.0d0, 1.0d0], z8(1:7), [0.5d0, 0.5d0, 0.5d0], o4)
    call check(st /= 0, 'linear3: z of the wrong length')
    ! the same function on a 4 x 4 x 4 grid for the tricubic
    gx = [0.0d0, 1.0d0, 2.0d0, 3.0d0]
    gy = gx
    gw = gx
    do i = 1, 4
      do j = 1, 4
        do k = 1, 4
          z3((i - 1) * 16 + (j - 1) * 4 + k) = gx(i) + 2.0d0 * gy(j) + 3.0d0 * gw(k)
        end do
      end do
    end do
    st = rm_tricubic_slopes(gx, gy, gw, z3, sl)
    print *, 'DBG slopes', st, rm_status_message(iand(st,255))
    call check(st == 0, 'tricubic_slopes')
    st = rm_tricubic(gx, gy, gw, z3, sl, [1.5d0, 1.25d0, 1.75d0], o4)
    call check(st == 0 .and. near(o4(1), 1.5d0 + 2.5d0 + 5.25d0, 1d-8) .and. near(o4(2), 1.0d0, 1d-8), 'tricubic')
    st = rm_tricubic_slopes(gx, gy, gw, z3, sl(1:3))
    call check(st /= 0, 'tricubic_slopes: slopes too short')
    st = rm_tricubic(gx, gy, gw, z3, sl, [9.0d0, 1.25d0, 1.75d0], o4)
    call check(st /= 0, 'tricubic: p outside')
  end subroutine

  subroutine exact_scattered()
    real(c_double) :: pts(6), y(6), coef(30), cond, o
    integer :: st, i
    do i = 1, 6
      pts(i) = real(i - 1, c_double)
      y(i) = 1.0d0 + 0.5d0 * pts(i)
    end do
    st = rm_rbf_fit(1, 1, pts, y, 1.0d0, 0.0d0, coef, cond)
    print *, 'DBG rbf', st, rm_status_message(iand(st,255)), cond
    call check(st == 0 .and. cond >= 1.0d0, 'rbf_fit')
    st = rm_rbf_value(1, 1, pts, coef, 1.0d0, [2.0d0], o)
    call check(st == 0 .and. near(o, 2.0d0, 1d-8), 'rbf_value at a data point')
    st = rm_rbf_value(1, 1, pts, coef, 1.0d0, [2.5d0], o)
    call check(st == 0 .and. near(o, 2.25d0, 1d-6), 'rbf_value between points')
    st = rm_rbf_fit(9, 1, pts, y, 1.0d0, 0.0d0, coef, cond)
    call check(st /= 0, 'rbf_fit: kernel code is not valid')
    st = rm_rbf_fit(1, 4, pts, y, 1.0d0, 0.0d0, coef, cond)
    call check(st /= 0, 'rbf_fit: dim 4')
    st = rm_idw_value(1, pts, y, 2, [3.0d0], o)
    call check(st == 0 .and. near(o, 2.5d0, 1d-8), 'idw_value at a data point')
    st = rm_idw_value(1, pts, y, 0, [3.0d0], o)
    call check(st /= 0, 'idw_value: power 0')
  end subroutine

end program more
