with Interfaces; use Interfaces;
with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Subset
  with SPARK_Mode => Off  --  Skip weights use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   --  The value of K in Long_Float, as the Rust exact_from_u64 for f64.
   function Exact (V : U64) return Long_Float
   is (Long_Float (Shift_Right (V, 32))
       * 4294967296.0
       + Long_Float (V and 16#FFFF_FFFF#));

   --  Position of T in the sorted prefix of M values from Base; Found tells
   --  whether it is there, else Pos is the place to insert it.
   procedure Search
     (Items : U64_Array;
      Base  : Natural;
      M     : Natural;
      T     : U64;
      Found : out Boolean;
      Pos   : out Natural);

   procedure Search
     (Items : U64_Array;
      Base  : Natural;
      M     : Natural;
      T     : U64;
      Found : out Boolean;
      Pos   : out Natural)
   is
      Low  : Natural := 0;
      High : Natural := M;
      Mid  : Natural;
   begin
      Found := False;
      while Low < High loop
         Mid := Low + (High - Low) / 2;
         if Items (Base + Mid) = T then
            Found := True;
            Pos := Mid;
            return;
         elsif Items (Base + Mid) < T then
            Low := Mid + 1;
         else
            High := Mid;
         end if;
      end loop;
      Pos := Low;
   end Search;

   procedure Choose_Sorted
     (Population : U64;
      Out_Values : in out U64_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      K     : constant U64 := U64 (Out_Values'Length);
      Base  : constant Natural := Out_Values'First;
      M     : Natural := 0;
      J     : U64;
      Draw  : U.Integer_Result;
      V     : U64;
      Found : Boolean;
      Pos   : Natural;
   begin
      if K > Population then
         Err := Invalid ("out", "length must not exceed n");
         return;
      end if;
      J := Population - K;
      while J < Population loop
         Draw := U.Uniform_Below (J + 1, R);
         if Draw.Err.Kind /= Ok then
            Err := Draw.Err;
            return;
         end if;
         Search (Out_Values, Base, M, Draw.Value, Found, Pos);
         V := (if Found then J else Draw.Value);
         if Found then
            Search (Out_Values, Base, M, V, Found, Pos);
         end if;
         for I in reverse Pos + 1 .. M loop
            Out_Values (Base + I) := Out_Values (Base + I - 1);
         end loop;
         Out_Values (Base + Pos) := V;
         M := M + 1;
         J := J + 1;
      end loop;
      Err := (Kind => Ok);
   end Choose_Sorted;

   procedure Reservoir_Offer
     (Items : in out U64_Array;
      Seen  : in out U64;
      Item  : U64;
      R     : in out U.Random_Source'Class;
      Err   : out Error)
   is
      K    : constant U64 := U64 (Items'Length);
      Draw : U.Integer_Result;
   begin
      if Items'Length = 0 then
         Err := Invalid ("items", "must not be empty");
         return;
      end if;
      if Seen = U64'Last then
         Err := Invalid ("seen", "must be below u64::MAX");
         return;
      end if;
      if Seen < K then
         Items (Items'First + Natural (Seen)) := Item;
      else
         Draw := U.Uniform_Below (Seen + 1, R);
         if Draw.Err.Kind /= Ok then
            Err := Draw.Err;
            return;
         end if;
         if Draw.Value < K then
            Items (Items'First + Natural (Draw.Value)) := Item;
         end if;
      end if;
      Seen := Seen + 1;
      Err := (Kind => Ok);
   end Reservoir_Offer;

   function Reservoir_Skip_Start
     (K : U64; R : in out U.Random_Source'Class) return Weight_Result is
   begin
      if K = 0 then
         return (Invalid ("k", "must be positive"), 0.0);
      end if;
      return
        ((Kind => Ok),
         Ops.Exp (Ops.Ln (U.Uniform_Fine (R)) / Real (Exact (K))));
   end Reservoir_Skip_Start;

   procedure Reservoir_Skip_Next
     (K    : U64;
      W    : in out Real;
      R    : in out U.Random_Source'Class;
      Skip : out U64;
      Slot : out U64;
      Err  : out Error)
   is
      Geo  : B.Count_Result;
      Draw : U.Integer_Result;
   begin
      Skip := 0;
      Slot := 0;
      if K = 0 then
         Err := Invalid ("k", "must be positive");
         return;
      end if;
      if not Ops.Is_Finite (W) or else W <= 0.0 or else W >= 1.0 then
         Err := Invalid ("w", "must be finite and in (0, 1)");
         return;
      end if;
      Geo := B.Geometric (W, R);
      if Geo.Err.Kind /= Ok then
         Err := Geo.Err;
         return;
      end if;
      Draw := U.Uniform_Below (K, R);
      if Draw.Err.Kind /= Ok then
         Err := Draw.Err;
         return;
      end if;
      W := W * Ops.Exp (Ops.Ln (U.Uniform_Fine (R)) / Real (Exact (K)));
      Skip := Geo.Value;
      Slot := Draw.Value;
      Err := (Kind => Ok);
   end Reservoir_Skip_Next;
end Ricemath_Sampling.Subset;
