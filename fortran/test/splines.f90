!> Replays tests/bspline_data and tests/smoothing_data through ricemath_interp_splines, and checks
!> invalid inputs and single precision.
program splines
  use, intrinsic :: iso_c_binding
  use ricemath_interp
  use ricemath_interp_splines
  use tsv
  implicit none

  real(c_double), parameter :: eps = epsilon(1.0_c_double)
  integer :: failures = 0, checked = 0

  call replay_bspline('../tests/bspline_data/bspline.tsv')
  call replay_smoothing('../tests/smoothing_data/smoothing.tsv')
  call small_cases()
  print '(a,i0,a,i0,a)', 'splines: ', checked, ' checks, ', failures, ' failures'
  if (failures > 0) error stop 1
  if (checked < 300) error stop 2

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    checked = checked + 1
    if (.not. ok) then
      failures = failures + 1
      if (failures <= 20) print '(2a)', 'FAIL: ', what
    end if
  end subroutine

  !> Parse "1;2;3" into reals; empty text gives an empty list.
  function list(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double), allocatable :: v(:)
    integer :: i, n, start, k
    character(len=:), allocatable :: t
    t = trim(adjustl(s))
    if (len(t) == 0) then
      allocate (v(0))
      return
    end if
    n = 1
    do i = 1, len(t)
      if (t(i:i) == ';') n = n + 1
    end do
    allocate (v(n))
    start = 1
    k = 0
    do i = 1, len(t) + 1
      if (i == len(t) + 1) then
        k = k + 1
        v(k) = parse_one(t(start:i - 1))
      else if (t(i:i) == ';') then
        k = k + 1
        v(k) = parse_one(t(start:i - 1))
        start = i + 1
      end if
    end do
  end function

  logical function near(got, want, scale, k_eps)
    real(c_double), intent(in) :: got, want, scale, k_eps
    near = abs(got - want) <= k_eps * eps * max(scale, 1.0_c_double)
  end function

  subroutine replay_bspline(path)
    character(len=*), intent(in) :: path
    character(len=line_len) :: line
    character(len=:), allocatable :: f(:)
    real(c_double), allocatable :: t(:), c(:), ab(:)
    real(c_double) :: v
    integer :: u, ios, n, k, order, st
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 3
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call split_tab(trim(line), f, n)
      if (trim(f(1)) == 'value') then
        t = list(f(3)); c = list(f(4)); k = nint(parse_one(f(2))); order = nint(parse_one(f(6)))
        st = rm_bspline_derivative(t, c, k, parse_one(f(5)), order, v)
        call check(st == 0 .and. near(v, parse_one(f(7)), maxval(abs(c)) * 16.0_c_double**order, 256.0_c_double), 'value row')
      else if (trim(f(1)) == 'integral') then
        t = list(f(3)); c = list(f(4)); ab = list(f(5)); k = nint(parse_one(f(2)))
        st = rm_bspline_integral(t, c, k, ab(1), ab(2), v)
        call check(st == 0 .and. near(v, parse_one(f(7)), maxval(abs(c)), 256.0_c_double), 'integral row')
      end if
    end do
    close (u)
  end subroutine

  subroutine replay_smoothing(path)
    character(len=*), intent(in) :: path
    character(len=line_len) :: line
    character(len=:), allocatable :: f(:)
    real(c_double), allocatable :: x(:), y(:), w(:), want(:), fit(:), slopes(:)
    real(c_double) :: info(3)
    integer :: u, ios, n, st
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 3
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call split_tab(trim(line), f, n)
      if (trim(f(1)) /= 'lam') cycle
      x = list(f(3)); y = list(f(4)); w = list(f(5)); want = list(f(7))
      allocate (fit(size(x)), slopes(size(x)))
      if (size(w) > 0) then
        st = rm_smoothing_spline_lambda(x, y, parse_one(f(6)), fit, slopes, info, w)
      else
        st = rm_smoothing_spline_lambda(x, y, parse_one(f(6)), fit, slopes, info)
      end if
      call check(st == 0 .and. maxval(abs(fit - want)) <= 4096.0_c_double * eps * max(maxval(abs(y)), 1.0_c_double), 'fit row')
      call check(near(info(2), parse_one(f(8)), real(size(x), c_double), 4096.0_c_double), 'edf row')
      deallocate (fit, slopes)
    end do
    close (u)
  end subroutine

  subroutine small_cases()
    real(c_double) :: v, info(3), t(5), c(5), fit(5), slopes(5)
    real(c_float) :: v32
    integer :: st, span
    real(c_double) :: vals(2)
    st = rm_bspline_value([0.0d0, 0.0d0, 1.0d0, 1.0d0], [0.0d0, 1.0d0], 1, 0.25d0, v)
    call check(st == 0 .and. v == 0.25d0, 'page example')
    st = rm_bspline_value_f32([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 0.25, v32)
    call check(st == 0 .and. v32 == 0.25, 'page example f32')
    st = rm_bspline_basis([0.0d0, 0.0d0, 1.0d0, 1.0d0], 1, 0.25d0, vals, span)
    call check(st == 0 .and. abs(vals(1) - 0.75d0) < 1d-15 .and. span == 2, 'basis')
    st = rm_bspline_interpolate([0.0d0, 1.0d0, 2.0d0, 3.0d0, 4.0d0], [1.0d0, 3.0d0, 2.0d0, 5.0d0, 4.0d0], 3, t, c)
    call check(st == 0, 'interpolate')
    st = rm_bspline_value(t, c, 3, 2.0d0, v)
    call check(st == 0 .and. abs(v - 2.0d0) < 1d-12, 'interpolation passes through a point')
    st = rm_smoothing_spline_gcv([0.0d0, 1.0d0, 2.0d0, 3.0d0, 4.0d0], [1.0d0, 3.0d0, 2.0d0, 5.0d0, 4.0d0], fit, slopes, info)
    call check(st == 0, 'gcv')
    ! invalid inputs
    st = rm_bspline_value([0.0d0, 0.0d0, 1.0d0, 1.0d0], [0.0d0, 1.0d0], 1, 5.0d0, v)
    call check(iand(st, 255) == rm_outside_grid, 'x outside the knots')
    st = rm_bspline_value([0.0d0, 0.0d0, 1.0d0, 1.0d0], [0.0d0, 1.0d0], 9, 0.5d0, v)
    call check(iand(st, 255) == rm_invalid_input, 'degree above 7')
    st = rm_smoothing_spline_lambda([0.0d0, 1.0d0, 2.0d0, 3.0d0, 4.0d0], [1.0d0, 3.0d0, 2.0d0, 5.0d0, 4.0d0], -1.0d0, fit, slopes, info)
    call check(iand(st, 255) == rm_invalid_input, 'negative lambda')
  end subroutine

end program splines
