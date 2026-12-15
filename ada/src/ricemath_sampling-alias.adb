with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Alias
  with SPARK_Mode => Off  --  Float weights use float arithmetic.
is
   use type U64;
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   use type Ops.U64;
   subtype Wide is Interfaces.Unsigned_128;
   use type Wide;
   Two_64 : constant Wide := 2**64;

   function Fail (E : Error) return Result;
   function Same_Length
     (N : Natural; Len : Natural; Name : String; What : String) return Error;
   procedure Split
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Work      : in out Index_Array;
      Total     : U64;
      Small     : out Natural;
      Large     : out Natural);
   procedure Pair
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array;
      Total     : U64;
      Small     : in out Natural;
      Large     : in out Natural);
   function Capped_Sum (Weights : Real_Array; Shift : Integer) return Wide;

   function Fail (E : Error) return Result
   is (E, 0);

   function Same_Length
     (N : Natural; Len : Natural; Name : String; What : String) return Error
   is (if Len = N
       then (Kind => Ok)
       else Invalid (Name, "length must equal the " & What));

   --  Small indices go up from work (0), large ones down from work (n-1).
   procedure Split
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Work      : in out Index_Array;
      Total     : U64;
      Small     : out Natural;
      Large     : out Natural)
   is
      N : constant Natural := Weights'Length;
      A : Wide;
   begin
      Small := 0;
      Large := 0;
      for I in 0 .. N - 1 loop
         A := Wide (Weights (I)) * Wide (N);
         if A < Wide (Total) then
            Work (Small) := U32 (I);
            Threshold (I) := U64 (A);
            Small := Small + 1;
         else
            Work (N - 1 - Large) := U32 (I);
            Large := Large + 1;
         end if;
      end loop;
   end Split;

   procedure Pair
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array;
      Total     : U64;
      Small     : in out Natural;
      Large     : in out Natural)
   is
      N        : constant Natural := Weights'Length;
      Rest     : Wide := 0;
      Has_Rest : Boolean := False;
      S, G     : Natural;
      Mass     : Wide;
   begin
      while Small > 0 and then Large > 0 loop
         Small := Small - 1;
         S := Natural (Work (Small));
         G := Natural (Work (N - Large));
         Mass := (if Has_Rest then Rest else Wide (Weights (G)) * Wide (N));
         Alias (S) := U32 (G);
         Mass := Mass - Wide (Total - Threshold (S));
         if Mass < Wide (Total) then
            Threshold (G) := U64 (Mass);
            Large := Large - 1;
            Work (Small) := U32 (G);
            Small := Small + 1;
            Has_Rest := False;
         else
            Rest := Mass;
            Has_Rest := True;
         end if;
      end loop;
   end Pair;

   function Alias_Build
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array) return Result
   is
      N            : constant Natural := Weights'Length;
      Total        : U64 := 0;
      Small, Large : Natural;
      Check        : Error := (Kind => Ok);
      Index        : Natural;
   begin
      if N = 0 then
         return Fail (Invalid ("weights", "must not be empty"));
      end if;
      for W of Weights loop
         if W > U64'Last - Total then
            return Fail (Invalid ("weights", "sum must be below 2^64"));
         end if;
         Total := Total + W;
      end loop;
      if Total = 0 then
         return Fail (Invalid ("weights", "sum must be at least 1"));
      end if;
      Check :=
        Same_Length (N, Threshold'Length, "threshold", "number of weights");
      if Check.Kind = Ok then
         Check := Same_Length (N, Alias'Length, "alias", "number of weights");
      end if;
      if Check.Kind = Ok then
         Check := Same_Length (N, Work'Length, "work", "number of weights");
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Split (Weights, Threshold, Work, Total, Small, Large);
      Pair (Weights, Threshold, Alias, Work, Total, Small, Large);
      for K in 0 .. Large + Small - 1 loop
         --  The large stack first, then the small one.
         Index :=
           Natural
             (if K < Large then Work (N - Large + K) else Work (K - Large));
         Threshold (Index) := Total;
         Alias (Index) := U32 (Index);
      end loop;
      return ((Kind => Ok), Total);
   end Alias_Build;

   function Alias_Sample
     (Threshold : Weight_Array;
      Alias     : Index_Array;
      Total     : U64;
      R         : in out U.Random_Source'Class) return Result
   is
      I, S   : U.Integer_Result;
      Choice : U32;
   begin
      if Threshold'Length = 0 then
         return Fail (Invalid ("threshold", "must not be empty"));
      elsif Alias'Length /= Threshold'Length then
         return
           Fail
             (Invalid
                ("alias", "length must equal the number of thresholds"));
      elsif Total = 0 then
         return Fail (Invalid ("total", "must be at least 1"));
      end if;
      I := U.Uniform_Below (U64 (Threshold'Length), R);
      if I.Err.Kind /= Ok then
         return Fail (I.Err);
      end if;
      S := U.Uniform_Below (Total, R);
      if S.Err.Kind /= Ok then
         return Fail (S.Err);
      elsif S.Value < Threshold (Natural (I.Value)) then
         return ((Kind => Ok), I.Value);
      end if;
      Choice := Alias (Natural (I.Value));
      if Natural (Choice) >= Threshold'Length then
         return
           Fail
             (Invalid ("alias", "must name an index below the table length"));
      end if;
      return ((Kind => Ok), U64 (Choice));
   end Alias_Sample;

   --  Sum of the floored weights at a shift, capped at 2**64.
   function Capped_Sum (Weights : Real_Array; Shift : Integer) return Wide is
      Sig   : Ops.U64;
      Exp   : Integer;
      Power : Integer;
      Sum   : Wide := 0;
      Term  : Wide;
   begin
      for W of Weights loop
         Ops.Decompose (W, Sig, Exp);
         Power := Exp + Shift;
         if Sig = 0 or else Power < 0 then
            Term := 0;
         elsif Power >= 128 then
            Term := Wide'Last;
         else
            Term := Interfaces.Shift_Left (Wide (Sig), Power);
         end if;
         Sum := (if Term > Wide'Last - Sum then Wide'Last else Sum + Term);
         exit when Sum >= Two_64;
      end loop;
      return Sum;
   end Capped_Sum;

   function Alias_Weights_From_Float
     (Weights : Real_Array; Scaled : in out Weight_Array) return Result
   is
      Shift : Integer := -2200;
      Lost  : U64 := 0;
      Sig   : Ops.U64;
      Exp   : Integer;
      Power : Integer;
      Value : Wide;
      Cut   : Boolean;
      Any   : Boolean := False;
   begin
      if Weights'Length = 0 then
         return Fail (Invalid ("weights", "must not be empty"));
      elsif Scaled'Length /= Weights'Length then
         return
           Fail
             (Invalid ("scaled", "length must equal the number of weights"));
      end if;
      for W of Weights loop
         if not Ops.Is_Finite (W) or else W < 0.0 then
            return
              Fail (Invalid ("weights", "must be finite and nonnegative"));
         end if;
         Any := Any or else W > 0.0;
      end loop;
      if not Any then
         return Fail (Invalid ("weights", "sum must be positive"));
      end if;
      --  The largest shift whose floored sum stays below 2**64.
      while Capped_Sum (Weights, Shift) < Two_64 loop
         Shift := Shift + 1;
      end loop;
      Shift := Shift - 1;
      for I in Weights'Range loop
         Ops.Decompose (Weights (I), Sig, Exp);
         Power := Exp + Shift;
         Cut := False;
         if Sig = 0 then
            Value := 0;
         elsif Power >= 0 then
            Value := Interfaces.Shift_Left (Wide (Sig), Power);
         else
            Value :=
              (if -Power >= 64 then 0
               else Interfaces.Shift_Right (Wide (Sig), -Power));
            Cut :=
              -Power >= 64
              or else (Sig and (Ops.U64 (2) ** (-Power) - 1)) /= 0;
         end if;
         if Value >= Two_64 then
            return Fail (Invalid ("weights", "scaled sum exceeds range"));
         end if;
         Scaled (I) := U64 (Value);
         Lost := (if Cut then Lost + 1 else Lost);
      end loop;
      return ((Kind => Ok), Lost);
   end Alias_Weights_From_Float;

   function Alias_Build_Float
     (Weights   : Real_Array;
      Scaled    : in out Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array) return Result
   is
      Step : constant Result := Alias_Weights_From_Float (Weights, Scaled);
   begin
      if Step.Err.Kind /= Ok then
         return Step;
      end if;
      return Alias_Build (Scaled, Threshold, Alias, Work);
   end Alias_Build_Float;
end Ricemath_Sampling.Alias;
