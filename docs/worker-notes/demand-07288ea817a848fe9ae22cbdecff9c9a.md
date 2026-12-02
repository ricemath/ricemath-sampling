Implement the Go float helpers, shared fixture replay helpers, and uniform API in the four assigned Go files.
Read the repository plan and Rust contracts before writing tests; preserve fixture tolerances and draw order.
Run the tests first without implementation, check replay perturbation detection, then run the declared gate.
The launcher owns commits; this note records validation and any remaining limitations.
Wrote uniform tests first and invoked the focused suite before implementation; now implementing exact operations and replay contracts from the Rust helpers.
The initial test run failed for missing APIs as intended. Implementation and replay helpers are written; focused race tests and strict Go lint are running. Reviewing line limits and helper coverage next.
Both float types replayed all 41 rows exactly; all 101 below and 18 shuffle fixture rows passed. Fixed a property-test source that legitimately exhausted rejection, and consolidated shared replay logic without changing tolerance formulas.
