with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Gamma
  with SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   function Failed (E : Error) return Result
   is (E, 0.0);

   function Positive (Value : Real; Name : String) return Error
   is (if Ops.Is_Finite (Value) and then Value > 0.0
       then (Kind => Ok)
       else Invalid (Name, "must be finite and positive"));

   function Finite (Value : Real; Why : String) return Result
   is (if Ops.Is_Finite (Value)
       then ((Kind => Ok), Value)
       else (No_Value_Error (Why), 0.0));

   --  True for zero and NaN, as the Rust partial_cmp test.
   function Sum_Is_Zero (Value : Real) return Boolean
   is (not (Value < 0.0 or else Value > 0.0));

   --  Marsaglia-Tsang for alpha of at least 1.
   function Marsaglia_Tsang
     (Alpha : Real; R : in out U.Random_Source'Class) return Result;

   --  Alpha below 1 uses the boost by U**(1/alpha).
   function Unit_Gamma
     (Alpha : Real; R : in out U.Random_Source'Class) return Result;

   function Marsaglia_Tsang
     (Alpha : Real; R : in out U.Random_Source'Class) return Result
   is
      D, C    : Real;
      Z, W, V : Real;
      Uni, Rh : Real;
      Zr      : Result;
   begin
      D := Alpha - 1.0 / 3.0;
      C := 1.0 / Ops.Sqrt (9.0 * D);
      for Round in 1 .. Round_Limit loop
         Zr := N.Standard_Normal (R);
         if Zr.Err.Kind /= Ok then
            return Zr;
         end if;
         Z := Zr.Value;
         W := 1.0 + C * Z;
         if W > 0.0 then
            V := (W * W) * W;
            Uni := U.Uniform_Fine (R);
            Rh := (((0.5 * Z) * Z + D) - D * V) + D * Ops.Ln (V);
            if Ops.Ln (Uni) < Rh then
               return ((Kind => Ok), D * V);
            end if;
         end if;
      end loop;
      return Failed (No_Convergence_Error ("gamma rejected every round"));
   end Marsaglia_Tsang;

   function Unit_Gamma
     (Alpha : Real; R : in out U.Random_Source'Class) return Result
   is
      G   : Result;
      Uni : Real;
   begin
      if not (Alpha < 1.0) then
         return Marsaglia_Tsang (Alpha, R);
      end if;
      G := Marsaglia_Tsang (Alpha + 1.0, R);
      if G.Err.Kind /= Ok then
         return G;
      end if;
      Uni := Ops.Ln (U.Uniform_Fine (R));
      return ((Kind => Ok), G.Value * Ops.Exp (Uni / Alpha));
   end Unit_Gamma;

   function Gamma
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      E1 : constant Error := Positive (Shape, "shape");
      E2 : constant Error := Positive (Scale, "scale");
      G  : Result;
   begin
      if E1.Kind /= Ok then
         return Failed (E1);
      elsif E2.Kind /= Ok then
         return Failed (E2);
      end if;
      G := Unit_Gamma (Shape, R);
      if G.Err.Kind /= Ok then
         return G;
      end if;
      return Finite (Scale * G.Value, "gamma result is not finite");
   end Gamma;

   function Beta (A, B : Real; R : in out U.Random_Source'Class) return Result
   is
      E1   : constant Error := Positive (A, "a");
      E2   : constant Error := Positive (B, "b");
      X, Y : Result;
      Sum  : Real;
   begin
      if E1.Kind /= Ok then
         return Failed (E1);
      elsif E2.Kind /= Ok then
         return Failed (E2);
      end if;
      X := Unit_Gamma (A, R);
      if X.Err.Kind /= Ok then
         return X;
      end if;
      Y := Unit_Gamma (B, R);
      if Y.Err.Kind /= Ok then
         return Y;
      end if;
      Sum := X.Value + Y.Value;
      if Sum_Is_Zero (Sum) then
         return Failed (No_Value_Error ("beta sum is zero"));
      end if;
      return Finite (X.Value / Sum, "beta result is not finite");
   end Beta;

   function Chi_Squared
     (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class)
      return Result
   is
      E : constant Error :=
        Positive (Degrees_Of_Freedom, "degrees_of_freedom");
      G : Result;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      G := Unit_Gamma (0.5 * Degrees_Of_Freedom, R);
      if G.Err.Kind /= Ok then
         return G;
      end if;
      return Finite (2.0 * G.Value, "chi_squared result is not finite");
   end Chi_Squared;

   function Student_T
     (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class)
      return Result
   is
      E    : constant Error :=
        Positive (Degrees_Of_Freedom, "degrees_of_freedom");
      Z, G : Result;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      Z := N.Standard_Normal (R);
      if Z.Err.Kind /= Ok then
         return Z;
      end if;
      G := Unit_Gamma (0.5 * Degrees_Of_Freedom, R);
      if G.Err.Kind /= Ok then
         return G;
      end if;
      return
        Finite
          (Z.Value / Ops.Sqrt (2.0 * G.Value / Degrees_Of_Freedom),
           "student_t result is not finite");
   end Student_T;

   function Fisher_F
     (D1, D2 : Real; R : in out U.Random_Source'Class) return Result
   is
      E1   : constant Error := Positive (D1, "d1");
      E2   : constant Error := Positive (D2, "d2");
      X, Y : Result;
   begin
      if E1.Kind /= Ok then
         return Failed (E1);
      elsif E2.Kind /= Ok then
         return Failed (E2);
      end if;
      X := Chi_Squared (D1, R);
      if X.Err.Kind /= Ok then
         return X;
      end if;
      Y := Chi_Squared (D2, R);
      if Y.Err.Kind /= Ok then
         return Y;
      end if;
      return
        Finite
          ((X.Value / D1) / (Y.Value / D2), "fisher_f result is not finite");
   end Fisher_F;

   procedure Dirichlet
     (Alpha      : Real_Array;
      Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Sum : Real := 0.0;
      G   : Result;
   begin
      Out_Values := [others => 0.0];
      Err := (Kind => Ok);
      if Alpha'Length = 0 then
         Err := Invalid ("alpha", "must not be empty");
         return;
      end if;
      for A of Alpha loop
         Err := Positive (A, "alpha");
         if Err.Kind /= Ok then
            return;
         end if;
      end loop;
      if Out_Values'Length /= Alpha'Length then
         Err := Invalid ("out", "must have the length of alpha");
         return;
      end if;
      for I in Alpha'Range loop
         G := Gamma (Alpha (I), 1.0, R);
         if G.Err.Kind /= Ok then
            Err := G.Err;
            return;
         end if;
         Out_Values (Out_Values'First + (I - Alpha'First)) := G.Value;
         Sum := Sum + G.Value;
      end loop;
      if Sum_Is_Zero (Sum) or else not Ops.Is_Finite (Sum) then
         Err := No_Value_Error ("dirichlet sum is zero or not finite");
         return;
      end if;
      for V of Out_Values loop
         V := V / Sum;
      end loop;
   end Dirichlet;
end Ricemath_Sampling.Gamma;
