package com.ricemath.sampling;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;

/**
 * Random samplers: the Java binding of the C library ricemath_sampling_capi.
 *
 * <p>Every method needs a {@link RandomSource} where the C function needs random bits. A method
 * throws {@link SamplingException} when the library rejects the input. Methods keep no memory
 * after the call and are safe to call from many threads when each call has its own source.
 * Methods with {@code float} arguments are the f32 form. A whole-number literal such as {@code 1}
 * picks the {@code float} form: write {@code 1.0} for the {@code double} form.
 *
 * <p>This class is generated from the header of the C library. Read the page java/README.md.
 */
@SuppressWarnings("restricted")
public final class Sampling {
    private static final MethodHandle NEXT = nextHandle();
    private static final ValueLayout.OfLong JAVA_LONG = ValueLayout.JAVA_LONG;
    private static final ValueLayout.OfInt JAVA_INT = ValueLayout.JAVA_INT;
    private static final ValueLayout.OfDouble JAVA_DOUBLE = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfFloat JAVA_FLOAT = ValueLayout.JAVA_FLOAT;
    private static final ValueLayout ADDRESS = ValueLayout.ADDRESS;
    private static final MethodHandle VERSION = Native.handle("rm_sampling_version", FunctionDescriptor.of(ADDRESS));

