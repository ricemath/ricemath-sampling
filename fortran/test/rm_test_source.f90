!> A fixed random source for the tests: the SplitMix64 generator of the repository fixtures.
module rm_test_source
  use, intrinsic :: iso_c_binding
  implicit none
  integer(c_int64_t), save :: state = 0_c_int64_t
contains

  subroutine seed(s)
    integer(c_int64_t), intent(in) :: s
    state = s
  end subroutine seed

  !> Next 64 bits. The integer arithmetic wraps around, as unsigned arithmetic does.
  function next_u64(ctx) bind(C) result(z)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: z
    if (.false.) print *, c_associated(ctx)
    state = state + int(z'9e3779b97f4a7c15', c_int64_t)
    z = state
    z = ieor(z, ishft(z, -30)) * int(z'bf58476d1ce4e5b9', c_int64_t)
    z = ieor(z, ishft(z, -27)) * int(z'94d049bb133111eb', c_int64_t)
    z = ieor(z, ishft(z, -31))
  end function next_u64
  !> A source that always gives the same word.
  function fixed_word(ctx) bind(C) result(z)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: z
    if (.false.) print *, c_associated(ctx)
    z = 12345_c_int64_t
  end function fixed_word
end module rm_test_source
