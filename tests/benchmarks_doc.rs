//! The table format of docs/benchmarks.md: three measurements for each batch function and size.
#![cfg(test)]

#[test]
fn table_has_three_measurements_per_function() {
    let doc = include_str!("../docs/benchmarks.md");
    assert!(doc.contains("cargo bench --features simd --bench batch"));
    for name in ["uniform_open_batch", "stratified_batch"] {
        for n in ["64", "1000", "100000"] {
            let start = format!("| {name} | {n} | ");
            let row = doc.lines().find(|l| l.starts_with(&start));
            let cells: Vec<&str> = row.map_or_else(Vec::new, |r| r.split('|').collect());
            assert_eq!(cells.len(), 7, "row {name} {n}");
            for c in cells.iter().skip(3).take(3) {
                let v = c
                    .trim()
                    .strip_suffix(" ns")
                    .and_then(|x| x.parse::<f64>().ok());
                assert!(v.is_some_and(|x| x > 0.0), "cell {c:?} of {name} {n}");
            }
        }
    }
}

#[test]
fn readme_shows_the_feature_and_same_bits() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the single function, with or without the feature"));
}
