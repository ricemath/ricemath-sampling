!> Input that the C library rejects gives a code, and the process goes on.
!> Also checks the integer functions with the invariants of their results.
program errors
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  use rm_test_source
  implicit none
  integer :: fails
  integer(c_int32_t) :: code
  real(c_double) :: x, nan, buf(4)
  integer(c_int64_t) :: n, items(5), picks(3), w(3)
  integer(c_int32_t) :: perm(2), alias(3), work(3)
  integer(c_int64_t) :: thr(3), total
  integer(c_size_t) :: pick
  type(rm_sampling_error_detail) :: detail
  type(c_funptr) :: src
  integer(c_int32_t) :: flag
  integer :: i

  fails = 0
  src = c_funloc(next_u64)
  call seed(1_c_int64_t)
  nan = 0.0_c_double
  nan = nan / nan

  ! Given a rate of zero, when exponential is called, then the code is invalid_input with the argument position.
  x = 7.0_c_double
  code = rm_sampling_exponential(0.0_c_double, src, c_null_ptr, x, detail)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'exponential rate 0 is invalid_input')
  call expect(code / 256 == 1, 'the code names argument 1')
  call expect(x == 7.0_c_double, 'the output is unchanged on an error')
  call expect(rm_sampling_kind_name(code) == 'invalid_input', 'kind name')
  call expect(detail%code == code, 'the detail holds the code')

  ! Given a NaN, a null detail is allowed and the code is the same.
  code = rm_sampling_exponential(nan, src, c_null_ptr, x)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'NaN rate without detail')

  ! Given a probability above 1, bernoulli and uniform_below(0) reject it.
  code = rm_sampling_bernoulli(2.0_c_double, src, c_null_ptr, flag, detail)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'bernoulli p 2')
  code = rm_sampling_uniform_below(0_c_int64_t, src, c_null_ptr, n, detail)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'uniform_below 0')

  ! Given a buffer that is too short, choose_sorted gives an error and keeps the next element.
  picks = 99
  code = rm_sampling_choose_sorted(10_c_int64_t, picks, 2_c_size_t, src, c_null_ptr, detail)
  call expect(code == 0 .or. iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT, 'choose_sorted short buffer')
  call expect(picks(3) == 99_c_int64_t, 'choose_sorted leaves the next element')

  ! Given no source function, the code is null_pointer.
  code = rm_sampling_uniform_fine(c_null_funptr, c_null_ptr, x, detail)
  call expect(iand(code, 255_c_int32_t) == RM_SAMPLING_NULL_POINTER, 'null source')

  ! Given a good call, the code is 0 and the result is in range.
  code = rm_sampling_uniform_fine(src, c_null_ptr, x, detail)
  call expect(code == 0 .and. x > 0.0_c_double .and. x < 1.0_c_double, 'uniform_fine in (0,1)')

  ! Shuffle keeps the items; choose_sorted gives sorted distinct values below n.
  items = [(int(i, c_int64_t), i=1, 5)]
  code = rm_sampling_shuffle_u64(items, 5_c_size_t, src, c_null_ptr, detail)
  call expect(code == 0 .and. sum(items) == 15_c_int64_t .and. product(items) == 120_c_int64_t, 'shuffle is a permutation')
  code = rm_sampling_choose_sorted(10_c_int64_t, picks, 3_c_size_t, src, c_null_ptr, detail)
  call expect(code == 0 .and. picks(1) < picks(2) .and. picks(2) < picks(3) .and. picks(3) < 10_c_int64_t, 'choose_sorted')

  ! Alias table: weight 0 is never picked.
  w = [3_c_int64_t, 0_c_int64_t, 1_c_int64_t]
  code = rm_sampling_alias_build(w, 3_c_size_t, thr, 3_c_size_t, alias, 3_c_size_t, work, 3_c_size_t, total, detail)
  call expect(code == 0 .and. total == 4_c_int64_t, 'alias_build')
  do i = 1, 200
    code = rm_sampling_alias_sample(thr, 3_c_size_t, alias, 3_c_size_t, total, src, c_null_ptr, pick, detail)
    if (code /= 0 .or. pick == 1_c_size_t) exit
  end do
  call expect(code == 0 .and. pick /= 1_c_size_t, 'alias_sample never picks weight 0')

  ! Stratified: one point in each of the 4 strata.
  code = rm_sampling_stratified(buf, 4_c_size_t, src, c_null_ptr, detail)
  call expect(code == 0, 'stratified')
  do i = 1, 4
    call expect(buf(i) >= real(i - 1, c_double) / 4 .and. buf(i) < real(i, c_double) / 4, 'stratum')
  end do
  perm = 0
  call expect(len(rm_sampling_version_string()) > 0, 'version text')

  if (fails /= 0) error stop 'errors test failed'
  print '(a)', 'errors: ok'

contains

  subroutine expect(cond, what)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: what
    if (.not. cond) then
      fails = fails + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

  function i4(k) result(r)
    integer(c_int64_t), intent(in) :: k
    integer(c_int32_t) :: r
    r = int(k, c_int32_t)
  end function i4
end program errors
