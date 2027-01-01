# Which functions each language has

Each language folder offers the functions of the C header, with the name of that language. When a
function is not there, this page says why. A function that is only not written yet is not on this page:
it is in `tools/language_gaps.txt`, and `tools/check_language_functions.py` makes the check fail when
that function is written but still in the list.

| language | function | reason |
| --- | --- | --- |
| ada | shuffle_u64 | the name is Shuffle: the procedure in the Uniform package is generic, and the user makes it for Unsigned_64 |
| excel | shuffle_u64 | a spreadsheet cell holds a double, which cannot hold each 64-bit integer exactly |
| excel-xll | shuffle_u64 | a spreadsheet cell holds a double, which cannot hold each 64-bit integer exactly |
| excel-xll | version | the add-in shows its version in the add-in manager, so it has no function for it |
| wasm | alias_weights_from_float_ratio | the forms of this language come with its own task |
| wasm | alias_weights_from_float_i64 | the forms of this language come with its own task |
| wasm | alias_build_float_ratio | the forms of this language come with its own task |
| wasm | alias_build_float_i64 | the forms of this language come with its own task |
| go | alias_weights_from_float_ratio | the forms of this language come with its own task |
| go | alias_weights_from_float_i64 | the forms of this language come with its own task |
| go | alias_build_float_ratio | the forms of this language come with its own task |
| go | alias_build_float_i64 | the forms of this language come with its own task |
| ada | alias_weights_from_float_ratio | the forms of this language come with its own task |
| ada | alias_weights_from_float_i64 | the forms of this language come with its own task |
| ada | alias_build_float_ratio | the forms of this language come with its own task |
| ada | alias_build_float_i64 | the forms of this language come with its own task |
| r | alias_weights_from_float_ratio | the forms of this language come with its own task |
| r | alias_weights_from_float_i64 | the forms of this language come with its own task |
| r | alias_build_float_ratio | the forms of this language come with its own task |
| r | alias_build_float_i64 | the forms of this language come with its own task |
| java | alias_weights_from_float_ratio | the forms of this language come with its own task |
| java | alias_weights_from_float_i64 | the forms of this language come with its own task |
| java | alias_build_float_ratio | the forms of this language come with its own task |
| java | alias_build_float_i64 | the forms of this language come with its own task |
| csharp | alias_weights_from_float_ratio | the forms of this language come with its own task |
| csharp | alias_weights_from_float_i64 | the forms of this language come with its own task |
| csharp | alias_build_float_ratio | the forms of this language come with its own task |
| csharp | alias_build_float_i64 | the forms of this language come with its own task |
| fortran | alias_weights_from_float_ratio | the forms of this language come with its own task |
| fortran | alias_weights_from_float_i64 | the forms of this language come with its own task |
| fortran | alias_build_float_ratio | the forms of this language come with its own task |
| fortran | alias_build_float_i64 | the forms of this language come with its own task |
| cobol | alias_weights_from_float_ratio | the forms of this language come with its own task |
| cobol | alias_weights_from_float_i64 | the forms of this language come with its own task |
| cobol | alias_build_float_ratio | the forms of this language come with its own task |
| cobol | alias_build_float_i64 | the forms of this language come with its own task |
| perl | alias_weights_from_float_ratio | the forms of this language come with its own task |
| perl | alias_weights_from_float_i64 | the forms of this language come with its own task |
| perl | alias_build_float_ratio | the forms of this language come with its own task |
| perl | alias_build_float_i64 | the forms of this language come with its own task |
| matlab | alias_weights_from_float_ratio | the forms of this language come with its own task |
| matlab | alias_weights_from_float_i64 | the forms of this language come with its own task |
| matlab | alias_build_float_ratio | the forms of this language come with its own task |
| matlab | alias_build_float_i64 | the forms of this language come with its own task |
| excel | alias_weights_from_float_ratio | the forms of this language come with its own task |
| excel | alias_weights_from_float_i64 | the forms of this language come with its own task |
| excel | alias_build_float_ratio | the forms of this language come with its own task |
| excel | alias_build_float_i64 | the forms of this language come with its own task |
| excel-xll | alias_weights_from_float_ratio | the forms of this language come with its own task |
| excel-xll | alias_weights_from_float_i64 | the forms of this language come with its own task |
| excel-xll | alias_build_float_ratio | the forms of this language come with its own task |
| excel-xll | alias_build_float_i64 | the forms of this language come with its own task |
| python | alias_weights_from_float_ratio | the forms of this language come with its own task |
| python | alias_weights_from_float_i64 | the forms of this language come with its own task |
| python | alias_build_float_ratio | the forms of this language come with its own task |
| python | alias_build_float_i64 | the forms of this language come with its own task |
