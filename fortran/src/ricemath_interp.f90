!> Interpolation for Fortran: a thin layer over the C library (double precision).
!>
!> Every routine returns a status. Zero means success. A non-zero status
!> is an error and the program goes on. rm_status_message turns a status into words.
!> Arrays are plain Fortran arrays. Index results count from 1.
module ricemath_interp
  use, intrinsic :: iso_c_binding
  use ricemath_interp_c
  implicit none
  private

  public :: rm_ok, rm_too_few_points, rm_not_increasing, rm_not_finite, rm_length_mismatch
  public :: rm_buffer_too_short, rm_invalid_input, rm_outside_grid, rm_out_of_range
  public :: rm_end_not_a_knot, rm_end_natural, rm_end_clamped, rm_end_second_derivative
  public :: rm_cubic_spline_slopes, rm_periodic_spline_slopes, rm_pchip_slopes
  public :: rm_akima_slopes, rm_makima_slopes
  public :: rm_check_grid, rm_check_values, rm_find_interval
  public :: rm_linear_eval, rm_linear_integral, rm_cubic_eval, rm_cubic_integral
  public :: rm_linear_values, rm_cubic_values
  public :: rm_bilinear, rm_bicubic_slopes, rm_bicubic
  public :: rm_status_message, rm_version

  integer, parameter :: rm_ok = 0
  integer, parameter :: rm_too_few_points = 1
  integer, parameter :: rm_not_increasing = 2
  integer, parameter :: rm_not_finite = 3
  integer, parameter :: rm_length_mismatch = 4
  integer, parameter :: rm_buffer_too_short = 5
  integer, parameter :: rm_invalid_input = 6
  integer, parameter :: rm_outside_grid = 7
  integer, parameter :: rm_out_of_range = 8
  integer, parameter :: rm_end_not_a_knot = 0
  integer, parameter :: rm_end_natural = 1
  integer, parameter :: rm_end_clamped = 2
  integer, parameter :: rm_end_second_derivative = 3

