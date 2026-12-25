!> Compares the mean of cos of rm_sampling_von_mises with tests/fixtures/von_mises.tsv and checks
!> one invalid input. Run from the folder fortran/.
program von_mises
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  use rm_test_source
  implicit none
  integer, parameter :: n = 5000
  character(len=1024) :: path
  character(len=4096) :: line
  character(len=256) :: f(3)
  integer :: u, ios, rows, bad, i, pass
  real(c_double) :: k, want, mean, ss, se, x, tol, c(n)
  real(c_float) :: y
  real(c_double), parameter :: pi = 3.14159265358979323846_c_double
  integer(c_int32_t) :: code
  type(c_funptr) :: src

  src = c_funloc(next_u64)
  rows = 0; bad = 0
  path = '../tests/fixtures/von_mises.tsv'
  open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the fixture file (run from fortran/)'
  do
    read (u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#') cycle
    call split(line, f)
    if (trim(f(1)) /= 'von_mises') cycle
    read (f(2), *) k
    read (f(3), *) want
    if (k < 0.3_c_double .or. k > 20.0_c_double) cycle
    rows = rows + 1
    do pass = 1, 2
      call seed(7_c_int64_t)
      do i = 1, n
        if (pass == 1) then
          code = rm_sampling_von_mises(0.7_c_double, k, src, c_null_ptr, x)
        else
          code = rm_sampling_von_mises_f32(0.7_c_float, real(k, c_float), src, c_null_ptr, y)
          x = real(y, c_double)
        end if
        if (code /= 0) error stop 'von_mises failed'
        if (x <= -pi - 1.0e-6_c_double .or. x > pi + 1.0e-6_c_double) bad = bad + 1
        c(i) = cos(x - 0.7_c_double)
      end do
      mean = sum(c) / n
      ss = sum((c - mean)**2)
      se = sqrt(ss / (n - 1) / n)
      tol = 5.0_c_double * se
      if (pass == 2) tol = tol + 1.0e-4_c_double
      if (abs(mean - want) > tol) then
        print '(a,f6.2,a,i0)', 'mean of cos is off for k ', k, ' pass ', pass
        bad = bad + 1
      end if
    end do
  end do
  close (u)

  ! Given a negative concentration, then the code is invalid_input for argument 2 and the output is unchanged.
  x = 7.0_c_double
  code = rm_sampling_von_mises(0.0_c_double, -1.0_c_double, src, c_null_ptr, x)
  if (iand(code, 255_c_int32_t) /= RM_SAMPLING_INVALID_INPUT .or. code / 256 /= 2 .or. x /= 7.0_c_double) then
    print '(a)', 'invalid concentration was not rejected'
    bad = bad + 1
  end if

  print '(a,i0,a,i0)', 'von mises rows: ', rows, ', failed: ', bad
  if (rows /= 5) error stop 'wrong number of reference rows'
  if (bad /= 0) error stop 'von_mises test failed'

contains

  subroutine split(s, parts)
    character(len=*), intent(in) :: s
    character(len=*), intent(out) :: parts(:)
    integer :: j, a, b
    parts = ''
    a = 1
    do j = 1, size(parts)
      b = index(s(a:), char(9))
      if (b == 0) then
        parts(j) = s(a:len_trim(s))
        exit
      end if
      parts(j) = s(a:a + b - 2)
      a = a + b
    end do
  end subroutine split
end program von_mises
