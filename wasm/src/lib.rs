//! Numbered WebAssembly calls.
#[cfg(test)]
mod tests {
    #[test]
    fn bad_call_clears_result() {
        let mut out = vec![1.0];
        assert!(super::call::<f64>(u32::MAX, &[], &mut out).is_err());
        assert!(out.is_empty());
    }
}
