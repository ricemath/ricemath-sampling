Implement the authorized C ABI crate with callback adapters and status codes.
Read the plan and provenance before implementation; preserve core algorithms and fixtures.
Write boundary and bit-replay tests first, then implement exports and run focused tests and the project gate.
Wrote the tests first and confirmed the base fails because the C package is absent; added the workspace package and initial adapter.
Resolved compile issues in const version construction and replay macros; checking focused replay tests and strict workspace lints.
Both float replay suites pass; refining lint-clean safety comments and keeping single-line draw declarations for the later header generator.
