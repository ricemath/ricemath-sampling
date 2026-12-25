with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Directional
  with SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);
   package Elem is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi        : constant Real := Real (Ada.Numerics.Pi);
   Max_Tries : constant := 10_000;

   function Wrap (W : Real) return Real;
   function Small (K : Real; R : in out U.Random_Source'Class) return Result;
   function Large (K : Real; R : in out U.Random_Source'Class) return Result;

   function Wrap (W : Real) return Real is
   begin
      if W > -Pi and then W <= Pi then
         return W;
      end if;
      declare
         Two_Pi : constant Real := 2.0 * Pi;
         T      : constant Real := Pi - W;
         Rem_T  : constant Real := T - Two_Pi * Ops.Floor (T / Two_Pi);
      begin
         return Pi - Rem_T;
      end;
   end Wrap;

   function Small (K : Real; R : in out U.Random_Source'Class) return Result is
      A, B, X : Real;
   begin
      for Try in 1 .. Max_Tries loop
         A := U.Uniform_Open (U.Next_U64 (R));
         B := U.Uniform_Open (U.Next_U64 (R));
         X := Pi * (2.0 * A - 1.0);
         if B < Ops.Exp (K * (Ops.Cos (X) - 1.0)) then
            return ((Kind => Ok), X);
         end if;
      end loop;
      return
        (No_Convergence_Error ("von_mises: uniform proposal did not accept"),
         0.0);
   end Small;

   function Large (K : Real; R : in out U.Random_Source'Class) return Result is
      Q             : constant Real := 0.25 / (K * K);
      R1            : constant Real := Ops.Sqrt (1.0 + Q);
      S_Minus       : constant Real := 0.5 / K + Q / (R1 + 1.0);
      Ratio         : constant Real := Ops.Sqrt (S_Minus / (S_Minus + 2.0));
      A, B, X, H, Y : Real;
   begin
      for Try in 1 .. Max_Tries loop
         A := U.Uniform_Open (U.Next_U64 (R));
         B := U.Uniform_Open (U.Next_U64 (R));
         X := 2.0 * Elem.Arctan (Ratio * Ops.Tan (Pi * (A - 0.5)));
         H := Ops.Sin (X * 0.5);
         Y := K * (S_Minus + 2.0 * H * H);
         if B < Y * Ops.Exp (1.0 - Y) then
            return ((Kind => Ok), X);
         end if;
      end loop;
      return
        (No_Convergence_Error
           ("von_mises: wrapped Cauchy proposal did not accept"),
         0.0);
   end Large;

   function Von_Mises
     (Location, Concentration : Real; R : in out U.Random_Source'Class)
      return Result is
   begin
      if not Ops.Is_Finite (Location) then
         return (Invalid ("location", "must be finite"), 0.0);
      end if;
      if not Ops.Is_Finite (Concentration)
        or else Concentration < 0.0
        or else Long_Float (Concentration) > Max_Concentration
      then
         return
           (Invalid
              ("concentration", "must be finite, at least 0 and at most 1e15"),
            0.0);
      end if;
      declare
         Draw : constant Result :=
           (if Long_Float (Concentration) < Small_Concentration
            then Small (Concentration, R)
            else Large (Concentration, R));
      begin
         if Draw.Err.Kind /= Ok then
            return Draw;
         end if;
         return ((Kind => Ok), Wrap (Location + Draw.Value));
      end;
   end Von_Mises;
end Ricemath_Sampling.Directional;
