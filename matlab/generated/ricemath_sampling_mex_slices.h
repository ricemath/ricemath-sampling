static int32_t rmx_slice_shuffle_u64(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_items = rmx_copy(a[0], mxUINT64_CLASS, 0);
    const int32_t status = rm_sampling_shuffle_u64((uint64_t *)mxGetData(v_items), mxGetNumberOfElements(v_items), rmx_next, src, dt);
    b[0] = v_items;
    return status;
}
static int32_t rmx_slice_choose_sorted(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const uint64_t n = *(uint64_t *)mxGetData(v_n);
    mxArray *v_count = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxUINT64_CLASS);
    const int32_t status = rm_sampling_choose_sorted(n, (uint64_t *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_reservoir_offer(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_items = rmx_copy(a[0], mxUINT64_CLASS, 0);
    mxArray *v_seen = rmx_copy(a[1], mxUINT64_CLASS, 1);
    mxArray *v_item = rmx_copy(a[2], mxUINT64_CLASS, 1);
    const uint64_t item = *(uint64_t *)mxGetData(v_item);
    const int32_t status = rm_sampling_reservoir_offer((uint64_t *)mxGetData(v_items), mxGetNumberOfElements(v_items), (uint64_t *)mxGetData(v_seen), item, rmx_next, src, dt);
    b[0] = v_items;
    b[1] = v_seen;
    mxDestroyArray(v_item);
    return status;
}
static int32_t rmx_slice_weighted_reservoir_offer(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_items = rmx_copy(a[0], mxUINT64_CLASS, 0);
    mxArray *v_keys = rmx_copy(a[1], mxDOUBLE_CLASS, 0);
    mxArray *v_len = rmx_copy(a[2], mxUINT64_CLASS, 1);
    mxArray *v_item = rmx_copy(a[3], mxUINT64_CLASS, 1);
    const uint64_t item = *(uint64_t *)mxGetData(v_item);
    mxArray *v_weight = rmx_copy(a[4], mxDOUBLE_CLASS, 1);
    const double weight = *(double *)mxGetData(v_weight);
    const int32_t status = rm_sampling_weighted_reservoir_offer((uint64_t *)mxGetData(v_items), mxGetNumberOfElements(v_items), (double *)mxGetData(v_keys), mxGetNumberOfElements(v_keys), (size_t *)mxGetData(v_len), item, weight, rmx_next, src, dt);
    b[0] = v_items;
    b[1] = v_keys;
    b[2] = v_len;
    mxDestroyArray(v_item);
    mxDestroyArray(v_weight);
    return status;
}
static int32_t rmx_slice_weighted_reservoir_offer_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_items = rmx_copy(a[0], mxUINT64_CLASS, 0);
    mxArray *v_keys = rmx_copy(a[1], mxSINGLE_CLASS, 0);
    mxArray *v_len = rmx_copy(a[2], mxUINT64_CLASS, 1);
    mxArray *v_item = rmx_copy(a[3], mxUINT64_CLASS, 1);
    const uint64_t item = *(uint64_t *)mxGetData(v_item);
    mxArray *v_weight = rmx_copy(a[4], mxSINGLE_CLASS, 1);
    const float weight = *(float *)mxGetData(v_weight);
    const int32_t status = rm_sampling_weighted_reservoir_offer_f32((uint64_t *)mxGetData(v_items), mxGetNumberOfElements(v_items), (float *)mxGetData(v_keys), mxGetNumberOfElements(v_keys), (size_t *)mxGetData(v_len), item, weight, rmx_next, src, dt);
    b[0] = v_items;
    b[1] = v_keys;
    b[2] = v_len;
    mxDestroyArray(v_item);
    mxDestroyArray(v_weight);
    return status;
}
static int32_t rmx_slice_alias_build(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_weights = rmx_copy(a[0], mxUINT64_CLASS, 0);
    mxArray *v_threshold = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_alias = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_work = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_alias_build((uint64_t *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_threshold), mxGetNumberOfElements(v_threshold), (uint32_t *)mxGetData(v_alias), mxGetNumberOfElements(v_alias), (uint32_t *)mxGetData(v_work), mxGetNumberOfElements(v_work), (uint64_t *)mxGetData(v_out), dt);
    b[0] = v_threshold;
    b[1] = v_alias;
    b[2] = v_out;
    mxDestroyArray(v_weights);
    mxDestroyArray(v_work);
    return status;
}
static int32_t rmx_slice_alias_sample(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_threshold = rmx_copy(a[0], mxUINT64_CLASS, 0);
    mxArray *v_alias = rmx_copy(a[1], mxUINT32_CLASS, 0);
    mxArray *v_total = rmx_copy(a[2], mxUINT64_CLASS, 1);
    const uint64_t total = *(uint64_t *)mxGetData(v_total);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_alias_sample((uint64_t *)mxGetData(v_threshold), mxGetNumberOfElements(v_threshold), (uint32_t *)mxGetData(v_alias), mxGetNumberOfElements(v_alias), total, rmx_next, src, (size_t *)mxGetData(v_out), dt);
    b[0] = v_out;
    mxDestroyArray(v_threshold);
    mxDestroyArray(v_alias);
    mxDestroyArray(v_total);
    return status;
}
static int32_t rmx_slice_stratified(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_stratified((double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_latin_hypercube(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_product(n, d), mxDOUBLE_CLASS);
    mxArray *v_perm = rmx_buffer(n, mxUINT32_CLASS);
    const int32_t status = rm_sampling_latin_hypercube(n, (double *)mxGetData(v_out), mxGetNumberOfElements(v_out), (uint32_t *)mxGetData(v_perm), mxGetNumberOfElements(v_perm), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_d);
    mxDestroyArray(v_perm);
    return status;
}
static int32_t rmx_slice_stratified_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxSINGLE_CLASS);
    const int32_t status = rm_sampling_stratified_f32((float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_latin_hypercube_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_product(n, d), mxSINGLE_CLASS);
    mxArray *v_perm = rmx_buffer(n, mxUINT32_CLASS);
    const int32_t status = rm_sampling_latin_hypercube_f32(n, (float *)mxGetData(v_out), mxGetNumberOfElements(v_out), (uint32_t *)mxGetData(v_perm), mxGetNumberOfElements(v_perm), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_d);
    mxDestroyArray(v_perm);
    return status;
}
static int32_t rmx_slice_alias_weights_from_float(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_weights = rmx_copy(a[0], mxDOUBLE_CLASS, 0);
    mxArray *v_scaled = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_out = rmx_buffer(1, mxUINT32_CLASS);
    const int32_t status = rm_sampling_alias_weights_from_float((double *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_scaled), mxGetNumberOfElements(v_scaled), (uint32_t *)mxGetData(v_out), dt);
    b[0] = v_scaled;
    b[1] = v_out;
    mxDestroyArray(v_weights);
    return status;
}
static int32_t rmx_slice_alias_build_float(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_weights = rmx_copy(a[0], mxDOUBLE_CLASS, 0);
    mxArray *v_scaled = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_threshold = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_alias = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_work = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_alias_build_float((double *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_scaled), mxGetNumberOfElements(v_scaled), (uint64_t *)mxGetData(v_threshold), mxGetNumberOfElements(v_threshold), (uint32_t *)mxGetData(v_alias), mxGetNumberOfElements(v_alias), (uint32_t *)mxGetData(v_work), mxGetNumberOfElements(v_work), (uint64_t *)mxGetData(v_out), dt);
    b[0] = v_scaled;
    b[1] = v_threshold;
    b[2] = v_alias;
    b[3] = v_out;
    mxDestroyArray(v_weights);
    mxDestroyArray(v_work);
    return status;
}
static int32_t rmx_slice_cholesky_lower(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_covariance = rmx_copy(a[0], mxDOUBLE_CLASS, 0);
    mxArray *v_n = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_lower = rmx_buffer(mxGetNumberOfElements(v_covariance), mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_cholesky_lower((double *)mxGetData(v_covariance), mxGetNumberOfElements(v_covariance), n, (double *)mxGetData(v_lower), mxGetNumberOfElements(v_lower), dt);
    b[0] = v_lower;
    mxDestroyArray(v_covariance);
    mxDestroyArray(v_n);
    return status;
}
static int32_t rmx_slice_multivariate_normal(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_mean = rmx_copy(a[0], mxDOUBLE_CLASS, 0);
    mxArray *v_lower = rmx_copy(a[1], mxDOUBLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_mean), mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_multivariate_normal((double *)mxGetData(v_mean), mxGetNumberOfElements(v_mean), (double *)mxGetData(v_lower), mxGetNumberOfElements(v_lower), (double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_mean);
    mxDestroyArray(v_lower);
    return status;
}
static int32_t rmx_slice_unit_sphere(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_unit_sphere((double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_unit_ball(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_unit_ball((double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_alias_weights_from_float_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_weights = rmx_copy(a[0], mxSINGLE_CLASS, 0);
    mxArray *v_scaled = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_out = rmx_buffer(1, mxUINT32_CLASS);
    const int32_t status = rm_sampling_alias_weights_from_float_f32((float *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_scaled), mxGetNumberOfElements(v_scaled), (uint32_t *)mxGetData(v_out), dt);
    b[0] = v_scaled;
    b[1] = v_out;
    mxDestroyArray(v_weights);
    return status;
}
static int32_t rmx_slice_alias_build_float_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_weights = rmx_copy(a[0], mxSINGLE_CLASS, 0);
    mxArray *v_scaled = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_threshold = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    mxArray *v_alias = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_work = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT32_CLASS);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_alias_build_float_f32((float *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_scaled), mxGetNumberOfElements(v_scaled), (uint64_t *)mxGetData(v_threshold), mxGetNumberOfElements(v_threshold), (uint32_t *)mxGetData(v_alias), mxGetNumberOfElements(v_alias), (uint32_t *)mxGetData(v_work), mxGetNumberOfElements(v_work), (uint64_t *)mxGetData(v_out), dt);
    b[0] = v_scaled;
    b[1] = v_threshold;
    b[2] = v_alias;
    b[3] = v_out;
    mxDestroyArray(v_weights);
    mxDestroyArray(v_work);
    return status;
}
static int32_t rmx_slice_cholesky_lower_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_covariance = rmx_copy(a[0], mxSINGLE_CLASS, 0);
    mxArray *v_n = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_lower = rmx_buffer(mxGetNumberOfElements(v_covariance), mxSINGLE_CLASS);
    const int32_t status = rm_sampling_cholesky_lower_f32((float *)mxGetData(v_covariance), mxGetNumberOfElements(v_covariance), n, (float *)mxGetData(v_lower), mxGetNumberOfElements(v_lower), dt);
    b[0] = v_lower;
    mxDestroyArray(v_covariance);
    mxDestroyArray(v_n);
    return status;
}
static int32_t rmx_slice_multivariate_normal_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_mean = rmx_copy(a[0], mxSINGLE_CLASS, 0);
    mxArray *v_lower = rmx_copy(a[1], mxSINGLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_mean), mxSINGLE_CLASS);
    const int32_t status = rm_sampling_multivariate_normal_f32((float *)mxGetData(v_mean), mxGetNumberOfElements(v_mean), (float *)mxGetData(v_lower), mxGetNumberOfElements(v_lower), (float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_mean);
    mxDestroyArray(v_lower);
    return status;
}
static int32_t rmx_slice_unit_sphere_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxSINGLE_CLASS);
    const int32_t status = rm_sampling_unit_sphere_f32((float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_unit_ball_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_count = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t count = *(size_t *)mxGetData(v_count);
    mxArray *v_out = rmx_buffer(count, mxSINGLE_CLASS);
    const int32_t status = rm_sampling_unit_ball_f32((float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_count);
    return status;
}
static int32_t rmx_slice_dirichlet(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_alpha = rmx_copy(a[0], mxDOUBLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_alpha), mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_dirichlet((double *)mxGetData(v_alpha), mxGetNumberOfElements(v_alpha), (double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_alpha);
    return status;
}
static int32_t rmx_slice_multinomial(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const uint64_t n = *(uint64_t *)mxGetData(v_n);
    mxArray *v_weights = rmx_copy(a[1], mxDOUBLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    const int32_t status = rm_sampling_multinomial(n, (double *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_weights);
    return status;
}
static int32_t rmx_slice_latin_hypercube_centred(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_product(n, d), mxDOUBLE_CLASS);
    mxArray *v_perm = rmx_buffer(n, mxUINT32_CLASS);
    const int32_t status = rm_sampling_latin_hypercube_centred(n, (double *)mxGetData(v_out), mxGetNumberOfElements(v_out), (uint32_t *)mxGetData(v_perm), mxGetNumberOfElements(v_perm), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_d);
    mxDestroyArray(v_perm);
    return status;
}
static int32_t rmx_slice_jittered_grid(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_k = rmx_copy(a[0], mxUINT32_CLASS, 1);
    const uint32_t k = *(uint32_t *)mxGetData(v_k);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_grid(k, d), mxDOUBLE_CLASS);
    const int32_t status = rm_sampling_jittered_grid(k, d, (double *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_k);
    mxDestroyArray(v_d);
    return status;
}
static int32_t rmx_slice_reservoir_skip_next(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_k = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const uint64_t k = *(uint64_t *)mxGetData(v_k);
    mxArray *v_w = rmx_copy(a[1], mxDOUBLE_CLASS, 1);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    mxArray *v_slot = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_reservoir_skip_next(k, (double *)mxGetData(v_w), (uint64_t *)mxGetData(v_out), (uint64_t *)mxGetData(v_slot), rmx_next, src, dt);
    b[0] = v_out;
    b[1] = v_slot;
    b[2] = v_w;
    mxDestroyArray(v_k);
    return status;
}
static int32_t rmx_slice_dirichlet_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_alpha = rmx_copy(a[0], mxSINGLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_alpha), mxSINGLE_CLASS);
    const int32_t status = rm_sampling_dirichlet_f32((float *)mxGetData(v_alpha), mxGetNumberOfElements(v_alpha), (float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_alpha);
    return status;
}
static int32_t rmx_slice_multinomial_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const uint64_t n = *(uint64_t *)mxGetData(v_n);
    mxArray *v_weights = rmx_copy(a[1], mxSINGLE_CLASS, 0);
    mxArray *v_out = rmx_buffer(mxGetNumberOfElements(v_weights), mxUINT64_CLASS);
    const int32_t status = rm_sampling_multinomial_f32(n, (float *)mxGetData(v_weights), mxGetNumberOfElements(v_weights), (uint64_t *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_weights);
    return status;
}
static int32_t rmx_slice_latin_hypercube_centred_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_n = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const size_t n = *(size_t *)mxGetData(v_n);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_product(n, d), mxSINGLE_CLASS);
    mxArray *v_perm = rmx_buffer(n, mxUINT32_CLASS);
    const int32_t status = rm_sampling_latin_hypercube_centred_f32(n, (float *)mxGetData(v_out), mxGetNumberOfElements(v_out), (uint32_t *)mxGetData(v_perm), mxGetNumberOfElements(v_perm), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_n);
    mxDestroyArray(v_d);
    mxDestroyArray(v_perm);
    return status;
}
static int32_t rmx_slice_jittered_grid_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_k = rmx_copy(a[0], mxUINT32_CLASS, 1);
    const uint32_t k = *(uint32_t *)mxGetData(v_k);
    mxArray *v_d = rmx_copy(a[1], mxUINT64_CLASS, 1);
    const size_t d = *(size_t *)mxGetData(v_d);
    mxArray *v_out = rmx_buffer(rmx_grid(k, d), mxSINGLE_CLASS);
    const int32_t status = rm_sampling_jittered_grid_f32(k, d, (float *)mxGetData(v_out), mxGetNumberOfElements(v_out), rmx_next, src, dt);
    b[0] = v_out;
    mxDestroyArray(v_k);
    mxDestroyArray(v_d);
    return status;
}
static int32_t rmx_slice_reservoir_skip_next_f32(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt)
{
    (void)src;
    mxArray *v_k = rmx_copy(a[0], mxUINT64_CLASS, 1);
    const uint64_t k = *(uint64_t *)mxGetData(v_k);
    mxArray *v_w = rmx_copy(a[1], mxSINGLE_CLASS, 1);
    mxArray *v_out = rmx_buffer(1, mxUINT64_CLASS);
    mxArray *v_slot = rmx_buffer(1, mxUINT64_CLASS);
    const int32_t status = rm_sampling_reservoir_skip_next_f32(k, (float *)mxGetData(v_w), (uint64_t *)mxGetData(v_out), (uint64_t *)mxGetData(v_slot), rmx_next, src, dt);
    b[0] = v_out;
    b[1] = v_slot;
    b[2] = v_w;
    mxDestroyArray(v_k);
    return status;
}
static const rmx_slice_entry rmx_slices[] = {
    {"shuffle_u64", rmx_slice_shuffle_u64, 1, 1},
    {"choose_sorted", rmx_slice_choose_sorted, 2, 1},
    {"reservoir_offer", rmx_slice_reservoir_offer, 3, 2},
    {"weighted_reservoir_offer", rmx_slice_weighted_reservoir_offer, 5, 3},
    {"weighted_reservoir_offer_f32", rmx_slice_weighted_reservoir_offer_f32, 5, 3},
    {"alias_build", rmx_slice_alias_build, 1, 3},
    {"alias_sample", rmx_slice_alias_sample, 3, 1},
    {"stratified", rmx_slice_stratified, 1, 1},
    {"latin_hypercube", rmx_slice_latin_hypercube, 2, 1},
    {"stratified_f32", rmx_slice_stratified_f32, 1, 1},
    {"latin_hypercube_f32", rmx_slice_latin_hypercube_f32, 2, 1},
    {"alias_weights_from_float", rmx_slice_alias_weights_from_float, 1, 2},
    {"alias_build_float", rmx_slice_alias_build_float, 1, 4},
    {"cholesky_lower", rmx_slice_cholesky_lower, 2, 1},
    {"multivariate_normal", rmx_slice_multivariate_normal, 2, 1},
    {"unit_sphere", rmx_slice_unit_sphere, 1, 1},
    {"unit_ball", rmx_slice_unit_ball, 1, 1},
    {"alias_weights_from_float_f32", rmx_slice_alias_weights_from_float_f32, 1, 2},
    {"alias_build_float_f32", rmx_slice_alias_build_float_f32, 1, 4},
    {"cholesky_lower_f32", rmx_slice_cholesky_lower_f32, 2, 1},
    {"multivariate_normal_f32", rmx_slice_multivariate_normal_f32, 2, 1},
    {"unit_sphere_f32", rmx_slice_unit_sphere_f32, 1, 1},
    {"unit_ball_f32", rmx_slice_unit_ball_f32, 1, 1},
    {"dirichlet", rmx_slice_dirichlet, 1, 1},
    {"multinomial", rmx_slice_multinomial, 2, 1},
    {"latin_hypercube_centred", rmx_slice_latin_hypercube_centred, 2, 1},
    {"jittered_grid", rmx_slice_jittered_grid, 2, 1},
    {"reservoir_skip_next", rmx_slice_reservoir_skip_next, 2, 3},
    {"dirichlet_f32", rmx_slice_dirichlet_f32, 1, 1},
    {"multinomial_f32", rmx_slice_multinomial_f32, 2, 1},
    {"latin_hypercube_centred_f32", rmx_slice_latin_hypercube_centred_f32, 2, 1},
    {"jittered_grid_f32", rmx_slice_jittered_grid_f32, 2, 1},
    {"reservoir_skip_next_f32", rmx_slice_reservoir_skip_next_f32, 2, 3}
};
