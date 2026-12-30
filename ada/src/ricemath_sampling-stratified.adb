with Interfaces; use Interfaces;

package body Ricemath_Sampling.Stratified
  with SPARK_Mode => Off  --  Samples use float arithmetic.
is
   Two_32 : constant Unsigned_64 := 2**32;

   procedure Shuffle_Perm is new U.Shuffle (Unsigned_32, U32_Array);

   procedure Stratified
     (Out_Values : in out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      N     : constant Unsigned_64 := Unsigned_64 (Out_Values'Length);
      Denom : Real;
      Unit  : Real;
   begin
      if N = 0 or else N >= Two_32 then
         Err := Invalid ("out", "length must be in 1..2^32");
         return;
      end if;
      Denom := Real (N);
      for I in 0 .. Out_Values'Length - 1 loop
         Unit := U.Uniform_Open (U.Next_U64 (R));
         Out_Values (Out_Values'First + I) := (Real (I) + Unit) / Denom;
      end loop;
      Err := (Kind => Ok);
   end Stratified;

   --  The checks of both Latin forms, in the Rust order.
   function Check
     (N : Unsigned_64; Out_Length, Perm_Length : Natural) return Error;

   function Check
     (N : Unsigned_64; Out_Length, Perm_Length : Natural) return Error is
   begin
      if N = 0 or else N >= Two_32 then
         return Invalid ("n", "must be in 1..2^32");
      end if;
      if Unsigned_64 (Out_Length) < N
        or else Unsigned_64 (Out_Length) mod N /= 0
      then
         return
           Invalid ("out", "length must be at least n and a multiple of n");
      end if;
      if Unsigned_64 (Perm_Length) /= N then
         return Invalid ("perm", "length must equal n");
      end if;
      return (Kind => Ok);
   end Check;

   --  Latin form: Jitter is True for the random offset, False for the middle.
   procedure Latin
     (N          : Unsigned_64;
      Jitter     : Boolean;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   procedure Latin
     (N          : Unsigned_64;
      Jitter     : Boolean;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Count : Natural;
      D     : Natural;
      Denom : Real;
      Unit  : Real;
      Index : Natural;
   begin
      Err := Check (N, Out_Values'Length, Perm'Length);
      if Err.Kind /= Ok then
         return;
      end if;
      Count := Natural (N);
      D := Out_Values'Length / Count;
      Denom := (if Jitter then Real (N) else Real (N) * 2.0);
      for J in 0 .. D - 1 loop
         for I in 0 .. Count - 1 loop
            Perm (Perm'First + I) := Unsigned_32 (I);
         end loop;
         Shuffle_Perm (Perm, R, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for I in 0 .. Count - 1 loop
            Index := Out_Values'First + I * D + J;
            if Jitter then
               Unit := U.Uniform_Open (U.Next_U64 (R));
               Out_Values (Index) :=
                 (Real (Perm (Perm'First + I)) + Unit) / Denom;
            else
               Out_Values (Index) :=
                 (Real (Perm (Perm'First + I)) * 2.0 + 1.0) / Denom;
            end if;
         end loop;
      end loop;
   end Latin;

   procedure Latin_Hypercube
     (N          : Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error) is
   begin
      Latin (N, True, Out_Values, Perm, R, Err);
   end Latin_Hypercube;

   procedure Latin_Hypercube_Centered
     (N          : Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error) is
   begin
      Latin (N, False, Out_Values, Perm, R, Err);
   end Latin_Hypercube_Centered;

   procedure Latin_Hypercube_Centred
     (N          : Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error) is
   begin
      Latin (N, False, Out_Values, Perm, R, Err);
   end Latin_Hypercube_Centred;

   procedure Jittered_Grid
     (K          : Unsigned_32;
      D          : Natural;
      Out_Values : in out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error)
   is
      Cells   : Unsigned_64 := 1;
      Divisor : Unsigned_64;
      Digit   : Unsigned_64;
      Unit    : Real;
      Denom   : constant Real := Real (K);
   begin
      if K = 0 then
         Err := Invalid ("k", "must be positive");
         return;
      end if;
      if D = 0 then
         Err := Invalid ("d", "must be positive");
         return;
      end if;
      if K > 1 then
         for Step in 1 .. D loop
            Cells := Cells * Unsigned_64 (K);
            if Cells >= Two_32 then
               Err := Invalid ("d", "k^d must be below 2^32");
               return;
            end if;
         end loop;
      end if;
      if Unsigned_64 (Out_Values'Length) /= Cells * Unsigned_64 (D) then
         Err := Invalid ("out", "length must equal k^d * d");
         return;
      end if;
      for P in 0 .. Cells - 1 loop
         for J in 0 .. D - 1 loop
            Divisor := 1;
            for Step in 1 .. D - J - 1 loop
               Divisor := Divisor * Unsigned_64 (K);
            end loop;
            Digit := (P / Divisor) mod Unsigned_64 (K);
            Unit := U.Uniform_Open (U.Next_U64 (R));
            Out_Values (Out_Values'First + Natural (P) * D + J) :=
              (Real (Digit) + Unit) / Denom;
         end loop;
      end loop;
      Err := (Kind => Ok);
   end Jittered_Grid;
end Ricemath_Sampling.Stratified;
