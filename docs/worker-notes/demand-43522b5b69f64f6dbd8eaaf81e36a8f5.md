This attempt addresses the 400-line author post-check budget.
I will inspect the existing Go implementation and reuse its shared replay helpers.
Only the six task Go files and this required worker note will change.
I will preserve sampler behavior and fixture coverage, then run focused tests and the project gate.
The baseline has 776 task lines. I am sharing Latin-hypercube code and retaining every fixture replay while trimming property ports under the packet fallback.
Focused tests exposed printf-style strings passed to the new assertion helper; diagnostics are corrected. Float design fixture dispatch is now shared; all fixture suites remain.
The packet-required values, grid, subset, and weighted fixture suites remain. Extra Algorithm L data-file replay is replaced with a small state/error test to meet 400 lines; property-test ports are omitted as allowed.
Shared fixture parsing required float-formatted integer arguments and two grid error rows; both are corrected. The six Go files are now below 400 lines.
Budget fallback omissions: strata_ranges_and_repeatability; centred_and_grid_properties; subset_support_and_frequencies; reservoir_frequencies_and_input_errors; weighted_frequency; zero_weight_draws_nothing; reservoir_unique_and_bounded; invalid_inputs_name_argument; expanded invalid_argument_names/invalid_arguments ports. Required fixture suites and Stratified errors.As coverage pass.
The gate passed Rust and C checks but staticcheck could not write its default cache; rerunning with cache environment variables pointing to /tmp, without changing configuration files.
Finished: 389 Go lines plus 11 worker-note lines, 400 total. Focused race tests pass; the full gate exits 0 with final line GATE GREEN using writable temporary lint caches.
