Plan: replace the on: line in .github/workflows/ci.yml with the given text, check tests/tools reading the old line, add CHANGELOG line under Unreleased.
Edited ci.yml on: block, test assertion in gate-prerequisites.mjs, CHANGELOG line. Next: run node test.
Node test: 94/94 pass. Committing; whole gate not run (factory runs it).
