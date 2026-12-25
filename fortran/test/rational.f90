!> Floater-Hormann functions through ricemath_interp_rational: the exact cubic of the Rust tests
!> (value 1e-11, derivative 1e-9), single precision, and invalid inputs.
program rational
  use, intrinsic :: iso_c_binding
  use ricemath_interp
  use ricemath_interp_rational
  implicit none

  real(c_double), parameter :: x(7) = [0.0d0, 0.3d0, 0.5d0, 1.1d0, 1.4d0, 2.0d0, 2.7d0]
  real(c_double) :: y(7), w(7), v, dv, v2
  real(c_float) :: xf(7), yf(7), wf(7), vf
  real(c_double), parameter :: ts(5) = [0.1d0, 0.77d0, 1.25d0, 1.9d0, 2.4d0]
  integer :: failures = 0, checked = 0, st, i

  y = p(x)
  st = rm_floater_hormann_weights(x, 3, w)
  call check(st == 0, 'weights')
  do i = 1, 5
    st = rm_barycentric_rational_eval(x, y, w, ts(i), v)
    call check(st == 0 .and. abs(v - p(ts(i))) < 1d-11, 'value')
    st = rm_barycentric_rational_derivative(x, y, w, ts(i), dv)
    call check(st == 0 .and. abs(dv - dp(ts(i))) < 1d-9, 'derivative')
    st = rm_floater_hormann(x, y, 3, ts(i), v2)
    call check(st == 0 .and. abs(v2 - p(ts(i))) < 1d-11, 'one call')
  end do
  xf = real(x, c_float)
  yf = real(y, c_float)
  st = rm_floater_hormann_weights_f32(xf, 3, wf)
  st = rm_barycentric_rational_eval_f32(xf, yf, wf, 1.25, vf)
  call check(st == 0 .and. abs(real(vf, c_double) - p(1.25d0)) < 1d-3, 'f32 value')
  st = rm_floater_hormann_f32(xf, yf, 3, 1.25, vf)
  call check(st == 0 .and. abs(real(vf, c_double) - p(1.25d0)) < 1d-3, 'f32 one call')
  ! invalid inputs
  st = rm_floater_hormann(x, y, 3, 9.0d0, v)
  call check(iand(st, 255) == rm_outside_grid, 't outside the nodes')
  st = rm_floater_hormann(x, y, 3, 9.0d0, v, .true.)
  call check(st == 0 .and. abs(v - p(9.0d0)) < 1d-6, 'formula past the ends')
  st = rm_floater_hormann_weights(x, 7, w)
  call check(st /= 0, 'd too large')
  print '(a,i0,a,i0,a)', 'rational: ', checked, ' checks, ', failures, ' failures'
  if (failures > 0) error stop 1

contains

  elemental function p(t) result(r)
    real(c_double), intent(in) :: t
    real(c_double) :: r
    r = 1.0d0 - 2.0d0 * t + 0.5d0 * t * t - t * t * t
  end function

  elemental function dp(t) result(r)
    real(c_double), intent(in) :: t
    real(c_double) :: r
    r = -2.0d0 + t - 3.0d0 * t * t
  end function

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    checked = checked + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine

end program rational
