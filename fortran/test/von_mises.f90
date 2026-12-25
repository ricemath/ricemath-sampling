!> Given the von Mises reference file, the mean cosine of the draws matches it within 5 standard errors.
!> Also checks one invalid input and a source that gives a fixed word.
program von_mises_test
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  use rm_test_source
  implicit none
  integer, parameter :: draws = 200000
  integer :: fails, unit, ios, i, rows
  integer(c_int32_t) :: code
  real(c_double) :: x, k, want, total, bound, got
  real(c_float) :: xf
  character(len=512) :: line, root
  character(len=64) :: c1, c2, c3
  integer :: tab1, tab2
  type(rm_sampling_error_detail) :: detail
  type(c_funptr) :: src

  fails = 0
  rows = 0
  src = c_funloc(next_u64)
  bound = 5.0_c_double * 0.71_c_double / sqrt(real(draws, c_double))
  call get_environment_variable('RICEMATH_FIXTURES', root)
  if (len_trim(root) == 0) root = '../tests/fixtures'
  open(newunit=unit, file=trim(root)//'/von_mises.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open von_mises.tsv'
  do
    read(unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    tab1 = index(line, achar(9))
    tab2 = tab1 + index(line(tab1+1:), achar(9))
    c1 = line(tab1+1:tab2-1)
    c2 = line(tab2+1:)
    tab1 = index(c2, achar(9))
    if (tab1 > 0) c2 = c2(1:tab1-1)
    c3 = ''
    read(c1, *) k
    read(c2, *) want
    call seed(11_c_int64_t)
    total = 0.0_c_double
    do i = 1, draws
      code = rm_sampling_von_mises(0.0_c_double, k, src, c_null_ptr, x, detail)
      if (code /= 0) error stop 'von_mises failed'
      call expect(x > -3.1415926535897932_c_double - 1.0e-12_c_double .and. x <= 3.1415926535897932_c_double + 1.0e-12_c_double, 'range')
      total = total + cos(x)
    end do
    got = total / real(draws, c_double)
    call expect(abs(got - want) < bound, 'mean cosine within 5 standard errors')
    rows = rows + 1
  end do
  close(unit)
  call expect(rows >= 5, 'at least 5 reference rows')

  ! Given a negative concentration, then the code is invalid_input and the output is unchanged.
  x = 7.0_c_double
  code = rm_sampling_von_mises(0.0_c_double, -1.0_c_double, src, c_null_ptr, x, detail)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'negative concentration is invalid_input')
  call expect(code / 256 == 2, 'the code names argument 2')
  call expect(x == 7.0_c_double, 'the output is unchanged on an error')

  ! Given a source that always gives the same word, the call returns a status and does not crash.
  code = rm_sampling_von_mises(0.0_c_double, 1.0_c_double, c_funloc(fixed_word), c_null_ptr, x, detail)
  call expect(code == 0 .or. iand(code, 255_c_int32_t) /= 0, 'a fixed source gives a status')

  ! Given the single precision form, the angle is in range.
  code = rm_sampling_von_mises_f32(0.5_c_float, 2.0_c_float, src, c_null_ptr, xf, detail)
  call expect(code == 0 .and. xf > -3.1416_c_float .and. xf <= 3.1416_c_float, 'f32 in range')

  if (fails /= 0) error stop 'von_mises test failed'
  print '(a)', 'von_mises: ok'

contains

  function fixed_word(ctx) bind(C) result(z)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: z
    if (.false.) print *, c_associated(ctx)
    z = 12345_c_int64_t
  end function fixed_word

  subroutine expect(cond, what)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: what
    if (.not. cond) then
      fails = fails + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect
end program von_mises_test
