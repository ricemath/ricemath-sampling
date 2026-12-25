!> Replays the rows of tests/fixtures/values.tsv for the float samplers through the Fortran
!> binding. Row check: |y - o| <= k * eps * scale (exact bits when scale is 0), eps = 2^-52.
!> Run from the folder fortran/.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  use rm_test_source
  implicit none
  character(len=1024) :: path, dir
  character(len=4096) :: line
  character(len=256) :: f(9)
  integer :: u, ios, rows, bad, errrows
  real(c_double), parameter :: eps = 2.0_c_double**(-52)

  rows = 0; bad = 0; errrows = 0
  path = '../tests/fixtures/values.tsv'
  call get_environment_variable('RICEMATH_FIXTURES', dir, status=ios)
  if (ios == 0 .and. len_trim(dir) > 0) path = trim(dir) // '/values.tsv'
  open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the fixture file (run from fortran/)'
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
    call split(line, f)
    call check_row()
  end do
  close (u)
  print '(a,i0,a,i0,a,i0)', 'rows replayed: ', rows, ', error rows: ', errrows, ', failed: ', bad
  if (rows < 500) error stop 'too few rows replayed'
  if (bad /= 0) error stop 'replay failed'

contains

  subroutine split(s, parts)
    character(len=*), intent(in) :: s
    character(len=*), intent(out) :: parts(:)
    integer :: k, a, b
    parts = ''
    a = 1
    do k = 1, size(parts)
      b = index(s(a:), char(9))
      if (b == 0) then
        parts(k) = s(a:len_trim(s))
        exit
      end if
      parts(k) = s(a:a + b - 2)
      a = a + b
    end do
  end subroutine split

  real(c_double) function num(s)
    character(len=*), intent(in) :: s
    integer :: st
    read (s, *, iostat=st) num
    if (st /= 0) num = huge(1.0_c_double)
  end function num

  !> Integer value after the letter `tag` in a slash-separated variant, or -1.
  integer(c_int64_t) function field(variant, tag)
    character(len=*), intent(in) :: variant
    character, intent(in) :: tag
    integer :: a, b
    field = -1
    a = 1
    do while (a <= len_trim(variant))
      b = index(variant(a:), '/')
      if (b == 0) b = len_trim(variant) - a + 2
      if (b > 1) then
        if (variant(a:a) == tag) then
          field = ubits(variant(a + 1:a + b - 2)) ! seeds up to 2^64 - 1 keep their bits
        end if
      end if
      a = a + b
    end do
  end function field

  !> Call the sampler of the row once; return its code.
  integer function call_once(name, a, bits, y)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(4)
    integer(c_int64_t), intent(in) :: bits
    real(c_double), intent(out) :: y
    type(c_funptr) :: src
    src = c_funloc(next_u64)
    y = 0
    select case (trim(name))
    case ('uniform_open'); call_once = rm_sampling_uniform_open(bits, y)
    case ('uniform_fine'); call_once = rm_sampling_uniform_fine(src, c_null_ptr, y)
    case ('standard_normal'); call_once = rm_sampling_standard_normal(src, c_null_ptr, y)
    case ('normal'); call_once = rm_sampling_normal(a(1), a(2), src, c_null_ptr, y)
    case ('normal_tail'); call_once = rm_sampling_normal_tail(a(1), src, c_null_ptr, y)
    case ('exponential'); call_once = rm_sampling_exponential(a(1), src, c_null_ptr, y)
    case ('weibull'); call_once = rm_sampling_weibull(a(1), a(2), src, c_null_ptr, y)
    case ('gumbel'); call_once = rm_sampling_gumbel(a(1), a(2), src, c_null_ptr, y)
    case ('logistic'); call_once = rm_sampling_logistic(a(1), a(2), src, c_null_ptr, y)
    case ('cauchy'); call_once = rm_sampling_cauchy(a(1), a(2), src, c_null_ptr, y)
    case ('pareto'); call_once = rm_sampling_pareto(a(1), a(2), src, c_null_ptr, y)
    case ('gamma'); call_once = rm_sampling_gamma(a(1), a(2), src, c_null_ptr, y)
    case ('beta'); call_once = rm_sampling_beta(a(1), a(2), src, c_null_ptr, y)
    case ('chi_squared'); call_once = rm_sampling_chi_squared(a(1), src, c_null_ptr, y)
    case ('student_t'); call_once = rm_sampling_student_t(a(1), src, c_null_ptr, y)
    case default; call_once = -1
    end select
  end function call_once

  subroutine check_row()
    real(c_double) :: a(4), y, o, scale, k, bound
    integer(c_int64_t) :: sd, idx, bits, j
    integer :: code, want, p, q, n
    character(len=256) :: rest
    logical :: ok
    if (call_once(trim(f(1)), [0.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double], 0_c_int64_t, y) == -1) return
    rows = rows + 1
    a = 0
    rest = f(3)
    n = 0
    do while (rest /= '-' .and. rest /= '' .and. n < 4)
      q = index(rest, ',')
      n = n + 1
      if (q == 0) then
        a(n) = num(rest); rest = ''
      else
        a(n) = num(rest(1:q - 1)); rest = rest(q + 1:)
      end if
    end do
    bits = 0
    if (f(1) == 'uniform_open') then
      bits = ubits(f(2)(2:)) ! the variant is b<bits>
    end if
    sd = field(f(2), 's'); idx = max(field(f(2), 'i'), 0_c_int64_t)
    call seed(sd)
    code = 0
    do j = 0, idx
      code = call_once(trim(f(1)), a, bits, y)
      if (code /= 0) exit
    end do
    if (f(4) /= '-') then
      errrows = errrows + 1
      want = merge(1, merge(2, 3, trim(f(4)) == 'NoValue'), index(f(4), 'InvalidInput') == 1)
      ok = iand(code, 255) == want
    else
      o = num(f(5)); scale = num(f(7)); k = num(f(8))
      bound = k * eps * scale
      if (code /= 0) then
        ok = .false.
      else if (bound <= 0) then
        ok = transfer(y, 0_c_int64_t) == transfer(o, 0_c_int64_t)
      else
        ok = abs(y - o) <= bound
      end if
    end if
    p = 0
    if (.not. ok) then
      bad = bad + 1
      print '(a,a,1x,a,1x,a,a,i0,a,es24.16,a,a)', 'FAIL ', trim(f(1)), trim(f(2)), trim(f(3)), ' code ', code, &
        ' got ', y, ' want ', trim(f(5))
    end if
    if (p /= 0) continue
  end subroutine check_row

  !> Value of an unsigned decimal text of up to 20 digits, as the same 64 bits in a signed integer.
  integer(c_int64_t) function ubits(s)
    character(len=*), intent(in) :: s
    integer :: i
    integer(c_int64_t) :: d
    ubits = 0
    do i = 1, len_trim(s)
      d = int(iachar(s(i:i)) - iachar('0'), c_int64_t)
      ubits = ubits * 10_c_int64_t + d ! wraps modulo 2^64, which keeps the bits
    end do
  end function ubits
end program replay
