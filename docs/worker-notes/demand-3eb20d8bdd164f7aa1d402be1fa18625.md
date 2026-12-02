I will inspect the retained alias spec/data findings and the reported Ruff post-check.
I will make the smallest scoped changes in the alias row files, preserving the planned APIs and validation routes.
I will run the focused alias float test and project gate, then record results.
The initial spec findings were already resolved: check_specs.py reports 15 specs and 37 functions consistent.
Replaced adjacent row appends with rows.extend((..., ...)) to satisfy refurb FURB113.
Focused alias_float tests pass (4/4); tools/gate.sh passes through all Rust/docs/no_std checks and ends GATE GREEN.
Final check: only tools/oracle/gen_alias_float.py is modified; the retained spec and fixture are present and valid.
