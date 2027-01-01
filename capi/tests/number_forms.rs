//! Given indexed number forms, the C boundary preserves exact integer inputs and caller buffers.
#![cfg(test)]
use ricemath_sampling_capi::{
    RmRatio, rm_sampling_alias_build_float, rm_sampling_alias_build_float_f32,
    rm_sampling_alias_build_float_i64, rm_sampling_alias_build_float_ratio,
    rm_sampling_alias_weights_from_float, rm_sampling_alias_weights_from_float_f32,
    rm_sampling_alias_weights_from_float_i64, rm_sampling_alias_weights_from_float_ratio,
};
use std::{fs, path::Path, ptr};

#[test]
fn indexed_forms_have_exports_or_documented_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_sampling.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        for (column, ending) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("rm_sampling_{}_{}", cells[1], ending);
            assert!(
                header.contains(&format!("{name}("))
                    || page.contains(&format!("`{}`: no C binding", cells[1])),
                "missing {name}"
            );
        }
    }
}

#[test]
fn list_examples_match_plain_and_f32() {
    let mut expected = [0; 2];
    let mut expected_power = 0;
    let mut actual = [0; 2];
    let mut power = 0;
    let mut values = [0.0; 2];
    // SAFETY: all arrays and scalar outputs are live, correctly sized, and disjoint.
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float(
                [1.0, 3.0].as_ptr(),
                2,
                expected.as_mut_ptr(),
                2,
                &raw mut expected_power,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_f32(
                [1.0, 3.0].as_ptr(),
                2,
                actual.as_mut_ptr(),
                2,
                &raw mut power,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((actual, power), (expected, expected_power));
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_i64(
                [1, 3].as_ptr(),
                2,
                actual.as_mut_ptr(),
                2,
                values.as_mut_ptr(),
                2,
                &raw mut power,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((actual, power), (expected, expected_power));
    let weights = [RmRatio { num: 2, den: 2 }, RmRatio { num: -6, den: -2 }];
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_ratio(
                weights.as_ptr(),
                2,
                actual.as_mut_ptr(),
                2,
                values.as_mut_ptr(),
                2,
                &raw mut power,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((actual, power), (expected, expected_power));

    let (mut scaled, mut threshold, mut alias, mut work) = ([0; 2], [0; 2], [0; 2], [0; 2]);
    let mut total = 0;
    // SAFETY: all buffers and outputs are disjoint live values with the declared sizes.
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float(
                [1.0, 3.0].as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        0
    );
    let expected = (scaled, threshold, alias, total);
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_f32(
                [1.0, 3.0].as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((scaled, threshold, alias, total), expected);
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_i64(
                [1, 3].as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                values.as_mut_ptr(),
                2,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((scaled, threshold, alias, total), expected);
    let weights = [RmRatio { num: 1, den: 1 }, RmRatio { num: 3, den: 1 }];
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_ratio(
                weights.as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                values.as_mut_ptr(),
                2,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((scaled, threshold, alias, total), expected);
}

#[test]
fn invalid_numbers_preserve_outputs_and_report_fields() {
    for bad in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
    ] {
        let (mut scaled, mut threshold, mut alias, mut work) = ([77; 1], [77; 1], [77; 1], [77; 1]);
        let mut values = [0.0];
        let (mut power, mut total) = (77, 77);
        // SAFETY: the invalid numbers are ordinary initialized values; pointers remain valid and disjoint.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
            unsafe {
                rm_sampling_alias_weights_from_float_ratio(
                    &raw const bad,
                    1,
                    scaled.as_mut_ptr(),
                    1,
                    values.as_mut_ptr(),
                    1,
                    &raw mut power,
                    ptr::null_mut(),
                )
            },
            257
        );
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
            unsafe {
                rm_sampling_alias_build_float_ratio(
                    &raw const bad,
                    1,
                    scaled.as_mut_ptr(),
                    1,
                    threshold.as_mut_ptr(),
                    1,
                    alias.as_mut_ptr(),
                    1,
                    work.as_mut_ptr(),
                    1,
                    values.as_mut_ptr(),
                    1,
                    &raw mut total,
                    ptr::null_mut(),
                )
            },
            257
        );
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
            unsafe {
                rm_sampling_alias_weights_from_float_i64(
                    [9_007_199_254_740_993].as_ptr(),
                    1,
                    scaled.as_mut_ptr(),
                    1,
                    values.as_mut_ptr(),
                    1,
                    &raw mut power,
                    ptr::null_mut(),
                )
            },
            257
        );
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
            unsafe {
                rm_sampling_alias_build_float_i64(
                    [9_007_199_254_740_993].as_ptr(),
                    1,
                    scaled.as_mut_ptr(),
                    1,
                    threshold.as_mut_ptr(),
                    1,
                    alias.as_mut_ptr(),
                    1,
                    work.as_mut_ptr(),
                    1,
                    values.as_mut_ptr(),
                    1,
                    &raw mut total,
                    ptr::null_mut(),
                )
            },
            257
        );

        assert_eq!(
            (scaled, threshold, alias, power, total),
            ([77], [77], [77], 77, 77)
        );
    }
}

#[test]
fn scratch_nulls_fraction_rounding_and_f32_range() {
    let mut scaled = [77; 2];
    let mut scratch = [0.0; 2];
    let mut out = 77;
    let weights = [RmRatio { num: 1, den: 3 }, RmRatio { num: 2, den: 3 }];
    let mut expected = [0; 2];
    let mut expected_out = 0;
    let (mut threshold, mut alias, mut work) = ([77; 2], [77; 2], [77; 2]);
    let mut total = 77;
    // SAFETY: valid disjoint buffers are supplied; null pointers are deliberate boundary cases.
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_ratio(
                weights.as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                1,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        1 + 5 * 256
    );
    assert_eq!((scaled, out), ([77; 2], 77));
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_i64(
                [1, 3].as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                1,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        1 + 5 * 256
    );
    assert_eq!((scaled, out), ([77; 2], 77));
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_ratio(
                ptr::null(),
                2,
                scaled.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                2,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        4 + 256
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_ratio(
                weights.as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                1,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        1 + 11 * 256
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_i64(
                [1, 3].as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                1,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        1 + 11 * 256
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_i64(
                ptr::null(),
                2,
                scaled.as_mut_ptr(),
                2,
                threshold.as_mut_ptr(),
                2,
                alias.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                2,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        4 + 256
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_ratio(
                weights.as_ptr(),
                2,
                scaled.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                2,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float(
                [1.0 / 3.0, 2.0 / 3.0].as_ptr(),
                2,
                expected.as_mut_ptr(),
                2,
                &raw mut expected_out,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!((scaled, out), (expected, expected_out));
    let too_large = "1e39".parse::<f32>().unwrap();
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_weights_from_float_f32(
                [too_large].as_ptr(),
                1,
                scaled.as_mut_ptr(),
                1,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; nulls exercise documented checks.
        unsafe {
            rm_sampling_alias_build_float_f32(
                [too_large].as_ptr(),
                1,
                scaled.as_mut_ptr(),
                1,
                threshold.as_mut_ptr(),
                1,
                alias.as_mut_ptr(),
                1,
                work.as_mut_ptr(),
                1,
                &raw mut total,
                ptr::null_mut(),
            )
        },
        257
    );
}
