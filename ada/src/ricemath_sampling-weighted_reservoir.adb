with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Weighted_Reservoir
  with SPARK_Mode => Off  --  Keys use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   procedure Weighted_Reservoir_Offer
     (Items  : in out Item_Array;
      Keys   : in out Real_Array;
      Len    : in out Natural;
      Item   : Interfaces.Unsigned_64;
      Weight : Real;
      R      : in out U.Random_Source'Class;
      Err    : out Error)
   is
      K        : constant Natural := Items'Length;
      Key      : Real;
      Smallest : Natural := 0;
      Lowest   : Real;
   begin
      if K = 0 then
         Err := Invalid ("items", "must not be empty");
         return;
      end if;
      if Keys'Length /= K then
         Err := Invalid ("keys", "length must equal items");
         return;
      end if;
      if Len > K then
         Err := Invalid ("len", "must not exceed reservoir capacity");
         return;
      end if;
      if not Ops.Is_Finite (Weight) or else Weight < 0.0 then
         Err := Invalid ("weight", "must be finite and nonnegative");
         return;
      end if;
      Err := (Kind => Ok);
      if Weight <= 0.0 then
         return;
      end if;
      Key := Ops.Ln (U.Uniform_Fine (R)) / Weight;
      if Len < K then
         Items (Items'First + Len) := Item;
         Keys (Keys'First + Len) := Key;
         Len := Len + 1;
         return;
      end if;
      Lowest := Keys (Keys'First);
      for J in 1 .. K - 1 loop
         if Keys (Keys'First + J) < Lowest then
            Smallest := J;
            Lowest := Keys (Keys'First + J);
         end if;
      end loop;
      if Lowest < Key then
         Items (Items'First + Smallest) := Item;
         Keys (Keys'First + Smallest) := Key;
      end if;
   end Weighted_Reservoir_Offer;
end Ricemath_Sampling.Weighted_Reservoir;
