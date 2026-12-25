!> Raw iso_c_binding interfaces of the C library of capi/ (header ricemath_sampling.h).
!> A random source is a bind(C) function that returns 64 random bits; pass c_funloc of it.
!> Unsigned 64-bit values use integer(c_int64_t) with the same bits.
!> Every function returns a code: 0 is success.
module ricemath_sampling
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_sampling_error_detail, rm_sampling_kind_name, rm_sampling_version_string
  public :: RM_SAMPLING_OK, RM_SAMPLING_INVALID_INPUT, RM_SAMPLING_NO_VALUE
  public :: RM_SAMPLING_NO_CONVERGENCE, RM_SAMPLING_NULL_POINTER, RM_SAMPLING_PANIC
  public :: RM_SAMPLING_UNKNOWN_ERROR
  public :: rm_sampling_standard_normal
  public :: rm_sampling_standard_normal_f32
  public :: rm_sampling_normal
  public :: rm_sampling_normal_f32
  public :: rm_sampling_normal_tail
  public :: rm_sampling_normal_tail_f32
  public :: rm_sampling_exponential
  public :: rm_sampling_exponential_f32
  public :: rm_sampling_weibull
  public :: rm_sampling_weibull_f32
  public :: rm_sampling_gumbel
  public :: rm_sampling_gumbel_f32
  public :: rm_sampling_logistic
  public :: rm_sampling_logistic_f32
  public :: rm_sampling_cauchy
  public :: rm_sampling_cauchy_f32
  public :: rm_sampling_von_mises
  public :: rm_sampling_von_mises_f32
  public :: rm_sampling_pareto
  public :: rm_sampling_pareto_f32
  public :: rm_sampling_gamma
  public :: rm_sampling_gamma_f32
  public :: rm_sampling_beta
  public :: rm_sampling_beta_f32
  public :: rm_sampling_chi_squared
  public :: rm_sampling_chi_squared_f32
  public :: rm_sampling_student_t
  public :: rm_sampling_student_t_f32
  public :: rm_sampling_uniform_fine
  public :: rm_sampling_uniform_fine_f32
  public :: rm_sampling_uniform_open
  public :: rm_sampling_uniform_open_f32
  public :: rm_sampling_bernoulli
  public :: rm_sampling_geometric
  public :: rm_sampling_bernoulli_f32
  public :: rm_sampling_geometric_f32
  public :: rm_sampling_bernoulli_ratio
  public :: rm_sampling_uniform_below
  public :: rm_sampling_shuffle_u64
  public :: rm_sampling_choose_sorted
  public :: rm_sampling_reservoir_offer
  public :: rm_sampling_weighted_reservoir_offer
  public :: rm_sampling_weighted_reservoir_offer_f32
  public :: rm_sampling_alias_build
  public :: rm_sampling_alias_sample
  public :: rm_sampling_stratified
  public :: rm_sampling_latin_hypercube
  public :: rm_sampling_stratified_f32
  public :: rm_sampling_latin_hypercube_f32
  public :: rm_sampling_error_kind
  public :: rm_sampling_error_kind_name
  public :: rm_sampling_version
  public :: rm_sampling_normal_truncated
  public :: rm_sampling_normal_truncated_f32
  public :: rm_sampling_normal_between
  public :: rm_sampling_normal_between_f32
  public :: rm_sampling_alias_weights_from_float
  public :: rm_sampling_alias_build_float
  public :: rm_sampling_cholesky_lower
  public :: rm_sampling_multivariate_normal
  public :: rm_sampling_unit_sphere
  public :: rm_sampling_unit_ball
  public :: rm_sampling_alias_weights_from_float_f32
  public :: rm_sampling_alias_build_float_f32
  public :: rm_sampling_cholesky_lower_f32
  public :: rm_sampling_multivariate_normal_f32
  public :: rm_sampling_unit_sphere_f32
  public :: rm_sampling_unit_ball_f32
  public :: rm_sampling_fisher_f
  public :: rm_sampling_dirichlet
  public :: rm_sampling_poisson
  public :: rm_sampling_binomial
  public :: rm_sampling_multinomial
  public :: rm_sampling_latin_hypercube_centered
  public :: rm_sampling_latin_hypercube_centred
  public :: rm_sampling_jittered_grid
  public :: rm_sampling_reservoir_skip_start
  public :: rm_sampling_reservoir_skip_next
  public :: rm_sampling_fisher_f_f32
  public :: rm_sampling_dirichlet_f32
  public :: rm_sampling_poisson_f32
  public :: rm_sampling_binomial_f32
  public :: rm_sampling_multinomial_f32
  public :: rm_sampling_latin_hypercube_centered_f32
  public :: rm_sampling_latin_hypercube_centred_f32
  public :: rm_sampling_jittered_grid_f32
  public :: rm_sampling_reservoir_skip_start_f32
  public :: rm_sampling_reservoir_skip_next_f32
  public :: rm_sampling_hypergeometric
  integer(c_int32_t), parameter :: RM_SAMPLING_OK = 0, RM_SAMPLING_INVALID_INPUT = 1, &
    RM_SAMPLING_NO_VALUE = 2, RM_SAMPLING_NO_CONVERGENCE = 3, RM_SAMPLING_NULL_POINTER = 4, &
    RM_SAMPLING_PANIC = 5, RM_SAMPLING_UNKNOWN_ERROR = 6

  type, bind(C) :: rm_sampling_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_sampling_error_detail

  interface
    function rm_sampling_standard_normal(next_u64, ctx, out, detail) bind(C, name="rm_sampling_standard_normal")
      import
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_standard_normal
    end function rm_sampling_standard_normal

    function rm_sampling_standard_normal_f32(next_u64, ctx, out, detail) bind(C, name="rm_sampling_standard_normal_f32")
      import
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_standard_normal_f32
    end function rm_sampling_standard_normal_f32

    function rm_sampling_normal(mean, standard_deviation, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal")
      import
      real(c_double), value :: mean
      real(c_double), value :: standard_deviation
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal
    end function rm_sampling_normal

    function rm_sampling_normal_f32(mean, standard_deviation, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_f32")
      import
      real(c_float), value :: mean
      real(c_float), value :: standard_deviation
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_f32
    end function rm_sampling_normal_f32

    function rm_sampling_normal_tail(a, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_tail")
      import
      real(c_double), value :: a
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_tail
    end function rm_sampling_normal_tail

    function rm_sampling_normal_tail_f32(a, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_tail_f32")
      import
      real(c_float), value :: a
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_tail_f32
    end function rm_sampling_normal_tail_f32

    function rm_sampling_exponential(rate, next_u64, ctx, out, detail) bind(C, name="rm_sampling_exponential")
      import
      real(c_double), value :: rate
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_exponential
    end function rm_sampling_exponential

    function rm_sampling_exponential_f32(rate, next_u64, ctx, out, detail) bind(C, name="rm_sampling_exponential_f32")
      import
      real(c_float), value :: rate
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_exponential_f32
    end function rm_sampling_exponential_f32

    function rm_sampling_weibull(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_weibull")
      import
      real(c_double), value :: shape
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_weibull
    end function rm_sampling_weibull

    function rm_sampling_weibull_f32(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_weibull_f32")
      import
      real(c_float), value :: shape
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_weibull_f32
    end function rm_sampling_weibull_f32

    function rm_sampling_gumbel(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_gumbel")
      import
      real(c_double), value :: location
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_gumbel
    end function rm_sampling_gumbel

    function rm_sampling_gumbel_f32(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_gumbel_f32")
      import
      real(c_float), value :: location
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_gumbel_f32
    end function rm_sampling_gumbel_f32

    function rm_sampling_logistic(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_logistic")
      import
      real(c_double), value :: location
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_logistic
    end function rm_sampling_logistic

    function rm_sampling_logistic_f32(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_logistic_f32")
      import
      real(c_float), value :: location
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_logistic_f32
    end function rm_sampling_logistic_f32

    function rm_sampling_cauchy(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_cauchy")
      import
      real(c_double), value :: location
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_cauchy
    end function rm_sampling_cauchy

    function rm_sampling_cauchy_f32(location, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_cauchy_f32")
      import
      real(c_float), value :: location
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_cauchy_f32
    end function rm_sampling_cauchy_f32

    function rm_sampling_von_mises(location, concentration, next_u64, ctx, out, detail) bind(C, name="rm_sampling_von_mises")
      import
      real(c_double), value :: location
      real(c_double), value :: concentration
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_von_mises
    end function rm_sampling_von_mises

    function rm_sampling_von_mises_f32(location, concentration, next_u64, ctx, out, detail) &
        bind(C, name="rm_sampling_von_mises_f32")
      import
      real(c_float), value :: location
      real(c_float), value :: concentration
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_von_mises_f32
    end function rm_sampling_von_mises_f32

    function rm_sampling_pareto(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_pareto")
      import
      real(c_double), value :: shape
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_pareto
    end function rm_sampling_pareto

    function rm_sampling_pareto_f32(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_pareto_f32")
      import
      real(c_float), value :: shape
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_pareto_f32
    end function rm_sampling_pareto_f32

    function rm_sampling_gamma(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_gamma")
      import
      real(c_double), value :: shape
      real(c_double), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_gamma
    end function rm_sampling_gamma

    function rm_sampling_gamma_f32(shape, scale, next_u64, ctx, out, detail) bind(C, name="rm_sampling_gamma_f32")
      import
      real(c_float), value :: shape
      real(c_float), value :: scale
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_gamma_f32
    end function rm_sampling_gamma_f32

    function rm_sampling_beta(a, b, next_u64, ctx, out, detail) bind(C, name="rm_sampling_beta")
      import
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_beta
    end function rm_sampling_beta

    function rm_sampling_beta_f32(a, b, next_u64, ctx, out, detail) bind(C, name="rm_sampling_beta_f32")
      import
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_beta_f32
    end function rm_sampling_beta_f32

    function rm_sampling_chi_squared(degrees_of_freedom, next_u64, ctx, out, detail) bind(C, name="rm_sampling_chi_squared")
      import
      real(c_double), value :: degrees_of_freedom
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_chi_squared
    end function rm_sampling_chi_squared

    function rm_sampling_chi_squared_f32(degrees_of_freedom, next_u64, ctx, out, detail) bind(C, name="rm_sampling_chi_squared_f32")
      import
      real(c_float), value :: degrees_of_freedom
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_chi_squared_f32
    end function rm_sampling_chi_squared_f32

    function rm_sampling_student_t(degrees_of_freedom, next_u64, ctx, out, detail) bind(C, name="rm_sampling_student_t")
      import
      real(c_double), value :: degrees_of_freedom
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_student_t
    end function rm_sampling_student_t

    function rm_sampling_student_t_f32(degrees_of_freedom, next_u64, ctx, out, detail) bind(C, name="rm_sampling_student_t_f32")
      import
      real(c_float), value :: degrees_of_freedom
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_student_t_f32
    end function rm_sampling_student_t_f32

    function rm_sampling_uniform_fine(next_u64, ctx, out, detail) bind(C, name="rm_sampling_uniform_fine")
      import
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_uniform_fine
    end function rm_sampling_uniform_fine

    function rm_sampling_uniform_fine_f32(next_u64, ctx, out, detail) bind(C, name="rm_sampling_uniform_fine_f32")
      import
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_uniform_fine_f32
    end function rm_sampling_uniform_fine_f32

    function rm_sampling_uniform_open(bits, out, detail) bind(C, name="rm_sampling_uniform_open")
      import
      integer(c_int64_t), value :: bits
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_uniform_open
    end function rm_sampling_uniform_open

    function rm_sampling_uniform_open_f32(bits, out, detail) bind(C, name="rm_sampling_uniform_open_f32")
      import
      integer(c_int64_t), value :: bits
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_uniform_open_f32
    end function rm_sampling_uniform_open_f32

    function rm_sampling_bernoulli(p, next_u64, ctx, out, detail) bind(C, name="rm_sampling_bernoulli")
      import
      real(c_double), value :: p
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int32_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_bernoulli
    end function rm_sampling_bernoulli

    function rm_sampling_geometric(p, next_u64, ctx, out, detail) bind(C, name="rm_sampling_geometric")
      import
      real(c_double), value :: p
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_geometric
    end function rm_sampling_geometric

    function rm_sampling_bernoulli_f32(p, next_u64, ctx, out, detail) bind(C, name="rm_sampling_bernoulli_f32")
      import
      real(c_float), value :: p
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int32_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_bernoulli_f32
    end function rm_sampling_bernoulli_f32

    function rm_sampling_geometric_f32(p, next_u64, ctx, out, detail) bind(C, name="rm_sampling_geometric_f32")
      import
      real(c_float), value :: p
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_geometric_f32
    end function rm_sampling_geometric_f32

    function rm_sampling_bernoulli_ratio(numerator, denominator, next_u64, ctx, out, detail) bind(C, name="rm_sampling_bernoulli_ratio")
      import
      integer(c_int64_t), value :: numerator
      integer(c_int64_t), value :: denominator
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int32_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_bernoulli_ratio
    end function rm_sampling_bernoulli_ratio

    function rm_sampling_uniform_below(n, next_u64, ctx, out, detail) bind(C, name="rm_sampling_uniform_below")
      import
      integer(c_int64_t), value :: n
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_uniform_below
    end function rm_sampling_uniform_below

    function rm_sampling_shuffle_u64(items, items_len, next_u64, ctx, detail) bind(C, name="rm_sampling_shuffle_u64")
      import
      integer(c_int64_t), intent(inout) :: items(*)
      integer(c_size_t), value :: items_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_shuffle_u64
    end function rm_sampling_shuffle_u64

    function rm_sampling_choose_sorted(n, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_choose_sorted")
      import
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_choose_sorted
    end function rm_sampling_choose_sorted

    function rm_sampling_reservoir_offer(items, items_len, seen, item, next_u64, ctx, detail) bind(C, name="rm_sampling_reservoir_offer")
      import
      integer(c_int64_t), intent(inout) :: items(*)
      integer(c_size_t), value :: items_len
      integer(c_int64_t), intent(inout) :: seen
      integer(c_int64_t), value :: item
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_reservoir_offer
    end function rm_sampling_reservoir_offer

    function rm_sampling_weighted_reservoir_offer(items, items_len, keys, keys_len, len, item, weight, next_u64, ctx, detail) bind(C, name="rm_sampling_weighted_reservoir_offer")
      import
      integer(c_int64_t), intent(inout) :: items(*)
      integer(c_size_t), value :: items_len
      real(c_double), intent(inout) :: keys(*)
      integer(c_size_t), value :: keys_len
      integer(c_size_t), intent(inout) :: len
      integer(c_int64_t), value :: item
      real(c_double), value :: weight
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_weighted_reservoir_offer
    end function rm_sampling_weighted_reservoir_offer

    function rm_sampling_weighted_reservoir_offer_f32(items, items_len, keys, keys_len, len, item, weight, next_u64, ctx, detail) bind(C, name="rm_sampling_weighted_reservoir_offer_f32")
      import
      integer(c_int64_t), intent(inout) :: items(*)
      integer(c_size_t), value :: items_len
      real(c_float), intent(inout) :: keys(*)
      integer(c_size_t), value :: keys_len
      integer(c_size_t), intent(inout) :: len
      integer(c_int64_t), value :: item
      real(c_float), value :: weight
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_weighted_reservoir_offer_f32
    end function rm_sampling_weighted_reservoir_offer_f32

    function rm_sampling_alias_build(weights, weights_len, threshold, threshold_len, alias, alias_len, work, work_len, out, detail) bind(C, name="rm_sampling_alias_build")
      import
      integer(c_int64_t), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: threshold(*)
      integer(c_size_t), value :: threshold_len
      integer(c_int32_t), intent(inout) :: alias(*)
      integer(c_size_t), value :: alias_len
      integer(c_int32_t), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_build
    end function rm_sampling_alias_build

    function rm_sampling_alias_sample(threshold, threshold_len, alias, alias_len, total, next_u64, ctx, out, detail) bind(C, name="rm_sampling_alias_sample")
      import
      integer(c_int64_t), intent(in) :: threshold(*)
      integer(c_size_t), value :: threshold_len
      integer(c_int32_t), intent(in) :: alias(*)
      integer(c_size_t), value :: alias_len
      integer(c_int64_t), value :: total
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      integer(c_size_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_sample
    end function rm_sampling_alias_sample

    function rm_sampling_stratified(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_stratified")
      import
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_stratified
    end function rm_sampling_stratified

    function rm_sampling_latin_hypercube(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube")
      import
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube
    end function rm_sampling_latin_hypercube

    function rm_sampling_stratified_f32(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_stratified_f32")
      import
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_stratified_f32
    end function rm_sampling_stratified_f32

    function rm_sampling_latin_hypercube_f32(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube_f32")
      import
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube_f32
    end function rm_sampling_latin_hypercube_f32

    function rm_sampling_error_kind(code) bind(C, name="rm_sampling_error_kind")
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: rm_sampling_error_kind
    end function rm_sampling_error_kind

    function rm_sampling_error_kind_name(code) bind(C, name="rm_sampling_error_kind_name")
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: rm_sampling_error_kind_name
    end function rm_sampling_error_kind_name

    function rm_sampling_version() bind(C, name="rm_sampling_version")
      import
      type(c_ptr) :: rm_sampling_version
    end function rm_sampling_version

    function rm_sampling_normal_truncated(lower, upper, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_truncated")
      import
      real(c_double), value :: lower
      real(c_double), value :: upper
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_truncated
    end function rm_sampling_normal_truncated

    function rm_sampling_normal_truncated_f32(lower, upper, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_truncated_f32")
      import
      real(c_float), value :: lower
      real(c_float), value :: upper
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_truncated_f32
    end function rm_sampling_normal_truncated_f32

    function rm_sampling_normal_between(mean, std_dev, lower, upper, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_between")
      import
      real(c_double), value :: mean
      real(c_double), value :: std_dev
      real(c_double), value :: lower
      real(c_double), value :: upper
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_between
    end function rm_sampling_normal_between

    function rm_sampling_normal_between_f32(mean, std_dev, lower, upper, next_u64, ctx, out, detail) bind(C, name="rm_sampling_normal_between_f32")
      import
      real(c_float), value :: mean
      real(c_float), value :: std_dev
      real(c_float), value :: lower
      real(c_float), value :: upper
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_normal_between_f32
    end function rm_sampling_normal_between_f32

    function rm_sampling_alias_weights_from_float(weights, weights_len, scaled, scaled_len, out, detail) bind(C, name="rm_sampling_alias_weights_from_float")
      import
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: scaled(*)
      integer(c_size_t), value :: scaled_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_weights_from_float
    end function rm_sampling_alias_weights_from_float

    function rm_sampling_alias_build_float(weights, weights_len, scaled, scaled_len, threshold, threshold_len, alias, alias_len, work, work_len, out, detail) bind(C, name="rm_sampling_alias_build_float")
      import
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: scaled(*)
      integer(c_size_t), value :: scaled_len
      integer(c_int64_t), intent(inout) :: threshold(*)
      integer(c_size_t), value :: threshold_len
      integer(c_int32_t), intent(inout) :: alias(*)
      integer(c_size_t), value :: alias_len
      integer(c_int32_t), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_build_float
    end function rm_sampling_alias_build_float

    function rm_sampling_cholesky_lower(covariance, covariance_len, n, lower, lower_len, detail) bind(C, name="rm_sampling_cholesky_lower")
      import
      real(c_double), intent(in) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: lower(*)
      integer(c_size_t), value :: lower_len
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_cholesky_lower
    end function rm_sampling_cholesky_lower

    function rm_sampling_multivariate_normal(mean, mean_len, lower, lower_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_multivariate_normal")
      import
      real(c_double), intent(in) :: mean(*)
      integer(c_size_t), value :: mean_len
      real(c_double), intent(in) :: lower(*)
      integer(c_size_t), value :: lower_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_multivariate_normal
    end function rm_sampling_multivariate_normal

    function rm_sampling_unit_sphere(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_unit_sphere")
      import
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_unit_sphere
    end function rm_sampling_unit_sphere

    function rm_sampling_unit_ball(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_unit_ball")
      import
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_unit_ball
    end function rm_sampling_unit_ball

    function rm_sampling_alias_weights_from_float_f32(weights, weights_len, scaled, scaled_len, out, detail) bind(C, name="rm_sampling_alias_weights_from_float_f32")
      import
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: scaled(*)
      integer(c_size_t), value :: scaled_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_weights_from_float_f32
    end function rm_sampling_alias_weights_from_float_f32

    function rm_sampling_alias_build_float_f32(weights, weights_len, scaled, scaled_len, threshold, threshold_len, alias, alias_len, work, work_len, out, detail) bind(C, name="rm_sampling_alias_build_float_f32")
      import
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: scaled(*)
      integer(c_size_t), value :: scaled_len
      integer(c_int64_t), intent(inout) :: threshold(*)
      integer(c_size_t), value :: threshold_len
      integer(c_int32_t), intent(inout) :: alias(*)
      integer(c_size_t), value :: alias_len
      integer(c_int32_t), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(inout) :: out
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_alias_build_float_f32
    end function rm_sampling_alias_build_float_f32

    function rm_sampling_cholesky_lower_f32(covariance, covariance_len, n, lower, lower_len, detail) bind(C, name="rm_sampling_cholesky_lower_f32")
      import
      real(c_float), intent(in) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: lower(*)
      integer(c_size_t), value :: lower_len
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_cholesky_lower_f32
    end function rm_sampling_cholesky_lower_f32

    function rm_sampling_multivariate_normal_f32(mean, mean_len, lower, lower_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_multivariate_normal_f32")
      import
      real(c_float), intent(in) :: mean(*)
      integer(c_size_t), value :: mean_len
      real(c_float), intent(in) :: lower(*)
      integer(c_size_t), value :: lower_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_multivariate_normal_f32
    end function rm_sampling_multivariate_normal_f32

    function rm_sampling_unit_sphere_f32(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_unit_sphere_f32")
      import
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_unit_sphere_f32
    end function rm_sampling_unit_sphere_f32

    function rm_sampling_unit_ball_f32(out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_unit_ball_f32")
      import
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_unit_ball_f32
    end function rm_sampling_unit_ball_f32

    function rm_sampling_fisher_f(d1, d2, out, next_u64, ctx, detail) bind(C, name="rm_sampling_fisher_f")
      import
      real(c_double), value :: d1
      real(c_double), value :: d2
      real(c_double), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_fisher_f
    end function rm_sampling_fisher_f

    function rm_sampling_dirichlet(alpha, alpha_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_dirichlet")
      import
      real(c_double), intent(in) :: alpha(*)
      integer(c_size_t), value :: alpha_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_dirichlet
    end function rm_sampling_dirichlet

    function rm_sampling_poisson(mean, out, next_u64, ctx, detail) bind(C, name="rm_sampling_poisson")
      import
      real(c_double), value :: mean
      integer(c_int64_t), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_poisson
    end function rm_sampling_poisson

    function rm_sampling_binomial(n, p, out, next_u64, ctx, detail) bind(C, name="rm_sampling_binomial")
      import
      integer(c_int64_t), value :: n
      real(c_double), value :: p
      integer(c_int64_t), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_binomial
    end function rm_sampling_binomial

    function rm_sampling_multinomial(n, weights, weights_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_multinomial")
      import
      integer(c_int64_t), value :: n
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_multinomial
    end function rm_sampling_multinomial

    function rm_sampling_latin_hypercube_centered(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube_centered")
      import
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube_centered
    end function rm_sampling_latin_hypercube_centered

    function rm_sampling_latin_hypercube_centred(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube_centred")
      import
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube_centred
    end function rm_sampling_latin_hypercube_centred

    function rm_sampling_jittered_grid(k, d, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_jittered_grid")
      import
      integer(c_int32_t), value :: k
      integer(c_size_t), value :: d
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_jittered_grid
    end function rm_sampling_jittered_grid

    function rm_sampling_reservoir_skip_start(k, out, next_u64, ctx, detail) bind(C, name="rm_sampling_reservoir_skip_start")
      import
      integer(c_int64_t), value :: k
      real(c_double), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_reservoir_skip_start
    end function rm_sampling_reservoir_skip_start

    function rm_sampling_reservoir_skip_next(k, w, out, slot, next_u64, ctx, detail) bind(C, name="rm_sampling_reservoir_skip_next")
      import
      integer(c_int64_t), value :: k
      real(c_double), intent(inout) :: w
      integer(c_int64_t), intent(inout) :: out
      integer(c_int64_t), intent(inout) :: slot
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_reservoir_skip_next
    end function rm_sampling_reservoir_skip_next

    function rm_sampling_fisher_f_f32(d1, d2, out, next_u64, ctx, detail) bind(C, name="rm_sampling_fisher_f_f32")
      import
      real(c_float), value :: d1
      real(c_float), value :: d2
      real(c_float), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_fisher_f_f32
    end function rm_sampling_fisher_f_f32

    function rm_sampling_dirichlet_f32(alpha, alpha_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_dirichlet_f32")
      import
      real(c_float), intent(in) :: alpha(*)
      integer(c_size_t), value :: alpha_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_dirichlet_f32
    end function rm_sampling_dirichlet_f32

    function rm_sampling_poisson_f32(mean, out, next_u64, ctx, detail) bind(C, name="rm_sampling_poisson_f32")
      import
      real(c_float), value :: mean
      integer(c_int64_t), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_poisson_f32
    end function rm_sampling_poisson_f32

    function rm_sampling_binomial_f32(n, p, out, next_u64, ctx, detail) bind(C, name="rm_sampling_binomial_f32")
      import
      integer(c_int64_t), value :: n
      real(c_float), value :: p
      integer(c_int64_t), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_binomial_f32
    end function rm_sampling_binomial_f32

    function rm_sampling_multinomial_f32(n, weights, weights_len, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_multinomial_f32")
      import
      integer(c_int64_t), value :: n
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_multinomial_f32
    end function rm_sampling_multinomial_f32

    function rm_sampling_latin_hypercube_centered_f32(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube_centered_f32")
      import
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube_centered_f32
    end function rm_sampling_latin_hypercube_centered_f32

    function rm_sampling_latin_hypercube_centred_f32(n, out, out_len, perm, perm_len, next_u64, ctx, detail) bind(C, name="rm_sampling_latin_hypercube_centred_f32")
      import
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int32_t), intent(inout) :: perm(*)
      integer(c_size_t), value :: perm_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_latin_hypercube_centred_f32
    end function rm_sampling_latin_hypercube_centred_f32

    function rm_sampling_jittered_grid_f32(k, d, out, out_len, next_u64, ctx, detail) bind(C, name="rm_sampling_jittered_grid_f32")
      import
      integer(c_int32_t), value :: k
      integer(c_size_t), value :: d
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_jittered_grid_f32
    end function rm_sampling_jittered_grid_f32

    function rm_sampling_reservoir_skip_start_f32(k, out, next_u64, ctx, detail) bind(C, name="rm_sampling_reservoir_skip_start_f32")
      import
      integer(c_int64_t), value :: k
      real(c_float), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_reservoir_skip_start_f32
    end function rm_sampling_reservoir_skip_start_f32

    function rm_sampling_reservoir_skip_next_f32(k, w, out, slot, next_u64, ctx, detail) bind(C, name="rm_sampling_reservoir_skip_next_f32")
      import
      integer(c_int64_t), value :: k
      real(c_float), intent(inout) :: w
      integer(c_int64_t), intent(inout) :: out
      integer(c_int64_t), intent(inout) :: slot
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_reservoir_skip_next_f32
    end function rm_sampling_reservoir_skip_next_f32

    function rm_sampling_hypergeometric(population, successes, draws, out, next_u64, ctx, detail) bind(C, name="rm_sampling_hypergeometric")
      import
      integer(c_int64_t), value :: population
      integer(c_int64_t), value :: successes
      integer(c_int64_t), value :: draws
      integer(c_int64_t), intent(inout) :: out
      type(c_funptr), value :: next_u64
      type(c_ptr), value :: ctx
      type(rm_sampling_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: rm_sampling_hypergeometric
    end function rm_sampling_hypergeometric
  end interface

contains

  !> Name of the error kind of a code, for example "invalid_input".
  function rm_sampling_kind_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: name
    name = c_string(rm_sampling_error_kind_name(code))
  end function rm_sampling_kind_name

  !> Version text of the C library.
  function rm_sampling_version_string() result(text)
    character(len=:), allocatable :: text
    text = c_string(rm_sampling_version())
  end function rm_sampling_version_string

  function c_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function c_string

end module ricemath_sampling
