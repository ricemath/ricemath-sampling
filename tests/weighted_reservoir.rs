//! Replay and property tests for weighted reservoir offers.
#![cfg(test)]
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::{weighted_reservoir::weighted_reservoir_offer, Error, Float};

fn replay<T: Float>() -> (usize, usize) {
    ints::replay_ints("weighted_reservoir_offer", |v, a| {
        let (mut r, _) = rng::seeded(v);
        let weights: Vec<T> = a
            .iter()
            .map(|s| T::from_f64(s.parse().expect("weight")))
            .collect();
        let k = v
            .split('/')
            .find_map(|p| p.strip_prefix('k')?.parse::<usize>().ok())
            .expect("k");
        let (mut items, mut keys, mut len) = (vec![0; k], vec![T::ZERO; k], 0);
        for (i, w) in weights.into_iter().enumerate() {
            weighted_reservoir_offer(
                &mut items,
                &mut keys,
                &mut len,
                u64::try_from(i).expect("item"),
                w,
                &mut r,
            )?;
        }
        Ok(items[..len].to_vec())
    })
}
#[test]
fn fixture_replay() {
    assert_eq!(replay::<f64>(), (42, 2));
    assert_eq!(replay::<f32>(), (42, 2));
}

fn frequency<T: Float>() {
    let mut counts = [0_u32; 4];
    for seed in 0..50_000_u32 {
        let mut r = rng::SplitMix64::new(u64::from(seed));
        let (mut items, mut keys, mut len) = ([0; 1], [T::ZERO; 1], 0);
        for (i, w) in [1.0_f64, 2.0, 3.0, 4.0].iter().enumerate() {
            weighted_reservoir_offer(
                &mut items,
                &mut keys,
                &mut len,
                u64::try_from(i).unwrap(),
                T::from_f64(*w),
                &mut r,
            )
            .unwrap();
        }
        counts[usize::try_from(items[0]).unwrap()] += 1;
    }
    for (i, w) in [1.0_f64, 2.0, 3.0, 4.0].iter().enumerate() {
        let p = *w / 10.0;
        let sigma = (50_000.0 * p * (1.0 - p)).sqrt();
        assert!((f64::from(counts[i]) - 50_000.0 * p).abs() <= 5.0 * sigma);
    }
}
#[test]
fn weighted_frequency() {
    frequency::<f64>();
    frequency::<f32>();
}

#[test]
fn zero_weight_draws_nothing() {
    struct Count(u32);
    impl ricemath_sampling::RandomSource for Count {
        fn next_u64(&mut self) -> u64 {
            self.0 += 1;
            0
        }
    }
    let (mut r, mut items, mut keys, mut len) = (Count(0), [0; 2], [0.0; 2], 0);
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 7, 0.0, &mut r).unwrap();
    assert_eq!((len, r.0), (0, 0));
}
#[test]
fn reservoir_unique_and_bounded() {
    let (mut r, mut items, mut keys, mut len) = (rng::SplitMix64::new(8), [0; 3], [0.0; 3], 0);
    for (i, w) in [0.0, 1.0, 0.0, 2.0, 3.0, 0.0].iter().enumerate() {
        weighted_reservoir_offer(
            &mut items,
            &mut keys,
            &mut len,
            u64::try_from(i).unwrap(),
            *w,
            &mut r,
        )
        .unwrap();
        assert!(
            len <= 3
                && items[..len]
                    .iter()
                    .enumerate()
                    .all(|(j, x)| !items[..j].contains(x))
        );
    }
    assert_eq!(len, 3);
}
#[test]
fn invalid_inputs_name_argument() {
    let (mut r, cases) = (
        rng::SplitMix64::new(0),
        [
            (vec![], vec![], 0, 0.0, "items"),
            (vec![0], vec![], 0, 1.0, "keys"),
            (vec![0], vec![0.0], 2, 1.0, "len"),
            (vec![0], vec![0.0], 0, f64::NAN, "weight"),
        ],
    );
    for (mut items, mut keys, mut len, weight, name) in cases {
        let e = weighted_reservoir_offer(&mut items, &mut keys, &mut len, 1, weight, &mut r)
            .unwrap_err();
        assert!(matches!(e, Error::InvalidInput { name: n, .. } if n == name));
    }
}
