--  Ricemath_Sampling: version, error values and the shared constants.
--  The error texts equal the Display texts of src/error.rs.

package Ricemath_Sampling
  with SPARK_Mode => On
is
   --  Rust builds a constant from an f64; here it is Real (C64).
   generic
      type Real is digits <>;
   function From_F64 (C64 : Long_Float) return Real
   with SPARK_Mode => Off;  --  float arithmetic

   Version : constant String := "0.1.1";

   Max_Text : constant := 64;

   --  A short text of fixed capacity.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   type Status_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);

   --  An error is a value. Ok carries no field.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value | No_Convergence =>
            Why : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text. An Ok value gives the empty string.
   function Display (E : Error) return String
   with Post => Display'Result'Length <= 2 * Max_Text + 16;

   --  Rust: normal::ROUND_LIMIT, uniform::BELOW_ROUND_LIMIT,
   --  tables::ZIGGURAT_LAYERS.
   Round_Limit       : constant := 1000;
   Below_Round_Limit : constant := 64;
   Ziggurat_Layers   : constant := 256;
end Ricemath_Sampling;
