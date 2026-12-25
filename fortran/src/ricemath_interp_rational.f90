!> Floater-Hormann rational interpolation for Fortran: raw C interfaces and thin wrappers.
!> Double precision names are rm_<name>; single precision names end in _f32. Each function returns a
!> status (0 is success; see rm_status_message in ricemath_interp). The curve has no poles.
!> The nodes x rise; d is the blending degree, 0 to size(x) - 1. extrapolate: .true. continues the formula
!> outside the nodes; the default is an error.
module ricemath_interp_rational
  use, intrinsic :: iso_c_binding
  implicit none
  private

  public :: rm_floater_hormann_weights, rm_floater_hormann_weights_f32
  public :: rm_barycentric_rational_eval, rm_barycentric_rational_eval_f32
  public :: rm_barycentric_rational_derivative, rm_barycentric_rational_derivative_f32
  public :: rm_floater_hormann, rm_floater_hormann_f32

  interface
    function rm_interp_floater_hormann_weights(x, n, d, w, detail) bind(c, name="rm_interp_floater_hormann_weights")
      import
      type(c_ptr), value :: x, w, detail
      integer(c_size_t), value :: n, d
      integer(c_int32_t) :: rm_interp_floater_hormann_weights
    end function
    function rm_interp_barycentric_rational_eval(x, y, w, n, t, ext, out, detail) &
        bind(c, name="rm_interp_barycentric_rational_eval")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n
      real(c_double), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_barycentric_rational_eval
    end function
    function rm_interp_barycentric_rational_derivative(x, y, w, n, t, ext, out, detail) &
        bind(c, name="rm_interp_barycentric_rational_derivative")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n
      real(c_double), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_barycentric_rational_derivative
    end function
    function rm_interp_floater_hormann(x, y, n, d, w, t, ext, out, detail) bind(c, name="rm_interp_floater_hormann")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n, d
      real(c_double), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_floater_hormann
    end function
    function rm_interp_floater_hormann_weights_f32(x, n, d, w, detail) bind(c, name="rm_interp_floater_hormann_weights_f32")
      import
      type(c_ptr), value :: x, w, detail
      integer(c_size_t), value :: n, d
      integer(c_int32_t) :: rm_interp_floater_hormann_weights_f32
    end function
    function rm_interp_barycentric_rational_eval_f32(x, y, w, n, t, ext, out, detail) &
        bind(c, name="rm_interp_barycentric_rational_eval_f32")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n
      real(c_float), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_barycentric_rational_eval_f32
    end function
    function rm_interp_barycentric_rational_derivative_f32(x, y, w, n, t, ext, out, detail) &
        bind(c, name="rm_interp_barycentric_rational_derivative_f32")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n
      real(c_float), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_barycentric_rational_derivative_f32
    end function
    function rm_interp_floater_hormann_f32(x, y, n, d, w, t, ext, out, detail) bind(c, name="rm_interp_floater_hormann_f32")
      import
      type(c_ptr), value :: x, y, w, out, detail
      integer(c_size_t), value :: n, d
      real(c_float), value :: t
      integer(c_int32_t), value :: ext
      integer(c_int32_t) :: rm_interp_floater_hormann_f32
    end function
  end interface

contains

  integer(c_int32_t) function ext_flag(extrapolate)
    logical, intent(in), optional :: extrapolate
    ext_flag = 0
    if (present(extrapolate)) then
      if (extrapolate) ext_flag = 1
    end if
  end function

  integer function rm_floater_hormann_weights(x, d, w) result(status)
    real(c_double), intent(in), contiguous, target :: x(:)
    integer, intent(in) :: d
    real(c_double), intent(out), contiguous, target :: w(:)
    w = 0
    status = int(rm_interp_floater_hormann_weights(c_loc(x), int(size(x), c_size_t), int(d, c_size_t), c_loc(w), c_null_ptr))
  end function

  integer function rm_barycentric_rational_eval(x, y, w, t, v, extrapolate) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), w(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_barycentric_rational_eval(c_loc(x), c_loc(y), c_loc(w), int(size(x), c_size_t), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_barycentric_rational_derivative(x, y, w, t, v, extrapolate) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:), w(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_barycentric_rational_derivative(c_loc(x), c_loc(y), c_loc(w), int(size(x), c_size_t), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_floater_hormann(x, y, d, t, v, extrapolate) result(status)
    real(c_double), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: d
    real(c_double), intent(in) :: t
    real(c_double), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    real(c_double), allocatable, target :: work(:)
    allocate (work(max(1, size(x))))
    work = 0
    v = 0
    status = int(rm_interp_floater_hormann(c_loc(x), c_loc(y), int(size(x), c_size_t), int(d, c_size_t), c_loc(work), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_floater_hormann_weights_f32(x, d, w) result(status)
    real(c_float), intent(in), contiguous, target :: x(:)
    integer, intent(in) :: d
    real(c_float), intent(out), contiguous, target :: w(:)
    w = 0
    status = int(rm_interp_floater_hormann_weights_f32(c_loc(x), int(size(x), c_size_t), int(d, c_size_t), c_loc(w), c_null_ptr))
  end function

  integer function rm_barycentric_rational_eval_f32(x, y, w, t, v, extrapolate) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:), w(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_barycentric_rational_eval_f32(c_loc(x), c_loc(y), c_loc(w), int(size(x), c_size_t), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_barycentric_rational_derivative_f32(x, y, w, t, v, extrapolate) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:), w(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    v = 0
    status = int(rm_interp_barycentric_rational_derivative_f32(c_loc(x), c_loc(y), c_loc(w), int(size(x), c_size_t), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function

  integer function rm_floater_hormann_f32(x, y, d, t, v, extrapolate) result(status)
    real(c_float), intent(in), contiguous, target :: x(:), y(:)
    integer, intent(in) :: d
    real(c_float), intent(in) :: t
    real(c_float), intent(out), target :: v
    logical, intent(in), optional :: extrapolate
    real(c_float), allocatable, target :: work(:)
    allocate (work(max(1, size(x))))
    work = 0
    v = 0
    status = int(rm_interp_floater_hormann_f32(c_loc(x), c_loc(y), int(size(x), c_size_t), int(d, c_size_t), c_loc(work), t, &
                 ext_flag(extrapolate), c_loc(v), c_null_ptr))
  end function
end module ricemath_interp_rational
