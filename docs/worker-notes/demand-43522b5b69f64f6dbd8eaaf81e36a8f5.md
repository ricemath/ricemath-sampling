This attempt addresses the 400-line author post-check budget.
I will inspect the existing Go implementation and reuse its shared replay helpers.
Only the six task Go files and this required worker note will change.
I will preserve sampler behavior and fixture coverage, then run focused tests and the project gate.
The baseline has 776 task lines. I am sharing Latin-hypercube code and retaining every fixture replay while trimming property ports under the packet fallback.
Focused tests exposed printf-style strings passed to the new assertion helper; diagnostics are corrected. Float design fixture dispatch is now shared; all fixture suites remain.
