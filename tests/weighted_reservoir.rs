//! Replay and property tests for weighted reservoir offers.
#![cfg(test)]
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
use ricemath_sampling::{Error, Float};

fn replay_typed<T: Float>() -> (usize, usize) {
    ints::replay_ints("weighted_reservoir_offer", |variant, args| {
        let (mut source, _) = rng::seeded(variant);
        let weights: Vec<T> = args
            .iter()
            .map(|s| T::from_f64(s.parse().expect("weight")))
            .collect();
        let k = variant
            .split('/')
            .find_map(|p| p.strip_prefix('k')?.parse::<usize>().ok())
            .expect("k");
        let mut items = vec![0_u64; k];
        let mut keys = vec![T::ZERO; k];
        let mut len = 0;
        for (item, weight) in weights.into_iter().enumerate() {
            weighted_reservoir_offer(
                &mut items,
                &mut keys,
                &mut len,
                u64::try_from(item).expect("item"),
                weight,
                &mut source,
            )?;
        }
        Ok(items[..len].to_vec())
    })
}

#[test]
fn integer_fixtures_replay_for_f64_and_f32() {
    assert_eq!(replay_typed::<f64>(), (42, 2));
    assert_eq!(replay_typed::<f32>(), (42, 2));
}

fn frequency_check<T: Float>() {
    let weights = [1.0_f64, 2.0, 3.0, 4.0];
    let mut counts = [0_u32; 4];
    const RUNS: u32 = 50_000;
    for seed in 0..RUNS {
        let mut source = rng::SplitMix64::new(u64::from(seed));
        let mut items = [0_u64; 1];
        let mut keys = [T::ZERO; 1];
        let mut len = 0;
        for (i, weight) in weights.iter().enumerate() {
            let w = T::from_f64(*weight);
            weighted_reservoir_offer(
                &mut items,
                &mut keys,
                &mut len,
                u64::try_from(i).expect("index"),
                w,
                &mut source,
            )
            .expect("valid offer");
        }
        let picked = usize::try_from(items[0]).expect("item index");
        counts[picked] += 1;
    }
    for (i, weight) in weights.iter().enumerate() {
        let p = *weight / 10.0;
        let sigma = (f64::from(RUNS) * p * (1.0 - p)).sqrt();
        assert!((f64::from(counts[i]) - f64::from(RUNS) * p).abs() <= 5.0 * sigma);
    }
}

#[test]
fn weighted_choice_frequency_within_five_sigma() {
    frequency_check::<f64>();
    frequency_check::<f32>();
}

#[test]
fn zero_weight_does_not_draw_or_enter_reservoir() {
    struct Count(usize);
    impl ricemath_sampling::RandomSource for Count {
        fn next_u64(&mut self) -> u64 {
            self.0 += 1;
            0
        }
    }
    let mut source = Count(0);
    let mut items = [0_u64; 2];
    let mut keys = [0.0_f64; 2];
    let mut len = 0;
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 7, 0.0, &mut source).unwrap();
    assert_eq!(len, 0);
    assert_eq!(source.0, 0);
}

#[test]
fn reservoir_fills_with_positive_unique_items() {
    let mut source = rng::SplitMix64::new(8);
    let mut items = [0_u64; 3];
    let mut keys = [0.0_f64; 3];
    let mut len = 0;
    for (i, weight) in [0.0, 1.0, 0.0, 2.0, 3.0, 0.0].iter().enumerate() {
        weighted_reservoir_offer(
            &mut items,
            &mut keys,
            &mut len,
            u64::try_from(i).unwrap(),
            *weight,
            &mut source,
        )
        .unwrap();
        assert!(len <= 3);
        for a in 0..len {
            for b in (a + 1)..len {
                assert_ne!(items[a], items[b]);
            }
        }
    }
    assert_eq!(len, 3);
}

#[test]
fn invalid_inputs_name_argument() {
    let mut source = rng::SplitMix64::new(0);
    let mut items = [0_u64; 1];
    let mut keys = [0.0_f64; 1];
    let cases = [
        (Vec::new(), vec![], 0, 0.0, "items"),
        (vec![0], vec![], 0, 1.0, "keys"),
        (vec![0], vec![0.0], 2, 1.0, "len"),
        (vec![0], vec![0.0], 0, f64::NAN, "weight"),
    ];
    for (it, ky, mut len, weight, expected) in cases {
        let err = weighted_reservoir_offer(
            &mut it.clone(),
            &mut ky.clone(),
            &mut len,
            1,
            weight,
            &mut source,
        )
        .unwrap_err();
        assert!(matches!(err, Error::InvalidInput { name, .. } if name == expected));
    }
    let err =
        weighted_reservoir_offer(&mut items, &mut keys, &mut 0, 1, f64::INFINITY, &mut source)
            .unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "weight", .. }));
}
