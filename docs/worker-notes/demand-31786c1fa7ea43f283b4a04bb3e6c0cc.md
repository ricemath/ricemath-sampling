Plan: port src/normal.rs public fns to ada/ricemath_sampling-normal.{ads,adb} with tests; follow alias/inversion style.
Wrote ada/tools/gen_tables.sh (makes the ziggurat table from src/tables.rs). Running it was not approved, so the table, the normal package and tests are not written. Next: run the script, then port standard_normal, normal, normal_tail.
