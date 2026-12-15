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
        Failed
          (No_Convergence_Error ("standard_normal rejected every round"));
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
          (Mean + Standard_Deviation * Z.Value,
           "normal result is not finite");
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
            if Z.Err.Kind /= Ok
              or else (Z.Value >= Lo and then Z.Value <= Hi)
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
end Ricemath_Sampling.Normal;
