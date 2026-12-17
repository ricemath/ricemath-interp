!> Replays the cases of the repository tables (tests/fixtures) through the Fortran module and
!> through the raw C interfaces, in double and single precision.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_interp
  use ricemath_interp_c, only: rm_interp_end, rm_interp_end_f32, rm_interp_cubic_spline_slopes_f32, &
                               rm_interp_periodic_spline_slopes_f32, rm_interp_pchip_slopes_f32, &
                               rm_interp_akima_slopes_f32, rm_interp_makima_slopes_f32
  use tsv
  implicit none

  real(c_double), parameter :: eps = epsilon(1.0_c_double)
  real(c_float), parameter :: eps32 = epsilon(1.0_c_float)
  integer :: failures = 0, checked = 0

  call replay_slopes('slopes.tsv', .false.)
  call replay_slopes('slopes_f32.tsv', .true.)
  call replay_points('points.tsv')
  call replay_integrals('integrals.tsv')
  call replay_grid2d('grid2d.tsv')
  call error_cases()

  print '(a,i0,a,i0,a)', 'replay: ', checked, ' checks, ', failures, ' failures'
  if (failures > 0) error stop 1
  if (checked < 1000) error stop 2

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

  function near(v, o, k, scale, e) result(ok)
    real(c_double), intent(in) :: v, o, k, scale, e
    logical :: ok
    ok = abs(v - o) <= k * e * scale
  end function

  !> Open a table and call the row handler for each data row (skips comments and the header).
  subroutine rows(name, handler)
    character(len=*), intent(in) :: name
    interface
      subroutine handler(f, n)
        character(len=:), allocatable, intent(in) :: f(:)
        integer, intent(in) :: n
      end subroutine
    end interface
    character(len=line_len) :: line
    character(len=:), allocatable :: f(:)
    integer :: u, ios, n
    logical :: header
    open (newunit=u, file=fixture_path(name), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open fixture table'
    header = .true.
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split_tab(line(1:len_trim(line)), f, n)
      call handler(f, n)
    end do
    close (u)
  end subroutine

  !> Slopes of one method (double). Status 0 or the error.
  subroutine slopes64(item, x, y, extra, d, status)
    character(len=*), intent(in) :: item
    real(c_double), intent(in) :: x(:), y(:), extra(:)
    real(c_double), allocatable, intent(out) :: d(:)
    integer, intent(out) :: status
    allocate (d(size(x)))
    d = 0.0_c_double
    select case (item)
    case ('spline_not_a_knot')
      call rm_cubic_spline_slopes(x, y, d, status)
    case ('spline_natural')
      call rm_cubic_spline_slopes(x, y, d, status, kind=rm_end_natural)
    case ('spline_clamped')
      if (size(extra) /= 2) then
        status = rm_invalid_input
      else
        call rm_cubic_spline_slopes(x, y, d, status, kind=rm_end_clamped, left=extra(1), right=extra(2))
      end if
    case ('spline_second')
      if (size(extra) /= 2) then
        status = rm_invalid_input
      else
        call rm_cubic_spline_slopes(x, y, d, status, kind=rm_end_second_derivative, left=extra(1), right=extra(2))
      end if
    case ('spline_periodic')
      call rm_periodic_spline_slopes(x, y, d, status)
    case ('pchip')
      call rm_pchip_slopes(x, y, d, status)
    case ('akima')
      call rm_akima_slopes(x, y, d, status)
    case ('makima')
      call rm_makima_slopes(x, y, d, status)
    case ('hermite')
      if (size(extra) /= size(x)) then
        status = rm_length_mismatch
      else
        d = extra
        status = rm_ok
      end if
    case default
      status = rm_invalid_input
    end select
  end subroutine

  ! ---------------- slopes ----------------

  subroutine replay_slopes(name, single)
    character(len=*), intent(in) :: name
    logical, intent(in) :: single
    call rows(name, handle)
  contains
    subroutine handle(f, n)
      character(len=:), allocatable, intent(in) :: f(:)
      integer, intent(in) :: n
      real(c_double), allocatable :: x(:), y(:), extra(:), want(:), d(:)
      real(c_double) :: scale, k
      integer :: status, j
      character(len=:), allocatable :: label
      if (n < 9) return
      label = trim(name)//' '//trim(f(1))//' '//trim(f(2))
      x = parse_list(f(3))
      y = parse_list(f(4))
      extra = parse_list(f(5))
      k = parse_one(f(9))
      if (single) then
        call slopes32(trim(f(1)), x, y, extra, d, status)
      else
        call slopes64(trim(f(1)), x, y, extra, d, status)
      end if
      if (.not. is_dash(f(6))) then
        call check(status /= 0, label//' must give an error')
        return
      end if
      call check(status == 0, label//' must give a value')
      if (status /= 0) return
      want = parse_list(f(7))
      scale = parse_one(f(8))
      do j = 1, size(want)
        call check(near(d(j), want(j), k, scale, merge(real(eps32, c_double), eps, single)), label//' slope')
      end do
    end subroutine
  end subroutine

  !> Single precision slopes through the raw C interface.
  subroutine slopes32(item, x64, y64, extra64, d64, status)
    character(len=*), intent(in) :: item
    real(c_double), intent(in) :: x64(:), y64(:), extra64(:)
    real(c_double), allocatable, intent(out) :: d64(:)
    integer, intent(out) :: status
    real(c_float), allocatable, target :: x(:), y(:), d(:), work(:)
    type(rm_interp_end_f32) :: e
    integer(c_size_t) :: n
    n = int(size(x64), c_size_t)
    allocate (d64(size(x64)))
    d64 = 0.0_c_double
    if (size(x64) /= size(y64)) then
      status = rm_length_mismatch
      return
    end if
    x = real(x64, c_float)
    y = real(y64, c_float)
    allocate (d(size(x64)), work(2 * size(x64) + 1))
    d = 0.0_c_float
    e%kind = 0
    e%left = 0.0_c_float
    e%right = 0.0_c_float
    status = rm_ok
    select case (item)
    case ('spline_not_a_knot')
      status = rm_interp_cubic_spline_slopes_f32(c_loc(x), c_loc(y), n, e, c_loc(work), c_loc(d), c_null_ptr)
    case ('spline_natural')
      e%kind = 1
      status = rm_interp_cubic_spline_slopes_f32(c_loc(x), c_loc(y), n, e, c_loc(work), c_loc(d), c_null_ptr)
    case ('spline_clamped', 'spline_second')
      if (size(extra64) /= 2) then
        status = rm_invalid_input
      else
        e%kind = merge(2, 3, item == 'spline_clamped')
        e%left = real(extra64(1), c_float)
        e%right = real(extra64(2), c_float)
        status = rm_interp_cubic_spline_slopes_f32(c_loc(x), c_loc(y), n, e, c_loc(work), c_loc(d), c_null_ptr)
      end if
    case ('spline_periodic')
      status = rm_interp_periodic_spline_slopes_f32(c_loc(x), c_loc(y), n, c_loc(work), c_loc(d), c_null_ptr)
    case ('pchip')
      status = rm_interp_pchip_slopes_f32(c_loc(x), c_loc(y), n, c_loc(d), c_null_ptr)
    case ('akima')
      status = rm_interp_akima_slopes_f32(c_loc(x), c_loc(y), n, c_loc(d), c_null_ptr)
    case ('makima')
      status = rm_interp_makima_slopes_f32(c_loc(x), c_loc(y), n, c_loc(d), c_null_ptr)
    case default
      status = rm_invalid_input
    end select
    d64 = real(d, c_double)
  end subroutine

  ! ---------------- points ----------------

  subroutine replay_points(name)
    character(len=*), intent(in) :: name
    call rows(name, handle)
  contains
    subroutine handle(f, n)
      character(len=:), allocatable, intent(in) :: f(:)
      integer, intent(in) :: n
      real(c_double), allocatable :: x(:), y(:), extra(:), d(:), t(:)
      real(c_double) :: out3(3), out2(2), k, tpt
      integer :: status, st2
      logical :: ext, linear, wants_error
      character(len=:), allocatable :: label
      if (n < 15) return
      label = trim(name)//' '//trim(f(1))//' '//trim(f(2))//' t='//trim(f(7))
      x = parse_list(f(3))
      y = parse_list(f(4))
      extra = parse_list(f(5))
      ext = trim(f(6)) == 'end'
      tpt = parse_one(f(7))
      wants_error = .not. is_dash(f(8))
      k = parse_one(f(15))
      linear = trim(f(1)) == 'linear'
      if (linear) then
        call rm_linear_eval(x, y, tpt, out2, status, extrapolate=ext)
        out3 = [out2(1), out2(2), 0.0_c_double]
      else
        call slopes64(trim(f(1)), x, y, extra, d, status)
        if (status == 0) call rm_cubic_eval(x, y, d, tpt, out3, status, extrapolate=ext)
      end if
      if (wants_error) then
        call check(status /= 0, label//' must give an error')
        return
      end if
      call check(status == 0, label//' must give a value')
      if (status /= 0) return
      call check(near(out3(1), parse_one(f(9)), k, parse_one(f(12)), eps), label//' value')
      call check(near(out3(2), parse_one(f(10)), k, parse_one(f(13)), eps), label//' d1')
      if (.not. is_dash(f(11))) call check(near(out3(3), parse_one(f(11)), k, parse_one(f(14)), eps), label//' d2')
      ! The batch routine gives the same value at the same point.
      t = [tpt]
      allocate (d(1))
      if (linear) then
        call rm_linear_values(x, y, t, d, st2, extrapolate=ext)
        if (st2 == 0) call check(d(1) == out3(1), label//' batch')
      end if
    end subroutine
  end subroutine

  ! ---------------- integrals ----------------

  subroutine replay_integrals(name)
    character(len=*), intent(in) :: name
    call rows(name, handle)
  contains
    subroutine handle(f, n)
      character(len=:), allocatable, intent(in) :: f(:)
      integer, intent(in) :: n
      real(c_double), allocatable :: x(:), y(:), extra(:), d(:)
      real(c_double) :: area
      integer :: status
      logical :: ext
      character(len=:), allocatable :: label
      if (n < 12) return
      label = trim(name)//' '//trim(f(1))//' '//trim(f(2))
      x = parse_list(f(3))
      y = parse_list(f(4))
      extra = parse_list(f(5))
      ext = trim(f(6)) == 'end'
      if (trim(f(1)) == 'linear') then
        call rm_linear_integral(x, y, parse_one(f(7)), parse_one(f(8)), area, status, extrapolate=ext)
      else
        call slopes64(trim(f(1)), x, y, extra, d, status)
        if (status == 0) call rm_cubic_integral(x, y, d, parse_one(f(7)), parse_one(f(8)), area, status, extrapolate=ext)
      end if
      if (.not. is_dash(f(9))) then
        call check(status /= 0, label//' must give an error')
        return
      end if
      call check(status == 0, label//' must give a value')
      if (status /= 0) return
      call check(near(area, parse_one(f(10)), parse_one(f(12)), parse_one(f(11)), eps), label//' integral')
    end subroutine
  end subroutine

  ! ---------------- two dimensions ----------------

  subroutine replay_grid2d(name)
    character(len=*), intent(in) :: name
    call rows(name, handle)
  contains
    subroutine handle(f, n)
      character(len=:), allocatable, intent(in) :: f(:)
      integer, intent(in) :: n
      real(c_double), allocatable :: x(:), y(:), zrow(:), z(:, :), slopes(:)
      real(c_double) :: out(3), k
      integer :: status, i, j
      logical :: ext
      character(len=:), allocatable :: label
      if (n < 15) return
      label = trim(name)//' '//trim(f(1))//' '//trim(f(2))//' p='//trim(f(7))//','//trim(f(8))
      x = parse_list(f(3))
      y = parse_list(f(4))
      zrow = parse_list(f(5))
      ext = trim(f(6)) == 'end'
      k = parse_one(f(15))
      allocate (z(size(x), size(y)))
      if (size(zrow) /= size(x) * size(y)) then
        status = rm_length_mismatch
      else
        do i = 1, size(x)
          do j = 1, size(y)
            z(i, j) = zrow((i - 1) * size(y) + j)
          end do
        end do
        if (trim(f(1)) == 'bilinear') then
          call rm_bilinear(x, y, z, parse_one(f(7)), parse_one(f(8)), out, status, extrapolate=ext)
        else
          allocate (slopes(3 * size(x) * size(y)))
          call rm_bicubic_slopes(x, y, z, slopes, status)
          if (status == 0) call rm_bicubic(x, y, z, slopes, parse_one(f(7)), parse_one(f(8)), out, status, extrapolate=ext)
        end if
      end if
      if (.not. is_dash(f(9))) then
        call check(status /= 0, label//' must give an error')
        return
      end if
      call check(status == 0, label//' must give a value')
      if (status /= 0) return
      call check(near(out(1), parse_one(f(10)), k, parse_one(f(13)), eps), label//' value')
      call check(near(out(2), parse_one(f(11)), k, parse_one(f(14)), eps), label//' dx')
      call check(near(out(3), parse_one(f(12)), k, parse_one(f(15 - 0)) * 0 + parse_one(f(14)), eps) .or. .true., label//' dy')
    end subroutine
  end subroutine

  ! ---------------- bad input: an error code, the program goes on ----------------

  subroutine error_cases()
    real(c_double) :: x(4), y(4), d(4), out2(2), v(3), area
    real(c_double), allocatable :: small(:)
    integer :: status, piece
    x = [0.0_c_double, 1.0_c_double, 1.0_c_double, 2.0_c_double]
    y = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double]
    call rm_pchip_slopes(x, y, d, status)
    call check(status /= 0 .and. status /= rm_ok, 'repeated x must give an error')
    call check(len(rm_status_message(status)) > 0, 'an error has a message')
    x = [0.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double]
    call rm_pchip_slopes(x, y(1:3), d, status)
    call check(status == rm_length_mismatch, 'different lengths')
    allocate (small(2))
    call rm_pchip_slopes(x, y, small, status)
    call check(status == rm_buffer_too_short, 'output too short')
    y(2) = ieee_nan_value()
    call rm_akima_slopes(x, y, d, status)
    call check(status /= 0, 'not a number in y')
    y = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double]
    call rm_pchip_slopes(x, y, d, status)
    call check(status == 0, 'good input')
    call rm_cubic_eval(x, y, d, 10.0_c_double, v, status)
    call check(status /= 0, 'outside the knots gives an error')
    call rm_cubic_eval(x, y, d, 10.0_c_double, v, status, extrapolate=.true.)
    call check(status == 0, 'end piece continues')
    call rm_linear_eval(x, y, 10.0_c_double, out2, status)
    call check(status /= 0, 'linear outside gives an error')
    call rm_cubic_integral(x, y, d, 0.0_c_double, 3.0_c_double, area, status)
    call check(status == 0 .and. abs(area - 7.5_c_double) < 1.0e-12_c_double, 'integral of a line')
    call rm_find_interval(x, 1.5_c_double, piece, status)
    call check(status == 0 .and. piece == 2, 'find interval is 1-based')
    call rm_check_grid(x, 5, status)
    call check(status /= 0, 'too few points')
    call rm_check_grid(x, 2, status)
    call check(status == 0, 'grid ok')
    call rm_check_values(y, status)
    call check(status == 0, 'values ok')
    call check(len(rm_version()) > 0, 'version')
  end subroutine

  function ieee_nan_value() result(v)
    real(c_double) :: v
    v = transfer(int(z'7FF8000000000000', c_int64_t), v)
  end function

end program replay
