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
