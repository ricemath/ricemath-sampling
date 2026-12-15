with Interfaces; use Interfaces;

package body Ricemath_Sampling.Uniform
  with SPARK_Mode => Off  --  Uniform probabilities use float arithmetic.
is
   function Exact (V : U64) return Real
   is (Real'Scaling (Real (Shift_Right (V, 32)), 32)
       + Real (V and 16#FFFF_FFFF#));
   function Uniform_Open (Bits : U64) return Real
   is (Real'Scaling
         (Exact (2 * Shift_Right (Bits, 65 - Real'Machine_Mantissa) + 1),
          -Real'Machine_Mantissa));
   function Uniform_Fine (R : in out Random_Source'Class) return Real is
      Z   : Natural := 0;
      W   : U64;
      Cap : constant Natural := abs Real'Machine_Emin;
      M   : constant Natural := Real'Machine_Mantissa;
   begin
      loop
         W := Next_U64 (R);
         if W /= 0 then
            while (W and 16#8000_0000_0000_0000#) = 0 loop
               Z := Z + 1;
               W := Shift_Left (W, 1);
            end loop;
            exit;
         end if;
         Z := Z + 64;
         exit when Z >= Cap;
      end loop;
      W := Shift_Left (U64 (1), M - 1) or Shift_Right (Next_U64 (R), 65 - M);
      return Real'Scaling (Exact (W), -M - Natural'Min (Z, Cap));
   end Uniform_Fine;
   function Uniform_Below
     (N : U64; R : in out Random_Source'Class) return Integer_Result
   is
      Mask                          : constant U64 := 16#FFFF_FFFF#;
      X, A, B, C, D, Middle, Hi, Lo : U64;
   begin
      if N = 0 then
         return (Invalid ("n", "must be at least 1"), 0);
      end if;
      for Round in 1 .. Below_Round_Limit loop
         X := Next_U64 (R);
         A := (X and Mask) * (N and Mask);
         B := Shift_Right (X, 32) * (N and Mask);
         C := (X and Mask) * Shift_Right (N, 32);
         D := Shift_Right (X, 32) * Shift_Right (N, 32);
         Middle := Shift_Right (A, 32) + (B and Mask) + (C and Mask);
         Lo := Shift_Left (Middle, 32) or (A and Mask);
         Hi :=
           D
           + Shift_Right (B, 32)
           + Shift_Right (C, 32)
           + Shift_Right (Middle, 32);
         if Lo >= N or else Lo >= (-N) mod N then
            return ((Kind => Ok), Hi);
         end if;
      end loop;
      return
        (No_Convergence_Error ("uniform_below: every word was rejected"), 0);
   end Uniform_Below;
   procedure Shuffle
     (Items : in out Item_Array;
      R     : in out Random_Source'Class;
      Err   : out Error)
   is
      B    : Integer_Result;
      J    : Natural;
      Temp : Item;
   begin
      Err := (Kind => Ok);
      for Offset in reverse 1 .. Items'Length - 1 loop
         B := Uniform_Below (U64 (Offset) + 1, R);
         if B.Err.Kind /= Ok then
            Err := B.Err;
            return;
         end if;
         J := Items'First + Natural (B.Value);
         Temp := Items (Items'First + Offset);
         Items (Items'First + Offset) := Items (J);
         Items (J) := Temp;
      end loop;
   end Shuffle;
end Ricemath_Sampling.Uniform;
