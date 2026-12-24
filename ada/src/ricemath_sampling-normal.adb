with Ada.Numerics;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Sampling.Float_Ops;
with Ricemath_Sampling.Tables;

package body Ricemath_Sampling.Normal
  with SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   use Interfaces;
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   function To_F64 is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   function Table_At (Table : Tables.Bits_Array; Index : Natural) return Real
   is (if Index in Table'Range then Real (To_F64 (Table (Index))) else 0.0);

   function Layer_Uniform (Word : Unsigned_64) return Real
   is (Real'Scaling
         (Real (Shift_Right (Word, 64 - Real'Machine_Mantissa)),
          -Real'Machine_Mantissa));

   function With_Sign (X : Real; Negative : Boolean) return Real
   is (if Negative then -X else X);

   function Failed (E : Error) return Result
   is (E, 0.0);

   function Check_A (A : Real) return Error
   is (if not Ops.Is_Finite (A)
       then Invalid ("a", "must be finite")
       elsif A < 0.0
       then Invalid ("a", "must be at least 0")
       elsif A > Ops.Scale_Pow2 (1.0, 32)
       then Invalid ("a", "must be at most 2^32")
       else (Kind => Ok));

   function Check_Normal (Mean, Sd : Real) return Error
   is (if not Ops.Is_Finite (Mean)
       then Invalid ("mean", "must be finite")
       elsif not Ops.Is_Finite (Sd)
       then Invalid ("standard_deviation", "must be finite")
       elsif Sd < 0.0
       then Invalid ("standard_deviation", "must be at least 0")
       else (Kind => Ok));

   function Check_Interval (Lower, Upper : Real) return Error
   is (if Ops.Is_NaN (Lower)
       then Invalid ("lower", "must not be NaN")
       elsif Ops.Is_NaN (Upper)
       then Invalid ("upper", "must not be NaN")
       elsif Lower >= Upper
       then Invalid ("upper", "must be above lower")
       else (Kind => Ok));

   function Finite (Value : Real; Why : String) return Result
   is (if Ops.Is_Finite (Value)
       then ((Kind => Ok), Value)
       else (No_Value_Error (Why), 0.0));

   function Normal_Tail
     (A : Real; R : in out U.Random_Source'Class) return Result
   is
      Check         : constant Error := Check_A (A);
      Lam           : constant Real :=
        (if Check.Kind = Ok then (A + Ops.Sqrt (A * A + 4.0)) * 0.5 else 0.0);
      E, T, X, V, D : Real;
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      for Round in 1 .. Round_Limit loop
         E := -Ops.Ln (U.Uniform_Fine (R));
         T := E / Lam;
         X := A + T;
         V := U.Uniform_Fine (R);
         D := X - Lam;
         if Ops.Ln (V) <= -(0.5 * D) * D then
            return ((Kind => Ok), X);
         end if;
      end loop;
      return
        Failed (No_Convergence_Error ("normal_tail rejected every round"));
   end Normal_Tail;

   function Standard_Normal (R : in out U.Random_Source'Class) return Result is
      Word               : Unsigned_64;
      Index, Above       : Natural;
      Negative           : Boolean;
      X, U2, Left, Right : Real;
      Y                  : Real;
      Tail               : Result;
   begin
      for Round in 1 .. Round_Limit loop
         Word := U.Next_U64 (R);
         Index := Natural (Word and 16#FF#);
         Negative := (Shift_Right (Word, 8) and 1) = 1;
         Above := Index + 1;
         X := Layer_Uniform (Word) * Table_At (Tables.X, Index);
         if X < Table_At (Tables.X, Above) then
            return ((Kind => Ok), With_Sign (X, Negative));
         end if;
         if Index = 0 then
            Tail := Normal_Tail (Table_At (Tables.X, 1), R);
            if Tail.Err.Kind /= Ok then
               return Tail;
            end if;
            return ((Kind => Ok), With_Sign (Tail.Value, Negative));
         end if;
         U2 := U.Uniform_Open (U.Next_U64 (R));
         Left := Table_At (Tables.F, Index);
         Right := Table_At (Tables.F, Above);
         Y := Left + U2 * (Right - Left);
         if Y < Ops.Exp (-(0.5 * X) * X) then
            return ((Kind => Ok), With_Sign (X, Negative));
         end if;
      end loop;
      return
        Failed (No_Convergence_Error ("standard_normal rejected every round"));
   end Standard_Normal;

   function Normal
     (Mean, Standard_Deviation : Real; R : in out U.Random_Source'Class)
      return Result
   is
      Check : constant Error := Check_Normal (Mean, Standard_Deviation);
      Z     : Result;
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      Z := Standard_Normal (R);
      if Z.Err.Kind /= Ok then
         return Z;
      end if;
      return
        Finite
          (Mean + Standard_Deviation * Z.Value, "normal result is not finite");
   end Normal;

   function Uniform_Proposal
     (Lo, Hi : Real; Shifted : Boolean; R : in out U.Random_Source'Class)
      return Result;

   function Truncated_Core
     (Lo, Hi : Real; R : in out U.Random_Source'Class) return Result;

   --  Uniform proposal on [Lo, Hi]; the log ratio is (Lo2 - z*z)/2 when
   --  Shifted, else -z*z/2.
   function Uniform_Proposal
     (Lo, Hi : Real; Shifted : Boolean; R : in out U.Random_Source'Class)
      return Result
   is
      Width    : constant Real := Hi - Lo;
      Lo2      : constant Real := Lo * Lo;
      Z, Ratio : Real;
   begin
      for Round in 1 .. Round_Limit loop
         Z := Ops.Min (Lo + Width * U.Uniform_Open (U.Next_U64 (R)), Hi);
         Ratio := (if Shifted then (Lo2 - Z * Z) * 0.5 else -(0.5 * Z) * Z);
         if Ops.Ln (U.Uniform_Fine (R)) <= Ratio then
            return ((Kind => Ok), Z);
         end if;
      end loop;
      return
        Failed
          (No_Convergence_Error ("normal_truncated rejected every round"));
   end Uniform_Proposal;

   function Truncated_Core
     (Lo, Hi : Real; R : in out U.Random_Source'Class) return Result
   is
      Width : constant Real := Hi - Lo;
      Z     : Result;
   begin
      if Lo >= 0.0 then
         if Width <= 1.0 / Ops.Max (Lo, 1.0) then
            return Uniform_Proposal (Lo, Hi, True, R);
         end if;
         for Round in 1 .. Round_Limit loop
            Z := Normal_Tail (Lo, R);
            if Z.Err.Kind /= Ok or else Z.Value <= Hi then
               return Z;
            end if;
         end loop;
      elsif Width >= Ops.Sqrt (2.0 * Real (Ada.Numerics.Pi)) then
         for Round in 1 .. Round_Limit loop
            Z := Standard_Normal (R);
            if Z.Err.Kind /= Ok or else (Z.Value >= Lo and then Z.Value <= Hi)
            then
               return Z;
            end if;
         end loop;
      else
         return Uniform_Proposal (Lo, Hi, False, R);
      end if;
      return
        Failed
          (No_Convergence_Error ("normal_truncated rejected every round"));
   end Truncated_Core;

   function Normal_Truncated
     (Lower, Upper : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : constant Error := Check_Interval (Lower, Upper);
      Z     : Result;
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Upper <= 0.0 then
         Z := Truncated_Core (-Upper, -Lower, R);
         return (Z.Err, -Z.Value);
      end if;
      return Truncated_Core (Lower, Upper, R);
   end Normal_Truncated;

   function Normal_Between
     (Mean, Std_Dev, Lower, Upper : Real; R : in out U.Random_Source'Class)
      return Result
   is
      Z : Result;
   begin
      if not Ops.Is_Finite (Mean) then
         return Failed (Invalid ("mean", "must be finite"));
      end if;
      if not (Ops.Is_Finite (Std_Dev) and then Std_Dev > 0.0) then
         return Failed (Invalid ("std_dev", "must be finite and above 0"));
      end if;
      Z :=
        Normal_Truncated
          ((Lower - Mean) / Std_Dev, (Upper - Mean) / Std_Dev, R);
      if Z.Err.Kind /= Ok then
         return Z;
      end if;
      return
        Finite
          (Ops.Min (Ops.Max (Mean + Std_Dev * Z.Value, Lower), Upper),
           "normal_between result is not finite");
   end Normal_Between;

   procedure Cholesky_Lower
     (Covariance : Real_Array;
      N          : Natural;
      Lower      : out Real_Array;
      Err        : out Error)
   is
      NN : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (N);
      C0 : constant Integer := Covariance'First;
      L0 : constant Integer := Lower'First;
      S  : Real;
   begin
      Lower := [others => 0.0];
      Err := (Kind => Ok);
      if N = 0 then
         Err := Invalid ("n", "must be at least 1");
         return;
      end if;
      if Long_Long_Integer (Covariance'Length) /= NN then
         Err := Invalid ("covariance", "must have n * n entries");
         return;
      end if;
      if Long_Long_Integer (Lower'Length) /= NN then
         Err := Invalid ("lower", "must have n * n entries");
         return;
      end if;
      for V of Covariance loop
         if not Ops.Is_Finite (V) then
            Err := Invalid ("covariance", "must be finite");
            return;
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. I - 1 loop
            if Covariance (C0 + I * N + J) /= Covariance (C0 + J * N + I) then
               Err := Invalid ("covariance", "must be exactly symmetric");
               return;
            end if;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. I loop
            S := Covariance (C0 + I * N + J);
            for K in 0 .. J - 1 loop
               S := S - Lower (L0 + I * N + K) * Lower (L0 + J * N + K);
            end loop;
            if I = J then
               if not (S > 0.0 and then Ops.Is_Finite (S)) then
                  Err := Invalid ("covariance", "must be positive definite");
                  return;
               end if;
               Lower (L0 + I * N + I) := Ops.Sqrt (S);
            else
               Lower (L0 + I * N + J) := S / Lower (L0 + J * N + J);
            end if;
         end loop;
      end loop;
   end Cholesky_Lower;

   procedure Multivariate_Normal
     (Mean       : Real_Array;
      Lower      : Real_Array;
      Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      N  : constant Natural := Mean'Length;
      M0 : constant Integer := Mean'First;
      L0 : constant Integer := Lower'First;
      O0 : constant Integer := Out_Values'First;
      Z  : Result;
      Y  : Real;
      Ok_Lower : Boolean := Long_Long_Integer (Lower'Length)
        = Long_Long_Integer (N) * Long_Long_Integer (N);
   begin
      Out_Values := [others => 0.0];
      Err := (Kind => Ok);
      if N = 0 then
         Err := Invalid ("mean", "must be not empty and finite");
         return;
      end if;
      for V of Mean loop
         if not Ops.Is_Finite (V) then
            Err := Invalid ("mean", "must be not empty and finite");
            return;
         end if;
      end loop;
      if Ok_Lower then
         for V of Lower loop
            if not Ops.Is_Finite (V) then
               Ok_Lower := False;
            end if;
         end loop;
      end if;
      if Ok_Lower then
         for I in 0 .. N - 1 loop
            if not (Lower (L0 + I * N + I) > 0.0) then
               Ok_Lower := False;
            end if;
         end loop;
      end if;
      if not Ok_Lower then
         Err :=
           Invalid ("lower", "must be n * n finite, diagonal above 0");
         return;
      end if;
      if Out_Values'Length /= N then
         Err := Invalid ("out", "must have the length of mean");
         return;
      end if;
      for I in 0 .. N - 1 loop
         Z := Standard_Normal (R);
         if Z.Err.Kind /= Ok then
            Err := Z.Err;
            return;
         end if;
         Out_Values (O0 + I) := Z.Value;
      end loop;
      for I in reverse 0 .. N - 1 loop
         Y := 0.0;
         for J in 0 .. I loop
            Y := Y + Lower (L0 + I * N + J) * Out_Values (O0 + J);
         end loop;
         Y := Mean (M0 + I) + Y;
         if not Ops.Is_Finite (Y) then
            Err := No_Value_Error ("multivariate_normal result not finite");
            return;
         end if;
         Out_Values (O0 + I) := Y;
      end loop;
   end Multivariate_Normal;

   procedure Unit_Sphere
     (Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Sum, Correction, T, Y, Radius : Real;
      Z                             : Result;
   begin
      Out_Values := [others => 0.0];
      Err := (Kind => Ok);
      if Out_Values'Length = 0
        or else Long_Long_Integer (Out_Values'Length) > 2**32 - 1
      then
         Err := Invalid ("out", "length must be from 1 through u32::MAX");
         return;
      end if;
      for Round in 1 .. Round_Limit loop
         Sum := 0.0;
         Correction := 0.0;
         for I in Out_Values'Range loop
            Z := Standard_Normal (R);
            if Z.Err.Kind /= Ok then
               Err := Z.Err;
               return;
            end if;
            Out_Values (I) := Z.Value;
            Y := Z.Value * Z.Value - Correction;
            T := Sum + Y;
            Correction := (T - Sum) - Y;
            Sum := T;
         end loop;
         Radius := Ops.Sqrt (Sum);
         if Radius > 0.0 then
            for V of Out_Values loop
               V := V / Radius;
            end loop;
            return;
         end if;
      end loop;
      Err := No_Convergence_Error ("unit_sphere drew only zero norms");
   end Unit_Sphere;

   procedure Unit_Ball
     (Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Radius : Real;
   begin
      Unit_Sphere (Out_Values, R, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Radius :=
        Ops.Exp
          (Ops.Ln (U.Uniform_Open (U.Next_U64 (R)))
           / Real (Out_Values'Length));
      for V of Out_Values loop
         V := V * Radius;
      end loop;
   end Unit_Ball;
end Ricemath_Sampling.Normal;