    private static final MethodHandle H_STANDARD_NORMAL = Native.handle("rm_sampling_standard_normal",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_STANDARD_NORMAL_F32 = Native.handle("rm_sampling_standard_normal_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL = Native.handle("rm_sampling_normal",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_F32 = Native.handle("rm_sampling_normal_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_VON_MISES = Native.handle("rm_sampling_von_mises",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_VON_MISES_F32 = Native.handle("rm_sampling_von_mises_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_TAIL = Native.handle("rm_sampling_normal_tail",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_TAIL_F32 = Native.handle("rm_sampling_normal_tail_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_EXPONENTIAL = Native.handle("rm_sampling_exponential",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_EXPONENTIAL_F32 = Native.handle("rm_sampling_exponential_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_WEIBULL = Native.handle("rm_sampling_weibull",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_WEIBULL_F32 = Native.handle("rm_sampling_weibull_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GUMBEL = Native.handle("rm_sampling_gumbel",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GUMBEL_F32 = Native.handle("rm_sampling_gumbel_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LOGISTIC = Native.handle("rm_sampling_logistic",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LOGISTIC_F32 = Native.handle("rm_sampling_logistic_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_CAUCHY = Native.handle("rm_sampling_cauchy",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_CAUCHY_F32 = Native.handle("rm_sampling_cauchy_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_PARETO = Native.handle("rm_sampling_pareto",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_PARETO_F32 = Native.handle("rm_sampling_pareto_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GAMMA = Native.handle("rm_sampling_gamma",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GAMMA_F32 = Native.handle("rm_sampling_gamma_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BETA = Native.handle("rm_sampling_beta",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BETA_F32 = Native.handle("rm_sampling_beta_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_CHI_SQUARED = Native.handle("rm_sampling_chi_squared",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_CHI_SQUARED_F32 = Native.handle("rm_sampling_chi_squared_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_STUDENT_T = Native.handle("rm_sampling_student_t",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_STUDENT_T_F32 = Native.handle("rm_sampling_student_t_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIFORM_FINE = Native.handle("rm_sampling_uniform_fine",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIFORM_FINE_F32 = Native.handle("rm_sampling_uniform_fine_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIFORM_OPEN = Native.handle("rm_sampling_uniform_open",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIFORM_OPEN_F32 = Native.handle("rm_sampling_uniform_open_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_BERNOULLI = Native.handle("rm_sampling_bernoulli",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GEOMETRIC = Native.handle("rm_sampling_geometric",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BERNOULLI_F32 = Native.handle("rm_sampling_bernoulli_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_GEOMETRIC_F32 = Native.handle("rm_sampling_geometric_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BERNOULLI_RATIO = Native.handle("rm_sampling_bernoulli_ratio",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIFORM_BELOW = Native.handle("rm_sampling_uniform_below",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_SHUFFLE_U64 = Native.handle("rm_sampling_shuffle_u64",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_CHOOSE_SORTED = Native.handle("rm_sampling_choose_sorted",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_RESERVOIR_OFFER = Native.handle("rm_sampling_reservoir_offer",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_WEIGHTED_RESERVOIR_OFFER = Native.handle("rm_sampling_weighted_reservoir_offer",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_WEIGHTED_RESERVOIR_OFFER_F32 = Native.handle("rm_sampling_weighted_reservoir_offer_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_BUILD = Native.handle("rm_sampling_alias_build",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_SAMPLE = Native.handle("rm_sampling_alias_sample",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_STRATIFIED = Native.handle("rm_sampling_stratified",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LATIN_HYPERCUBE = Native.handle("rm_sampling_latin_hypercube",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_STRATIFIED_F32 = Native.handle("rm_sampling_stratified_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LATIN_HYPERCUBE_F32 = Native.handle("rm_sampling_latin_hypercube_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_TRUNCATED = Native.handle("rm_sampling_normal_truncated",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_TRUNCATED_F32 = Native.handle("rm_sampling_normal_truncated_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_BETWEEN = Native.handle("rm_sampling_normal_between",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_NORMAL_BETWEEN_F32 = Native.handle("rm_sampling_normal_between_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_WEIGHTS_FROM_FLOAT = Native.handle("rm_sampling_alias_weights_from_float",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_BUILD_FLOAT = Native.handle("rm_sampling_alias_build_float",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_CHOLESKY_LOWER = Native.handle("rm_sampling_cholesky_lower",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));
    private static final MethodHandle H_MULTIVARIATE_NORMAL = Native.handle("rm_sampling_multivariate_normal",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIT_SPHERE = Native.handle("rm_sampling_unit_sphere",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIT_BALL = Native.handle("rm_sampling_unit_ball",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_WEIGHTS_FROM_FLOAT_F32 = Native.handle("rm_sampling_alias_weights_from_float_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_ALIAS_BUILD_FLOAT_F32 = Native.handle("rm_sampling_alias_build_float_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));
    private static final MethodHandle H_CHOLESKY_LOWER_F32 = Native.handle("rm_sampling_cholesky_lower_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));
    private static final MethodHandle H_MULTIVARIATE_NORMAL_F32 = Native.handle("rm_sampling_multivariate_normal_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIT_SPHERE_F32 = Native.handle("rm_sampling_unit_sphere_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_UNIT_BALL_F32 = Native.handle("rm_sampling_unit_ball_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_FISHER_F = Native.handle("rm_sampling_fisher_f",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_DIRICHLET = Native.handle("rm_sampling_dirichlet",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_POISSON = Native.handle("rm_sampling_poisson",
            FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BINOMIAL = Native.handle("rm_sampling_binomial",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_MULTINOMIAL = Native.handle("rm_sampling_multinomial",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LATIN_HYPERCUBE_CENTERED = Native.handle("rm_sampling_latin_hypercube_centered",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_JITTERED_GRID = Native.handle("rm_sampling_jittered_grid",
            FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_RESERVOIR_SKIP_START = Native.handle("rm_sampling_reservoir_skip_start",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_RESERVOIR_SKIP_NEXT = Native.handle("rm_sampling_reservoir_skip_next",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_FISHER_F_F32 = Native.handle("rm_sampling_fisher_f_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_DIRICHLET_F32 = Native.handle("rm_sampling_dirichlet_f32",
            FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_POISSON_F32 = Native.handle("rm_sampling_poisson_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_BINOMIAL_F32 = Native.handle("rm_sampling_binomial_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_MULTINOMIAL_F32 = Native.handle("rm_sampling_multinomial_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_LATIN_HYPERCUBE_CENTERED_F32 = Native.handle("rm_sampling_latin_hypercube_centered_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_JITTERED_GRID_F32 = Native.handle("rm_sampling_jittered_grid_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_RESERVOIR_SKIP_START_F32 = Native.handle("rm_sampling_reservoir_skip_start_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_RESERVOIR_SKIP_NEXT_F32 = Native.handle("rm_sampling_reservoir_skip_next_f32",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
    private static final MethodHandle H_HYPERGEOMETRIC = Native.handle("rm_sampling_hypergeometric",
            FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    private Sampling() {
    }

    private static MethodHandle nextHandle() {
        try {
            return MethodHandles.lookup().findVirtual(Upcall.class, "next", MethodType.methodType(long.class, MemorySegment.class));
        } catch (ReflectiveOperationException e) {
            throw new ExceptionInInitializerError(e);
        }
    }

    /** The callback of one call: it keeps the first exception of the source and gives 0 after it. */
    private static final class Upcall {
        private final RandomSource source;
        private RuntimeException failure;
        private Error fatal;

        Upcall(RandomSource source) {
            this.source = java.util.Objects.requireNonNull(source, "source");
        }

        long next(MemorySegment ctx) {
            if (failure != null || fatal != null) {
                return 0L;
            }
            try {
                return source.nextU64();
            } catch (RuntimeException e) {
                failure = e;
            } catch (Error e) {
                fatal = e;
            }
            return 0L;
        }

        void rethrow() {
            if (failure != null) {
                throw failure;
            }
            if (fatal != null) {
                throw fatal;
            }
        }
    }

    private static MemorySegment stub(Arena arena, Upcall upcall) {
        return Native.linker().upcallStub(NEXT.bindTo(upcall),
                FunctionDescriptor.of(JAVA_LONG, ADDRESS), arena);
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        try {
            MemorySegment s = (MemorySegment) VERSION.invokeExact();
            return s.reinterpret(64).getString(0);
        } catch (Throwable t) {
            throw Native.unexpected(t);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_standard_normal}.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double standardNormal(RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_STANDARD_NORMAL.invokeExact(stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_standard_normal_f32}.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float standardNormalF32(RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_STANDARD_NORMAL_F32.invokeExact(stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal}.
     *
     * @param mean the argument mean
     * @param standardDeviation the argument standard deviation
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double normal(double mean, double standardDeviation, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_NORMAL.invokeExact(mean, standardDeviation, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_f32}.
     *
     * @param mean the argument mean
     * @param standardDeviation the argument standard deviation
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float normal(float mean, float standardDeviation, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_NORMAL_F32.invokeExact(mean, standardDeviation, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_von_mises}.
     *
     * @param location the mean direction in radians; it must be finite
     * @param concentration the concentration, 0 to 1e15; larger values keep angles closer to {@code location}
     * @param source the random source
     * @return an angle in radians in (-pi, pi]
     * @throws SamplingException when the library rejects the input
     */
    public static double vonMises(double location, double concentration, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_VON_MISES.invokeExact(location, concentration, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_von_mises_f32}.
     *
     * @param location the mean direction in radians; it must be finite
     * @param concentration the concentration, 0 to 1e15; larger values keep angles closer to {@code location}
     * @param source the random source
     * @return an angle in radians in (-pi, pi]
     * @throws SamplingException when the library rejects the input
     */
    public static float vonMises(float location, float concentration, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_VON_MISES_F32.invokeExact(location, concentration, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_tail}.
     *
     * @param a the argument a
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double normalTail(double a, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_NORMAL_TAIL.invokeExact(a, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_tail_f32}.
     *
     * @param a the argument a
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float normalTail(float a, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_NORMAL_TAIL_F32.invokeExact(a, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_exponential}.
     *
     * @param rate the argument rate
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double exponential(double rate, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_EXPONENTIAL.invokeExact(rate, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_exponential_f32}.
     *
     * @param rate the argument rate
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float exponential(float rate, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_EXPONENTIAL_F32.invokeExact(rate, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_weibull}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double weibull(double shape, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_WEIBULL.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_weibull_f32}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float weibull(float shape, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_WEIBULL_F32.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_gumbel}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double gumbel(double location, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_GUMBEL.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_gumbel_f32}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float gumbel(float location, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_GUMBEL_F32.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_logistic}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double logistic(double location, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_LOGISTIC.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_logistic_f32}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float logistic(float location, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_LOGISTIC_F32.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_cauchy}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double cauchy(double location, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_CAUCHY.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_cauchy_f32}.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float cauchy(float location, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_CAUCHY_F32.invokeExact(location, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_pareto}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double pareto(double shape, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_PARETO.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_pareto_f32}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float pareto(float shape, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_PARETO_F32.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_gamma}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double gamma(double shape, double scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_GAMMA.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_gamma_f32}.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float gamma(float shape, float scale, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_GAMMA_F32.invokeExact(shape, scale, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_beta}.
     *
     * @param a the argument a
     * @param b the argument b
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double beta(double a, double b, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_BETA.invokeExact(a, b, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_beta_f32}.
     *
     * @param a the argument a
     * @param b the argument b
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float beta(float a, float b, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_BETA_F32.invokeExact(a, b, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_chi_squared}.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double chiSquared(double degreesOfFreedom, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_CHI_SQUARED.invokeExact(degreesOfFreedom, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_chi_squared_f32}.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float chiSquared(float degreesOfFreedom, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_CHI_SQUARED_F32.invokeExact(degreesOfFreedom, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_student_t}.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double studentT(double degreesOfFreedom, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_STUDENT_T.invokeExact(degreesOfFreedom, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_student_t_f32}.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float studentT(float degreesOfFreedom, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_STUDENT_T_F32.invokeExact(degreesOfFreedom, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_uniform_fine}.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double uniformFine(RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_UNIFORM_FINE.invokeExact(stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_uniform_fine_f32}.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float uniformFineF32(RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_UNIFORM_FINE_F32.invokeExact(stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_uniform_open}.
     *
     * @param bits the argument bits
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double uniformOpen(long bits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_UNIFORM_OPEN.invokeExact(bits, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_uniform_open_f32}.
     *
     * @param bits the argument bits
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float uniformOpenF32(long bits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_UNIFORM_OPEN_F32.invokeExact(bits, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_bernoulli}.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static boolean bernoulli(double p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_INT);
            int code;
            try {
                code = (int) H_BERNOULLI.invokeExact(p, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Calls the C function {@code rm_sampling_geometric}.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long geometric(double p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_GEOMETRIC.invokeExact(p, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_bernoulli_f32}.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static boolean bernoulli(float p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_INT);
            int code;
            try {
                code = (int) H_BERNOULLI_F32.invokeExact(p, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Calls the C function {@code rm_sampling_geometric_f32}.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long geometric(float p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_GEOMETRIC_F32.invokeExact(p, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_bernoulli_ratio}.
     *
     * @param numerator the argument numerator
     * @param denominator the argument denominator
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static boolean bernoulliRatio(long numerator, long denominator, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_INT);
            int code;
            try {
                code = (int) H_BERNOULLI_RATIO.invokeExact(numerator, denominator, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Calls the C function {@code rm_sampling_uniform_below}.
     *
     * @param n the argument n
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long uniformBelow(long n, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_UNIFORM_BELOW.invokeExact(n, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_shuffle_u64}.
     *
     * @param items the argument items
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void shuffleU64(long[] items, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_items = Native.in(arena, items);
            int code;
            try {
                code = (int) H_SHUFFLE_U64.invokeExact(s_items, (long) items.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_items, items);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_choose_sorted}.
     *
     * @param n the argument n
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void chooseSorted(long n, long[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_CHOOSE_SORTED.invokeExact(n, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_reservoir_offer}.
     *
     * @param items the argument items
     * @param seen the argument seen
     * @param item the argument item
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void reservoirOffer(long[] items, long[] seen, long item, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_items = Native.in(arena, items);
            Native.one(seen, seen.length, "seen");
            MemorySegment s_seen = Native.in(arena, seen);
            int code;
            try {
                code = (int) H_RESERVOIR_OFFER.invokeExact(s_items, (long) items.length, s_seen, item, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_items, items);
            Native.back(s_seen, seen);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_weighted_reservoir_offer}.
     *
     * @param items the argument items
     * @param keys the argument keys
     * @param len the argument len
     * @param item the argument item
     * @param weight the argument weight
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void weightedReservoirOffer(long[] items, double[] keys, long[] len, long item, double weight, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_items = Native.in(arena, items);
            MemorySegment s_keys = Native.in(arena, keys);
            Native.one(len, len.length, "len");
            MemorySegment s_len = Native.in(arena, len);
            int code;
            try {
                code = (int) H_WEIGHTED_RESERVOIR_OFFER.invokeExact(s_items, (long) items.length, s_keys, (long) keys.length, s_len, item, weight, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_items, items);
            Native.back(s_keys, keys);
            Native.back(s_len, len);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_weighted_reservoir_offer_f32}.
     *
     * @param items the argument items
     * @param keys the argument keys
     * @param len the argument len
     * @param item the argument item
     * @param weight the argument weight
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void weightedReservoirOffer(long[] items, float[] keys, long[] len, long item, float weight, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_items = Native.in(arena, items);
            MemorySegment s_keys = Native.in(arena, keys);
            Native.one(len, len.length, "len");
            MemorySegment s_len = Native.in(arena, len);
            int code;
            try {
                code = (int) H_WEIGHTED_RESERVOIR_OFFER_F32.invokeExact(s_items, (long) items.length, s_keys, (long) keys.length, s_len, item, weight, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_items, items);
            Native.back(s_keys, keys);
            Native.back(s_len, len);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_build}.
     *
     * @param weights the argument weights
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasBuild(long[] weights, long[] threshold, int[] alias, int[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_threshold = Native.in(arena, threshold);
            MemorySegment s_alias = Native.in(arena, alias);
            MemorySegment s_work = Native.in(arena, work);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_ALIAS_BUILD.invokeExact(s_weights, (long) weights.length, s_threshold, (long) threshold.length, s_alias, (long) alias.length, s_work, (long) work.length, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_threshold, threshold);
            Native.back(s_alias, alias);
            Native.back(s_work, work);
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_sample}.
     *
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param total the argument total
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasSample(long[] threshold, int[] alias, long total, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_threshold = Native.in(arena, threshold);
            MemorySegment s_alias = Native.in(arena, alias);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_ALIAS_SAMPLE.invokeExact(s_threshold, (long) threshold.length, s_alias, (long) alias.length, total, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_stratified}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void stratified(double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_STRATIFIED.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_latin_hypercube}.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void latinHypercube(long n, double[] out, int[] perm, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            MemorySegment s_perm = Native.in(arena, perm);
            int code;
            try {
                code = (int) H_LATIN_HYPERCUBE.invokeExact(n, s_out, (long) out.length, s_perm, (long) perm.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.back(s_perm, perm);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_stratified_f32}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void stratified(float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_STRATIFIED_F32.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_latin_hypercube_f32}.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void latinHypercube(long n, float[] out, int[] perm, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            MemorySegment s_perm = Native.in(arena, perm);
            int code;
            try {
                code = (int) H_LATIN_HYPERCUBE_F32.invokeExact(n, s_out, (long) out.length, s_perm, (long) perm.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.back(s_perm, perm);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_truncated}.
     *
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double normalTruncated(double lower, double upper, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_NORMAL_TRUNCATED.invokeExact(lower, upper, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_truncated_f32}.
     *
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float normalTruncated(float lower, float upper, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_NORMAL_TRUNCATED_F32.invokeExact(lower, upper, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_between}.
     *
     * @param mean the argument mean
     * @param stdDev the argument std dev
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double normalBetween(double mean, double stdDev, double lower, double upper, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_NORMAL_BETWEEN.invokeExact(mean, stdDev, lower, upper, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_normal_between_f32}.
     *
     * @param mean the argument mean
     * @param stdDev the argument std dev
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float normalBetween(float mean, float stdDev, float lower, float upper, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_NORMAL_BETWEEN_F32.invokeExact(mean, stdDev, lower, upper, stub, MemorySegment.NULL, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_weights_from_float}.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasWeightsFromFloat(double[] weights, long[] scaled) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_scaled = Native.in(arena, scaled);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_INT);
            int code;
            try {
                code = (int) H_ALIAS_WEIGHTS_FROM_FLOAT.invokeExact(s_weights, (long) weights.length, s_scaled, (long) scaled.length, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_scaled, scaled);
            Native.check(code, det);
            return Integer.toUnsignedLong(o_out.get(ValueLayout.JAVA_INT, 0));
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_build_float}.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasBuildFloat(double[] weights, long[] scaled, long[] threshold, int[] alias, int[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_scaled = Native.in(arena, scaled);
            MemorySegment s_threshold = Native.in(arena, threshold);
            MemorySegment s_alias = Native.in(arena, alias);
            MemorySegment s_work = Native.in(arena, work);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_ALIAS_BUILD_FLOAT.invokeExact(s_weights, (long) weights.length, s_scaled, (long) scaled.length, s_threshold, (long) threshold.length, s_alias, (long) alias.length, s_work, (long) work.length, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_scaled, scaled);
            Native.back(s_threshold, threshold);
            Native.back(s_alias, alias);
            Native.back(s_work, work);
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_cholesky_lower}.
     *
     * @param covariance the argument covariance
     * @param n the argument n
     * @param lower the argument lower
     * @throws SamplingException when the library rejects the input
     */
    public static void choleskyLower(double[] covariance, long n, double[] lower) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_covariance = Native.in(arena, covariance);
            MemorySegment s_lower = Native.in(arena, lower);
            int code;
            try {
                code = (int) H_CHOLESKY_LOWER.invokeExact(s_covariance, (long) covariance.length, n, s_lower, (long) lower.length, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_lower, lower);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_multivariate_normal}.
     *
     * @param mean the argument mean
     * @param lower the argument lower
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void multivariateNormal(double[] mean, double[] lower, double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_mean = Native.in(arena, mean);
            MemorySegment s_lower = Native.in(arena, lower);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_MULTIVARIATE_NORMAL.invokeExact(s_mean, (long) mean.length, s_lower, (long) lower.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_unit_sphere}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void unitSphere(double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_UNIT_SPHERE.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_unit_ball}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void unitBall(double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_UNIT_BALL.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_weights_from_float_f32}.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasWeightsFromFloat(float[] weights, long[] scaled) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_scaled = Native.in(arena, scaled);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_INT);
            int code;
            try {
                code = (int) H_ALIAS_WEIGHTS_FROM_FLOAT_F32.invokeExact(s_weights, (long) weights.length, s_scaled, (long) scaled.length, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_scaled, scaled);
            Native.check(code, det);
            return Integer.toUnsignedLong(o_out.get(ValueLayout.JAVA_INT, 0));
        }
    }

    /**
     * Calls the C function {@code rm_sampling_alias_build_float_f32}.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long aliasBuildFloat(float[] weights, long[] scaled, long[] threshold, int[] alias, int[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_scaled = Native.in(arena, scaled);
            MemorySegment s_threshold = Native.in(arena, threshold);
            MemorySegment s_alias = Native.in(arena, alias);
            MemorySegment s_work = Native.in(arena, work);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_ALIAS_BUILD_FLOAT_F32.invokeExact(s_weights, (long) weights.length, s_scaled, (long) scaled.length, s_threshold, (long) threshold.length, s_alias, (long) alias.length, s_work, (long) work.length, o_out, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_scaled, scaled);
            Native.back(s_threshold, threshold);
            Native.back(s_alias, alias);
            Native.back(s_work, work);
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_cholesky_lower_f32}.
     *
     * @param covariance the argument covariance
     * @param n the argument n
     * @param lower the argument lower
     * @throws SamplingException when the library rejects the input
     */
    public static void choleskyLower(float[] covariance, long n, float[] lower) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = Native.detail(arena);
            MemorySegment s_covariance = Native.in(arena, covariance);
            MemorySegment s_lower = Native.in(arena, lower);
            int code;
            try {
                code = (int) H_CHOLESKY_LOWER_F32.invokeExact(s_covariance, (long) covariance.length, n, s_lower, (long) lower.length, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            Native.back(s_lower, lower);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_multivariate_normal_f32}.
     *
     * @param mean the argument mean
     * @param lower the argument lower
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void multivariateNormal(float[] mean, float[] lower, float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_mean = Native.in(arena, mean);
            MemorySegment s_lower = Native.in(arena, lower);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_MULTIVARIATE_NORMAL_F32.invokeExact(s_mean, (long) mean.length, s_lower, (long) lower.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_unit_sphere_f32}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void unitSphere(float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_UNIT_SPHERE_F32.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_unit_ball_f32}.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void unitBall(float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_UNIT_BALL_F32.invokeExact(s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_fisher_f}.
     *
     * @param d1 the argument d 1
     * @param d2 the argument d 2
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double fisherF(double d1, double d2, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_FISHER_F.invokeExact(d1, d2, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_dirichlet}.
     *
     * @param alpha the argument alpha
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void dirichlet(double[] alpha, double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_alpha = Native.in(arena, alpha);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_DIRICHLET.invokeExact(s_alpha, (long) alpha.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_poisson}.
     *
     * @param mean the argument mean
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long poisson(double mean, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_POISSON.invokeExact(mean, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_binomial}.
     *
     * @param n the argument n
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long binomial(long n, double p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_BINOMIAL.invokeExact(n, p, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_multinomial}.
     *
     * @param n the argument n
     * @param weights the argument weights
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void multinomial(long n, double[] weights, long[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_MULTINOMIAL.invokeExact(n, s_weights, (long) weights.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_latin_hypercube_centered}.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void latinHypercubeCentered(long n, double[] out, int[] perm, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            MemorySegment s_perm = Native.in(arena, perm);
            int code;
            try {
                code = (int) H_LATIN_HYPERCUBE_CENTERED.invokeExact(n, s_out, (long) out.length, s_perm, (long) perm.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.back(s_perm, perm);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_jittered_grid}.
     *
     * @param k the argument k
     * @param d the argument d
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void jitteredGrid(int k, long d, double[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_JITTERED_GRID.invokeExact(k, d, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_reservoir_skip_start}.
     *
     * @param k the argument k
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static double reservoirSkipStart(long k, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code;
            try {
                code = (int) H_RESERVOIR_SKIP_START.invokeExact(k, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_reservoir_skip_next}.
     *
     * @param k the argument k
     * @param w the argument w
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static ReservoirSkip reservoirSkipNext(long k, double[] w, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            Native.one(w, w.length, "w");
            MemorySegment s_w = Native.in(arena, w);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment o_slot = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_RESERVOIR_SKIP_NEXT.invokeExact(k, s_w, o_out, o_slot, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_w, w);
            Native.check(code, det);
            return new ReservoirSkip(o_out.get(ValueLayout.JAVA_LONG, 0), o_slot.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Calls the C function {@code rm_sampling_fisher_f_f32}.
     *
     * @param d1 the argument d 1
     * @param d2 the argument d 2
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float fisherF(float d1, float d2, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_FISHER_F_F32.invokeExact(d1, d2, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_dirichlet_f32}.
     *
     * @param alpha the argument alpha
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void dirichlet(float[] alpha, float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_alpha = Native.in(arena, alpha);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_DIRICHLET_F32.invokeExact(s_alpha, (long) alpha.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_poisson_f32}.
     *
     * @param mean the argument mean
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long poisson(float mean, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_POISSON_F32.invokeExact(mean, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_binomial_f32}.
     *
     * @param n the argument n
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long binomial(long n, float p, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_BINOMIAL_F32.invokeExact(n, p, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_multinomial_f32}.
     *
     * @param n the argument n
     * @param weights the argument weights
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void multinomial(long n, float[] weights, long[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_weights = Native.in(arena, weights);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_MULTINOMIAL_F32.invokeExact(n, s_weights, (long) weights.length, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_latin_hypercube_centered_f32}.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void latinHypercubeCentered(long n, float[] out, int[] perm, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            MemorySegment s_perm = Native.in(arena, perm);
            int code;
            try {
                code = (int) H_LATIN_HYPERCUBE_CENTERED_F32.invokeExact(n, s_out, (long) out.length, s_perm, (long) perm.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.back(s_perm, perm);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_jittered_grid_f32}.
     *
     * @param k the argument k
     * @param d the argument d
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    public static void jitteredGrid(int k, long d, float[] out, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment s_out = Native.in(arena, out);
            int code;
            try {
                code = (int) H_JITTERED_GRID_F32.invokeExact(k, d, s_out, (long) out.length, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_out, out);
            Native.check(code, det);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_reservoir_skip_start_f32}.
     *
     * @param k the argument k
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static float reservoirSkipStartF32(long k, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code;
            try {
                code = (int) H_RESERVOIR_SKIP_START_F32.invokeExact(k, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls the C function {@code rm_sampling_reservoir_skip_next_f32}.
     *
     * @param k the argument k
     * @param w the argument w
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static ReservoirSkip reservoirSkipNext(long k, float[] w, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            Native.one(w, w.length, "w");
            MemorySegment s_w = Native.in(arena, w);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment o_slot = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_RESERVOIR_SKIP_NEXT_F32.invokeExact(k, s_w, o_out, o_slot, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.back(s_w, w);
            Native.check(code, det);
            return new ReservoirSkip(o_out.get(ValueLayout.JAVA_LONG, 0), o_slot.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Calls the C function {@code rm_sampling_hypergeometric}.
     *
     * @param population the argument population
     * @param successes the argument successes
     * @param draws the argument draws
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    public static long hypergeometric(long population, long successes, long draws, RandomSource source) {
        try (Arena arena = Arena.ofConfined()) {
            Upcall upcall = new Upcall(source);
            MemorySegment stub = stub(arena, upcall);
            MemorySegment det = Native.detail(arena);
            MemorySegment o_out = arena.allocate(ValueLayout.JAVA_LONG);
            int code;
            try {
                code = (int) H_HYPERGEOMETRIC.invokeExact(population, successes, draws, o_out, stub, MemorySegment.NULL, det);
            } catch (Throwable t) {
                throw Native.unexpected(t);
            }
            upcall.rethrow();
            Native.check(code, det);
            return o_out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

}
