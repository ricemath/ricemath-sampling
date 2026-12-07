Plan: fix the gate failure mutant_docs_count_every_missed_mutant_with_a_reason (tests/sverif.rs).
Cause: count line of docs/mutants/5-float-bernoulli.md had extra text after "equivalent: 16" (parse fails),
and the equivalent table header third column was not one of the accepted names.
Fix: end the count line at the count, move the timeout sentence to its own line, rename header to "Reason".
Then run the sverif test and tools/gate.sh.
- edited the doc; running the sverif test next.