contains

  !> The C status is a code in the low byte and a position above it. Keep the whole value.
  pure function ext_flag(extrapolate) result(f)
    logical, intent(in), optional :: extrapolate
    integer(c_int32_t) :: f
    f = RM_INTERP_EXT_ERROR
    if (present(extrapolate)) then
      if (extrapolate) f = RM_INTERP_EXT_END_PIECE
    end if
  end function

  function from_c_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function

  !> Words for a status.
  function rm_status_message(status) result(s)
    integer, intent(in) :: status
    character(len=:), allocatable :: s
    s = from_c_string(rm_interp_status_name(int(status, c_int32_t)))
  end function

  !> The library version.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = from_c_string(rm_interp_version())
  end function

  ! ---------------- slopes ----------------

  !> Slopes of a cubic spline. kind: rm_end_* (default not-a-knot). left, right: the end values
  !> for clamped (slopes) or second_derivative.
  subroutine rm_cubic_spline_slopes(x, y, d, status, kind, left, right)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: d(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: kind
    real(c_double), intent(in), optional :: left, right
    real(c_double), allocatable, target :: work(:)
    type(rm_interp_end) :: e
    e%kind = RM_INTERP_END_NOT_A_KNOT
    if (present(kind)) e%kind = int(kind, c_int32_t)
    e%left = 0.0_c_double
    e%right = 0.0_c_double
    if (present(left)) e%left = left
    if (present(right)) e%right = right
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    allocate (work(max(size(x), 1)))
    status = int(rm_interp_cubic_spline_slopes(c_loc(x), c_loc(y), int(size(x), c_size_t), e, &
                                               c_loc(work), c_loc(d), c_null_ptr))
  end subroutine

  subroutine rm_periodic_spline_slopes(x, y, d, status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: d(:)
    integer, intent(out) :: status
    real(c_double), allocatable, target :: work(:)
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    allocate (work(max(2 * size(x), 1)))
    status = int(rm_interp_periodic_spline_slopes(c_loc(x), c_loc(y), int(size(x), c_size_t), &
                                                  c_loc(work), c_loc(d), c_null_ptr))
  end subroutine

  subroutine rm_pchip_slopes(x, y, d, status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: d(:)
    integer, intent(out) :: status
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    status = int(rm_interp_pchip_slopes(c_loc(x), c_loc(y), int(size(x), c_size_t), c_loc(d), c_null_ptr))
  end subroutine

  subroutine rm_akima_slopes(x, y, d, status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: d(:)
    integer, intent(out) :: status
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    status = int(rm_interp_akima_slopes(c_loc(x), c_loc(y), int(size(x), c_size_t), c_loc(d), c_null_ptr))
  end subroutine

  subroutine rm_makima_slopes(x, y, d, status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(out), contiguous, target :: d(:)
    integer, intent(out) :: status
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    status = int(rm_interp_makima_slopes(c_loc(x), c_loc(y), int(size(x), c_size_t), c_loc(d), c_null_ptr))
  end subroutine

  !> Status for the sizes of x, y and the output d. A buffer that is too small is caught here.
  pure function len_status(nx, ny, nd) result(s)
    integer, intent(in) :: nx, ny, nd
    integer :: s
    s = rm_ok
    if (nx /= ny) then
      s = rm_length_mismatch
    else if (nd < nx) then
      s = rm_buffer_too_short
    end if
  end function

  ! ---------------- checks ----------------

  subroutine rm_check_grid(x, min_points, status)
    real(c_double), intent(in), contiguous, target :: x(:)
    integer, intent(in) :: min_points
    integer, intent(out) :: status
    if (min_points < 0) then
      status = rm_invalid_input
      return
    end if
    status = int(rm_interp_check_grid(c_loc(x), int(size(x), c_size_t), int(min_points, c_size_t), c_null_ptr))
  end subroutine

  subroutine rm_check_values(v, status)
    real(c_double), intent(in), contiguous, target :: v(:)
    integer, intent(out) :: status
    status = int(rm_interp_check_values(c_loc(v), int(size(v), c_size_t), c_null_ptr))
  end subroutine

  !> The piece (1 to n-1) that holds t.
  subroutine rm_find_interval(x, t, piece, status)
    real(c_double), intent(in), contiguous, target :: x(:)
    real(c_double), intent(in) :: t
    integer, intent(out) :: piece, status
    integer(c_size_t), target :: idx
    idx = 0
    piece = 0
    status = int(rm_interp_find_interval(c_loc(x), int(size(x), c_size_t), t, c_loc(idx), c_null_ptr))
    if (status == 0) piece = int(idx) + 1
  end subroutine

  ! ---------------- one curve ----------------

  !> Linear: value and first derivative in out(1:2).
  subroutine rm_linear_eval(x, y, t, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out), target :: out(2)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    out = 0.0_c_double
    status = len_status(size(x), size(y), size(x))
    if (status /= 0) return
    c = make_curve(x, y, c_null_ptr, extrapolate)
    status = int(rm_interp_linear_eval(c_loc(c), t, c_loc(out), c_null_ptr))
  end subroutine

  subroutine rm_linear_integral(x, y, a, b, area, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: a, b
    real(c_double), intent(out), target :: area
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    area = 0.0_c_double
    status = len_status(size(x), size(y), size(x))
    if (status /= 0) return
    c = make_curve(x, y, c_null_ptr, extrapolate)
    status = int(rm_interp_linear_integral(c_loc(c), a, b, c_loc(area), c_null_ptr))
  end subroutine

  !> Cubic with slopes d: value, first and second derivative in out(1:3).
  subroutine rm_cubic_eval(x, y, d, t, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), d(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out), target :: out(3)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    out = 0.0_c_double
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    c = make_curve(x, y, c_loc(d), extrapolate)
    status = int(rm_interp_cubic_eval(c_loc(c), t, c_loc(out), c_null_ptr))
  end subroutine

  subroutine rm_cubic_integral(x, y, d, a, b, area, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), d(:)
    real(c_double), intent(in) :: a, b
    real(c_double), intent(out), target :: area
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    area = 0.0_c_double
    status = len_status(size(x), size(y), size(d))
    if (status /= 0) return
    c = make_curve(x, y, c_loc(d), extrapolate)
    status = int(rm_interp_cubic_integral(c_loc(c), a, b, c_loc(area), c_null_ptr))
  end subroutine

  function make_curve(x, y, d, extrapolate) result(c)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    type(c_ptr), intent(in) :: d
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve) :: c
    c%x = c_loc(x)
    c%y = c_loc(y)
    c%d = d
    c%n = int(size(x), c_size_t)
    c%extrapolate = ext_flag(extrapolate)
  end function

  !> Values at the sorted points t (the same length as out).
  subroutine rm_linear_values(x, y, t, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), t(:)
    real(c_double), intent(out), contiguous, target :: out(:)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    status = len_status(size(x), size(y), size(x))
    if (status == 0 .and. size(out) < size(t)) status = rm_buffer_too_short
    if (status /= 0) return
    c = make_curve(x, y, c_null_ptr, extrapolate)
    status = int(rm_interp_linear_values_sorted(c_loc(c), c_loc(t), int(size(t), c_size_t), c_loc(out), c_null_ptr))
  end subroutine

  subroutine rm_cubic_values(x, y, d, t, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), d(:), t(:)
    real(c_double), intent(out), contiguous, target :: out(:)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    type(rm_interp_curve), target :: c
    status = len_status(size(x), size(y), size(d))
    if (status == 0 .and. size(out) < size(t)) status = rm_buffer_too_short
    if (status /= 0) return
    c = make_curve(x, y, c_loc(d), extrapolate)
    status = int(rm_interp_cubic_values_sorted(c_loc(c), c_loc(t), int(size(t), c_size_t), c_loc(out), c_null_ptr))
  end subroutine

  ! ---------------- two dimensions ----------------
  ! z(i, j) is the value at (x(i), y(j)). The routines copy z row by row for the C library.

  function row_copy(z) result(r)
    real(c_double), intent(in) :: z(:, :)
    real(c_double), allocatable, target :: r(:)
    integer :: i, j, nx, ny
    nx = size(z, 1)
    ny = size(z, 2)
    allocate (r(max(nx * ny, 1)))
    do i = 1, nx
      do j = 1, ny
        r((i - 1) * ny + j) = z(i, j)
      end do
    end do
  end function

  !> Value, derivative in x and derivative in y in out(1:3).
  subroutine rm_bilinear(x, y, z, px, py, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: z(:, :), px, py
    real(c_double), intent(out), target :: out(3)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    real(c_double), allocatable, target :: zr(:)
    type(rm_interp_grid2), target :: g
    out = 0.0_c_double
    if (size(z, 1) /= size(x) .or. size(z, 2) /= size(y)) then
      status = rm_length_mismatch
      return
    end if
    zr = row_copy(z)
    g = make_grid(x, y, zr)
    status = int(rm_interp_bilinear(c_loc(g), px, py, ext_flag(extrapolate), c_loc(out), c_null_ptr))
  end subroutine

  function make_grid(x, y, zr) result(g)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in), contiguous, target :: zr(:)
    type(rm_interp_grid2) :: g
    g%x = c_loc(x)
    g%nx = int(size(x), c_size_t)
    g%y = c_loc(y)
    g%ny = int(size(y), c_size_t)
    g%z = c_loc(zr)
  end function

  !> Slopes for rm_bicubic. slopes has 3 * nx * ny elements. Give it to rm_bicubic unchanged.
  subroutine rm_bicubic_slopes(x, y, z, slopes, status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    real(c_double), intent(in) :: z(:, :)
    real(c_double), intent(out), contiguous, target :: slopes(:)
    integer, intent(out) :: status
    real(c_double), allocatable, target :: zr(:), work(:)
    type(rm_interp_grid2), target :: g
    if (size(z, 1) /= size(x) .or. size(z, 2) /= size(y)) then
      status = rm_length_mismatch
      return
    end if
    if (size(slopes) < 3 * size(x) * size(y)) then
      status = rm_buffer_too_short
      return
    end if
    zr = row_copy(z)
    allocate (work(max(3 * max(size(x), size(y)), 1)))
    g = make_grid(x, y, zr)
    status = int(rm_interp_bicubic_slopes(c_loc(g), c_loc(work), c_loc(slopes), c_null_ptr))
  end subroutine

  subroutine rm_bicubic(x, y, z, slopes, px, py, out, status, extrapolate)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), slopes(:)
    real(c_double), intent(in) :: z(:, :), px, py
    real(c_double), intent(out), target :: out(3)
    integer, intent(out) :: status
    logical, intent(in), optional :: extrapolate
    real(c_double), allocatable, target :: zr(:)
    type(rm_interp_grid2), target :: g
    out = 0.0_c_double
    if (size(z, 1) /= size(x) .or. size(z, 2) /= size(y)) then
      status = rm_length_mismatch
      return
    end if
    if (size(slopes) < 3 * size(x) * size(y)) then
      status = rm_buffer_too_short
      return
    end if
    zr = row_copy(z)
    g = make_grid(x, y, zr)
    status = int(rm_interp_bicubic(c_loc(g), c_loc(slopes), px, py, ext_flag(extrapolate), c_loc(out), c_null_ptr))
  end subroutine

end module ricemath_interp
