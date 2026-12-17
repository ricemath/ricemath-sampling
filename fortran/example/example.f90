program example
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  implicit none
  integer(c_int64_t), save :: state = 42_c_int64_t
  type(c_funptr) :: source
  real(c_double) :: x
  integer(c_int32_t) :: code

  source = c_funloc(next_bits)
  code = rm_sampling_normal(10.0_c_double, 2.0_c_double, source, c_null_ptr, x)
  if (code == 0) print '(a,f0.6)', 'normal sample: ', x
  code = rm_sampling_exponential(-1.0_c_double, source, c_null_ptr, x)
  print '(a,i0,2a)', 'code ', code, ' = ', rm_sampling_kind_name(code)

contains

  !> A small random source (SplitMix64). Use your own good source in real work.
  function next_bits(ctx) bind(C) result(z)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: z
    if (.false.) print *, c_associated(ctx)
    state = state + int(z'9e3779b97f4a7c15', c_int64_t)
    z = state
    z = ieor(z, ishft(z, -30)) * int(z'bf58476d1ce4e5b9', c_int64_t)
    z = ieor(z, ishft(z, -27)) * int(z'94d049bb133111eb', c_int64_t)
    z = ieor(z, ishft(z, -31))
  end function next_bits
end program example
