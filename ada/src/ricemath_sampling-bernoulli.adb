with Interfaces; use Interfaces;
with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Bernoulli
  with SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   M : constant Natural := Real'Machine_Mantissa;

   --  Exact for V below 2**M.
   function Exact (V : U64) return Real
   is (Real'Scaling (Real (Shift_Right (V, 32)), 32)
       + Real (V and 16#FFFF_FFFF#));

   function Failed (E : Error) return Count_Result
   is (E, 0);

   function Done (K : U64) return Count_Result
   is ((Kind => Ok), K);

   --  Exponential arrivals for a mean of at most 16; K events came before.
   function Arrivals
     (Mean : Real; K : U64; R : in out U.Random_Source'Class)
      return Count_Result;

   function Arrivals
     (Mean : Real; K : U64; R : in out U.Random_Source'Class)
      return Count_Result
   is
      Sum   : Real := 0.0;
      Count : U64 := K;
   begin
      if Mean <= 0.0 then
         return Done (Count);
      end if;
      for Round in 1 .. 1000 loop
         Sum := Sum - Ops.Ln (U.Uniform_Fine (R));
         if Sum > Mean then
            return Done (Count);
         end if;
         Count := Count + 1;
      end loop;
      return Failed (No_Convergence_Error ("Poisson round limit reached"));
   end Arrivals;

   function Poisson
     (Mean : Real; R : in out U.Random_Source'Class) return Count_Result
   is
      Limit : constant Real := Real'Scaling (1.0, M);
      Left  : Real := Mean;
      K, C  : U64 := 0;
      Ok_Fl : Boolean;
      Part  : Ops.U64;
      X     : G.Result;
      Tail  : Count_Result;
   begin
      if not Ops.Is_Finite (Mean) or else Mean < 0.0 or else Mean >= Limit then
         return
           Failed
             (Invalid ("mean", "must be finite, nonnegative and below 2^M"));
      end if;
      for Round in 1 .. 1000 loop
         if Left <= 16.0 then
            return Arrivals (Left, K, R);
         end if;
         --  Finite, positive, and below 2**M by the input check.
         Ops.Floor_To_U64 ((7.0 * Left) / 8.0, Part, Ok_Fl);
         C := (if Ok_Fl then U64 (Part) else 0);
         X := G.Gamma (Exact (C), 1.0, R);
         if X.Err.Kind /= Ok then
            return Failed (X.Err);
         end if;
         if X.Value < Left then
            K := K + C;
            Left := Left - X.Value;
         else
            Tail := Binomial (C - 1, Left / X.Value, R);
            if Tail.Err.Kind /= Ok then
               return Tail;
            end if;
            return Done (K + Tail.Value);
         end if;
      end loop;
      return Failed (No_Convergence_Error ("Poisson round limit reached"));
   end Poisson;

   --  The last trials of Binomial, at most 16.
   function Trials
     (Count : U64; P : Real; K : U64; R : in out U.Random_Source'Class)
      return Count_Result;

   function Trials
     (Count : U64; P : Real; K : U64; R : in out U.Random_Source'Class)
      return Count_Result
   is
      Hits : U64 := K;
      T    : Trial_Result;
   begin
      for I in 1 .. Count loop
         T := Bernoulli (P, R);
         if T.Err.Kind /= Ok then
            return Failed (T.Err);
         end if;
         Hits := Hits + (if T.Value then 1 else 0);
      end loop;
      return Done (Hits);
   end Trials;

   function Binomial
     (N_Trials : U64; P : Real; R : in out U.Random_Source'Class)
      return Count_Result
   is
      Left : U64 := N_Trials;
      Prob : Real := P;
      K    : U64 := 0;
      A, B : U64;
      X    : G.Result;
   begin
      if N_Trials >= Shift_Left (U64 (1), M) then
         return Failed (Invalid ("n", "must be below 2^MANTISSA_DIGITS"));
      end if;
      if not Ops.Is_Finite (P) or else P < 0.0 or else P > 1.0 then
         return Failed (Invalid ("p", "must be finite and in [0, 1]"));
      end if;
      loop
         if Prob <= 0.0 or else Left = 0 then
            return Done (K);
         end if;
         if Prob >= 1.0 then
            return Done (K + Left);
         end if;
         exit when Left <= 16;
         A := Left / 2 + 1;
         B := Left + 1 - A;
         X := G.Beta (Exact (A), Exact (B), R);
         if X.Err.Kind /= Ok then
            return Failed (X.Err);
         end if;
         if X.Value >= Prob then
            Left := A - 1;
            Prob := Prob / X.Value;
         else
            K := K + A;
            Left := B - 1;
            Prob := (Prob - X.Value) / (1.0 - X.Value);
         end if;
      end loop;
      return Trials (Left, Prob, K, R);
   end Binomial;

   --  The 64 digits of Sig * 2**(-Frac_Bits) from place 64 * Index.
   function Probability_Word
     (Sig : U64; Frac_Bits, Index : Natural) return U64;

   function Probability_Word (Sig : U64; Frac_Bits, Index : Natural) return U64
   is
      Covered : constant Natural := (Index + 1) * 64;
      Left    : constant Boolean := Covered >= Frac_Bits;
      Places  : constant Natural := abs (Covered - Frac_Bits);
   begin
      if Places >= 64 then
         return 0;
      end if;
      return
        (if Left then Shift_Left (Sig, Places) else Shift_Right (Sig, Places));
   end Probability_Word;

   function Bernoulli
     (P : Real; R : in out U.Random_Source'Class) return Trial_Result
   is
      Sig       : Ops.U64;
      Exp       : Integer;
      Frac_Bits : Natural;
      Index     : Natural := 0;
      Word, Own : U64;
   begin
      if not Ops.Is_Finite (P) or else P < 0.0 or else P > 1.0 then
         return (Invalid ("p", "must be finite and in [0, 1]"), False);
      end if;
      if P >= 1.0 then
         return ((Kind => Ok), True);
      end if;
      if P <= 0.0 then
         return ((Kind => Ok), False);
      end if;
      Ops.Decompose (P, Sig, Exp);
      Frac_Bits := -Exp;  --  Exp < 0 because 0 < P < 1
      loop
         Word := U.Next_U64 (R);
         Own := Probability_Word (U64 (Sig), Frac_Bits, Index);
         if Word /= Own then
            return ((Kind => Ok), Word < Own);
         end if;
         if (Index + 1) * 64 >= Frac_Bits then
            return ((Kind => Ok), False);
         end if;
         Index := Index + 1;
      end loop;
   end Bernoulli;

   function Bernoulli_Ratio
     (Numerator, Denominator : U64; R : in out U.Random_Source'Class)
      return Trial_Result is
   begin
      if Denominator = 0 then
         return (Invalid ("denominator", "must be at least 1"), False);
      end if;
      if Numerator > Denominator then
         return
           (Invalid ("numerator", "must be at most the denominator"), False);
      end if;
      declare
         Below : constant U.Integer_Result := U.Uniform_Below (Denominator, R);
      begin
         if Below.Err.Kind /= Ok then
            return (Below.Err, False);
         end if;
         return ((Kind => Ok), Below.Value < Numerator);
      end;
   end Bernoulli_Ratio;

   function Geometric
     (P : Real; R : in out U.Random_Source'Class) return Count_Result
   is
      Uni, Failures : Real;
      Value         : Ops.U64;
      Fits          : Boolean;
   begin
      if not Ops.Is_Finite (P) or else P <= 0.0 or else P > 1.0 then
         return Failed (Invalid ("p", "must be finite and in (0, 1]"));
      end if;
      if P >= 1.0 then
         return Done (0);
      end if;
      Uni := U.Uniform_Fine (R);
      Failures := Ops.Ln (Uni) / Ops.Ln_1P (-P);
      --  A quotient above Real'Last is infinite and does not fit.
      Ops.Floor_To_U64 (Failures, Value, Fits);
      if not Fits then
         return
           Failed (No_Value_Error ("geometric: the value is not below 2^64"));
      end if;
      return Done (U64 (Value));
   end Geometric;

   function Hypergeometric
     (Population, Successes, Draws : U64; R : in out U.Random_Source'Class)
      return Count_Result
   is
      Count, Marked, Remaining, Hits : U64 := 0;
      T                              : Trial_Result;
   begin
      if Successes > Population then
         return Failed (Invalid ("successes", "must be at most population"));
      end if;
      if Draws > Population then
         return Failed (Invalid ("draws", "must be at most population"));
      end if;
      if Population >= 2**32 then
         return Failed (Invalid ("population", "must be below 2^32"));
      end if;
      Count := U64'Min (Draws, Population - Draws);
      Marked := U64'Min (Successes, Population - Successes);
      Remaining := Population;
      for Index in 1 .. Count loop
         exit when Marked = 0;
         if Marked = Remaining then
            Hits := Hits + (Count - (Index - 1));
            exit;
         end if;
         T := Bernoulli_Ratio (Marked, Remaining, R);
         if T.Err.Kind /= Ok then
            return Failed (T.Err);
         end if;
         if T.Value then
            Hits := Hits + 1;
            Marked := Marked - 1;
         end if;
         Remaining := Remaining - 1;
      end loop;
      if Successes > Population / 2 then
         Hits := Count - Hits;
      end if;
      return Done (if Draws > Population / 2 then Successes - Hits else Hits);
   end Hypergeometric;

   --  Compensated sum in index order.
   function Weight_Sum (Weights : G.Real_Array) return Real;

   function Weight_Sum (Weights : G.Real_Array) return Real is
      Sum, Correction, Adjusted, Updated : Real := 0.0;
   begin
      for W of Weights loop
         Adjusted := W - Correction;
         Updated := Sum + Adjusted;
         Correction := (Updated - Sum) - Adjusted;
         Sum := Updated;
      end loop;
      return Sum;
   end Weight_Sum;

   function Check_Multinomial
     (N_Trials : U64; Weights : G.Real_Array; Length : Natural) return Error;

   function Check_Multinomial
     (N_Trials : U64; Weights : G.Real_Array; Length : Natural) return Error
   is
      Total : Real;
   begin
      if N_Trials >= Shift_Left (U64 (1), M) then
         return Invalid ("n", "must be below 2^MANTISSA_DIGITS");
      end if;
      Total := Weight_Sum (Weights);
      if (for some W of Weights => not Ops.Is_Finite (W) or else W < 0.0)
        or else not Ops.Is_Finite (Total)
        or else Total <= 0.0
      then
         return
           Invalid
             ("weights",
              "need finite nonnegative weights and positive finite sum");
      end if;
      if Length /= Weights'Length then
         return Invalid ("out", "length must match weights");
      end if;
      return (Kind => Ok);
   end Check_Multinomial;

   procedure Multinomial
     (N_Trials   : U64;
      Weights    : G.Real_Array;
      Out_Counts : in out Count_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Left  : U64 := N_Trials;
      Count : U64;
      Part  : Count_Result;
   begin
      Err := Check_Multinomial (N_Trials, Weights, Out_Counts'Length);
      if Err.Kind /= Ok then
         return;
      end if;
      for Offset in 0 .. Weights'Length - 1 loop
         declare
            At_W   : constant Natural := Weights'First + Offset;
            Weight : constant Real := Weights (At_W);
            Share  : Real;
         begin
            if Offset = Weights'Length - 1 then
               Count := Left;
            elsif Left = 0 or else Weight <= 0.0 then
               Count := 0;
            else
               Share := Weight / Weight_Sum (Weights (At_W .. Weights'Last));
               --  As Rust min: a NaN share gives 1.
               Part :=
                 Binomial (Left, (if Share < 1.0 then Share else 1.0), R);
               if Part.Err.Kind /= Ok then
                  Err := Part.Err;
                  return;
               end if;
               Count := Part.Value;
            end if;
            Out_Counts (Out_Counts'First + Offset) := Count;
            Left := Left - Count;
         end;
      end loop;
   end Multinomial;
end Ricemath_Sampling.Bernoulli;
