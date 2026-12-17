!> One complete example: a spline through four points, a value, an area and an error.
program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_interp
  implicit none
  real(c_double) :: x(4), y(4), d(4), out(3), area
  integer :: status

  x = [0.0_c_double, 1.0_c_double, 2.0_c_double, 4.0_c_double]
  y = [1.0_c_double, 3.0_c_double, 2.0_c_double, 5.0_c_double]

  call rm_cubic_spline_slopes(x, y, d, status)
  if (status /= rm_ok) error stop 'slopes failed'
  print '(a,4(1x,f0.6))', 'slopes:', d

  call rm_cubic_eval(x, y, d, 3.0_c_double, out, status)
  print '(a,3(1x,f0.6))', 'value, d1, d2 at 3:', out

  call rm_cubic_integral(x, y, d, 0.0_c_double, 4.0_c_double, area, status)
  print '(a,1x,f0.6)', 'integral 0 to 4:', area

  call rm_cubic_eval(x, y, d, 5.0_c_double, out, status)
  print '(a,i0,2a)', 'outside: status ', status, ' = ', rm_status_message(status)
end program example
