# Worker notes: SAMPLING-VON-MISES-RS
- Plan: most von_mises code already in branch (src/directional.rs, tests/directional.rs, spec, oracle). Verify tests, check MANIFEST/check_fixtures hint, fix gaps, run gate.
- fixture moved to tests/fixtures, MANIFEST+check_fixtures done, spec fixed; next: cargo test directional, gate
- checkers green; running cargo test directional
- removed root re-export pub use directional::von_mises (check_pages demanded language pages, forbidden); module path only
