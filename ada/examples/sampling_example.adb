with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Interfaces;
with Ricemath_Sampling;
with Ricemath_Sampling.Inversion;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Stratified;
with Ricemath_Sampling.Uniform;

package body Sampling_Example is
   use type Interfaces.Unsigned_64;
   use type Ricemath_Sampling.Status_Kind;

   package U is new Ricemath_Sampling.Uniform (Long_Float);
   package I is new Ricemath_Sampling.Inversion (Long_Float, U);
   package N is new Ricemath_Sampling.Normal (Long_Float, U);
   package S is new Ricemath_Sampling.Stratified (Long_Float, U);

   --  A plain counter. It is enough for this demonstration only. Use a
   --  random source of good quality for real work.
   type Counter_Source is new U.Random_Source with record
      State : Interfaces.Unsigned_64 := 1;
   end record;

   overriding
   function Next_U64 (R : in out Counter_Source) return Interfaces.Unsigned_64
   is
   begin
      R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
      return R.State;
   end Next_U64;

   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 14);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   procedure Run (Put : not null access procedure (Line : String)) is
      Source : Counter_Source;
      Normal : N.Result;
      Expo   : I.Result;
      Points : S.Real_Array (0 .. 3) := [others => 0.0];
      Err    : Ricemath_Sampling.Error;
   begin
      Put ("uniform_open " & Image (U.Uniform_Open (16#4000_0000_0000_0000#)));

      Normal := N.Normal (10.0, 2.0, Source);
      Put ("normal " & Image (Normal.Value));

      S.Stratified (Points, Source, Err);
      for P of Points loop
         Put ("stratified " & Image (P));
      end loop;

      Expo := I.Exponential (-1.0, Source);
      Put
        ("invalid input: "
         & Boolean'Image (Expo.Err.Kind = Ricemath_Sampling.Invalid_Input));
      Put (Ricemath_Sampling.Display (Expo.Err));
   end Run;
end Sampling_Example;
