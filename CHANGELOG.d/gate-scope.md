# Gate: a review runs only the steps of the languages it changed

- `tools/gate.sh` with `SKYBUILD_REVIEW_BASE` runs the steps of the changed languages first (`tools/gate_scope.py`); a failure runs the whole gate. The merge gate is unchanged.
