//! Inversion replay routes O/X and independent route P properties.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::inversion::{cauchy, exponential, gumbel, logistic, pareto, weibull};
use ricemath_sampling::{Error, Float, RandomSource};

macro_rules! replay_test {
    ($test:ident, $function:ident, [$($arg:expr),*], $counts:expr) => {
        #[test]
        fn $test() {
            macro_rules! run {
                ($t:ty, $want:expr) => {{
                    let r = common::replay::<$t, _>(stringify!($function), |v, a| {
                        let (mut g, i) = rng::seeded(v);
                        let mut last = <$t as Float>::ZERO;
                        for _ in 0..=i {
                            last = $function($(a[$arg],)* &mut g)?;
                        }
                        Ok(last)
                    });
                    assert_eq!((r.rows, r.error_rows, r.x_rows), $want);
                }};
            }
            let (double, single) = $counts;
            run!(f64, double);
            run!(f32, single);
        }
    };
}
replay_test!(
    exponential_replay,
    exponential,
    [0],
    ((83, 3, 80), (83, 3, 80))
);
replay_test!(weibull_replay, weibull, [0, 1], ((82, 2, 80), (81, 2, 79)));
replay_test!(gumbel_replay, gumbel, [0, 1], ((62, 2, 60), (62, 2, 60)));
replay_test!(
    logistic_replay,
    logistic,
    [0, 1],
    ((62, 2, 60), (62, 2, 60))
);
replay_test!(cauchy_replay, cauchy, [0, 1], ((61, 1, 60), (61, 1, 60)));
replay_test!(pareto_replay, pareto, [0, 1], ((79, 9, 70), (76, 14, 62)));

struct Words(std::vec::IntoIter<u64>);
impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        self.0.next().expect("unexpected draw")
    }
}
struct Never;
impl RandomSource for Never {
    fn next_u64(&mut self) -> u64 {
        panic!("invalid input drew a word")
    }
}

fn properties<T: Float>() {
    let mut a = rng::SplitMix64::new(123);
    let mut b = rng::SplitMix64::new(123);
    let (zero, one, two, three) = (T::ZERO, T::ONE, T::TWO, T::from_u32(3));
    for _ in 0..100 {
        let x = [
            exponential(one, &mut a),
            weibull(two, three, &mut a),
            gumbel(zero, one, &mut a),
            logistic(zero, one, &mut a),
            cauchy(zero, one, &mut a),
            pareto(two, three, &mut a),
        ];
        let y = [
            exponential(one, &mut b),
            weibull(two, three, &mut b),
            gumbel(zero, one, &mut b),
            logistic(zero, one, &mut b),
            cauchy(zero, one, &mut b),
            pareto(two, three, &mut b),
        ];
        for (left, right) in x.into_iter().zip(y) {
            assert_eq!(
                left.unwrap().to_f64().to_bits(),
                right.unwrap().to_f64().to_bits()
            );
        }
        assert!(x[0].unwrap() > zero);
        assert!(x[1].unwrap() > zero);
        assert!(x[5].unwrap() >= three);
    }
    for side in [0, 1_u64 << 63] {
        for words in [vec![side, 1 << 5, 0], vec![side, 0, 1 << 63, 0]] {
            let value = exponential(one, &mut Words(words.into_iter()))
                .unwrap()
                .to_f64();
            if side == 0 {
                assert!(value > 0.0 && value < 1e-17);
            } else {
                assert!(value > 41.0);
            }
        }
    }
    let mut g = rng::SplitMix64::new(42);
    let (mut e, mut l, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..20_001 {
        e.push(exponential(one, &mut g).unwrap().to_f64());
        l.push(logistic(zero, one, &mut g).unwrap().to_f64());
        c.push(cauchy(zero, one, &mut g).unwrap().to_f64());
    }
    for values in [&mut e, &mut l, &mut c] {
        values.sort_by(f64::total_cmp);
    }
    assert!((e[10_000] - core::f64::consts::LN_2).abs() < 0.03);
    assert!(l[10_000].abs() < 0.05);
    assert!(c[10_000].abs() < 0.05);
}

fn invalid_inputs<T: Float>() {
    macro_rules! invalid {
        ($result:expr, $name:literal) => {
            assert!(matches!(
                $result,
                Err(Error::InvalidInput { name: $name, .. })
            ));
        };
    }
    let (zero, one) = (T::ZERO, T::ONE);
    for bad in [zero, -one, T::NAN, T::INFINITY, -T::INFINITY] {
        invalid!(exponential(bad, &mut Never), "rate");
        invalid!(weibull(bad, zero, &mut Never), "shape");
        invalid!(weibull(one, bad, &mut Never), "scale");
        invalid!(pareto(bad, zero, &mut Never), "shape");
        invalid!(pareto(one, bad, &mut Never), "scale");
        invalid!(gumbel(zero, bad, &mut Never), "scale");
        invalid!(logistic(zero, bad, &mut Never), "scale");
        invalid!(cauchy(zero, bad, &mut Never), "scale");
    }
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        invalid!(gumbel(bad, zero, &mut Never), "location");
        invalid!(logistic(bad, zero, &mut Never), "location");
        invalid!(cauchy(bad, zero, &mut Never), "location");
    }
}

#[test]
fn route_p_f64() {
    properties::<f64>();
    invalid_inputs::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
    invalid_inputs::<f32>();
}
