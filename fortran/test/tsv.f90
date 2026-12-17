!> Small reader for the tab-separated test tables of the repository (tests/fixtures).
module tsv
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_char, c_null_char, c_ptr
  implicit none
  private
  public :: split_tab, parse_list, parse_list32, parse_one, is_dash, fixture_path

  integer, parameter, public :: line_len = 200000

  interface
    !> The C library function strtod: the same reading of decimal, inf and nan as the table writer.
    function c_strtod(str, endptr) bind(c, name="strtod") result(r)
      import :: c_double, c_char, c_ptr
      character(kind=c_char), intent(in) :: str(*)
      type(c_ptr), value :: endptr
      real(c_double) :: r
    end function
  end interface

contains

  function fixture_path(name) result(p)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: p
    p = '../tests/fixtures/'//name
  end function

  !> Split a line at tab characters.
  subroutine split_tab(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start, k, maxw
    character(len=:), allocatable :: tmp(:)
    n = 1
    do i = 1, len(line)
      if (line(i:i) == achar(9)) n = n + 1
    end do
    maxw = len(line)
    allocate (character(len=maxw) :: tmp(n))
    start = 1
    k = 0
    do i = 1, len(line) + 1
      if (i == len(line) + 1 .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        if (i <= len(line) .or. .true.) then
          k = k + 1
          tmp(k) = ' '
          if (i > start) tmp(k) = line(start:i - 1)
          start = i + 1
        end if
      end if
    end do
    fields = tmp
  end subroutine

  logical function is_dash(s)
    character(len=*), intent(in) :: s
    is_dash = trim(adjustl(s)) == '-'
  end function

  function parse_one(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double) :: v
    character(kind=c_char, len=:), allocatable :: z
    z = trim(adjustl(s))//c_null_char
    v = c_strtod(z, c_null_ptr_value())
  end function

  function c_null_ptr_value() result(p)
    use, intrinsic :: iso_c_binding, only: c_null_ptr
    type(c_ptr) :: p
    p = c_null_ptr
  end function

  !> Parse "1.0,2.0,3.0" (or "-": empty list).
  function parse_list(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double), allocatable :: v(:)
    integer :: i, n, j, k
    character(len=:), allocatable :: t
    t = trim(adjustl(s))
    if (t == '-' .or. len(t) == 0) then
      allocate (v(0))
      return
    end if
    n = 1
    do i = 1, len(t)
      if (t(i:i) == ',') n = n + 1
    end do
    allocate (v(n))
    do i = 1, len(t)
      if (t(i:i) == ',') t(i:i) = ' '
    end do
    k = 1
    do i = 1, size(v)
      do while (k <= len(t))
        if (t(k:k) /= ' ') exit
        k = k + 1
      end do
      j = k
      do while (j <= len(t))
        if (t(j:j) == ' ') exit
        j = j + 1
      end do
      v(i) = parse_one(t(k:j - 1))
      k = j
    end do
  end function

  function parse_list32(s) result(v)
    character(len=*), intent(in) :: s
    real(c_float), allocatable :: v(:)
    real(c_double), allocatable :: w(:)
    w = parse_list(s)
    allocate (v(size(w)))
    v = real(w, c_float)
  end function

end module tsv
