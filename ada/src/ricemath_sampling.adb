package body Ricemath_Sampling
  with SPARK_Mode => On
is
   function From_F64 (C64 : Long_Float) return Real is
      pragma SPARK_Mode (Off);
   begin
      return Real (C64);
   end From_F64;

   function To_Text (S : String) return Text is
      R : Text;
   begin
      R.Length := S'Length;
      R.Data (1 .. S'Length) := S;
      return R;
   end To_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Why => To_Text (Reason));

   function No_Convergence_Error (Reason : String) return Error
   is (Kind => No_Convergence, Why => To_Text (Reason));

   function Display (E : Error) return String
   is (case E.Kind is
         when Ok             => "",
         when Invalid_Input  =>
           "invalid input " & Image (E.Name) & ": " & Image (E.Reason),
         when No_Value       => "no value: " & Image (E.Why),
         when No_Convergence => "no convergence: " & Image (E.Why));
end Ricemath_Sampling;
