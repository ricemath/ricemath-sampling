//! Exit 0 when this processor has the named x86-64 level, 1 when it has not.
//! Usage: cpu <baseline|x86-64-v3|x86-64-v4>

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has(level: &str) -> bool {
    let v3 = is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe");
    let v4 = v3
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl");
    match level {
        "x86-64-v3" => v3,
        "x86-64-v4" => v4,
        _ => true,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has(level: &str) -> bool {
    level == "baseline"
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_else(|| "baseline".into());
    std::process::exit(if has(&level) { 0 } else { 1 });
}
