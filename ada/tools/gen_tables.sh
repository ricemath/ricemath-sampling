#!/bin/sh
# Writes ada/src/ricemath_sampling-tables.ads from the generated src/tables.rs.
# No value is typed by hand. Run from the repository root, then gnatformat.
out=ada/src/ricemath_sampling-tables.ads
emit() {
  awk -v name="$1" '
    $0 ~ ("pub const " name ":") { on = 1; next }
    on && /^\];/ { on = 0 }
    on { gsub(/[ ,]/, ""); sub(/^0x/, "16#"); print "      " $0 "#," }
  ' src/tables.rs | sed '$ s/,$//'
}
(
  echo "--  The ziggurat table of src/tables.rs as f64 bits, copied by gen_tables.sh."
  echo "with Interfaces;"
  echo
  echo "package Ricemath_Sampling.Tables"
  echo "  with SPARK_Mode => On"
  echo "is"
  echo "   type Bits_Array is array (0 .. Ziggurat_Layers) of Interfaces.Unsigned_64;"
  echo "   X : constant Bits_Array :="
  echo "     ["
  emit ZIGGURAT_X
  echo "     ];"
  echo "   F : constant Bits_Array :="
  echo "     ["
  emit ZIGGURAT_F
  echo "     ];"
  echo "end Ricemath_Sampling.Tables;"
) > "$out"
