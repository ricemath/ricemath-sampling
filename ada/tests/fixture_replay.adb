with Ada.Unchecked_Conversion;
with Ricemath_Sampling; use Ricemath_Sampling;

package body Fixture_Replay
  with SPARK_Mode => Off  --  Replay compares floating-point results.
is
   type Float_Bits is mod 2**Long_Float'Size;
   function Bits is new Ada.Unchecked_Conversion (Long_Float, Float_Bits);
   function Error_Ok (Want : String; Got : Error) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return
           Got.Kind = Invalid_Input
           and then Image (Got.Name)
                    = Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      return
        (Want = "NoValue" and then Got.Kind = No_Value)
        or else (Want = "NoConvergence" and then Got.Kind = No_Convergence);
   end Error_Ok;

   function Check_Row
     (T : Table; Row : Positive; Got : Outcome; Eps : Long_Float) return String
   is
      function F (Name : String) return String
      is (Field (T, Row, Col (T, Name)));

      Want  : constant String := F ("error");
      O     : Long_Float;
      Bound : Long_Float;
      Y     : constant Long_Float := Got.Value;
   begin
      if Want /= "-" then
         return (if Error_Ok (Want, Got.Err) then "" else "expected " & Want);
      elsif Got.Err.Kind /= Ok then
         return "expected a value, got the error " & Display (Got.Err);
      end if;
      O := Num (F ("o"));
      Bound := Num (F ("k")) * (Eps * Num (F ("scale")));
      if Bound <= 0.0 then
         if Bits (Y) /= Bits (O) then
            return "route O: not exact";
         end if;
      elsif not (abs (Y - O) <= Bound) then
         return "route O: error above the bound";
      end if;
      if not Is_Absent (F ("x"))
        and then not (abs (Y - Num (F ("x")))
                      <= Bound + abs (Num (F ("x")) - O))
      then
         return "route X: error above the bound";
      end if;
      return "";
   end Check_Row;

   function Replay_Count
     (T             : Table;
      Function_Name : String;
      Eps           : Long_Float;
      Failed        : out Natural) return Natural
   is
      Count    : Natural := 0;
      Args_Col : constant Natural := Col (T, "args");
   begin
      Failed := 0;
      for Row in 1 .. Row_Count (T) loop
         if Field (T, Row, Col (T, "function")) = Function_Name then
            Count := Count + 1;
            declare
               Text : constant String := Field (T, Row, Args_Col);
               Last : Natural := 0;
               Pos  : Positive := Text'First;
               List : Args (1 .. 64);
            begin
               if Text /= "-" then
                  for I in Text'Range loop
                     if Text (I) = ',' then
                        Last := Last + 1;
                        List (Last) := Num (Text (Pos .. I - 1));
                        Pos := I + 1;
                     end if;
                  end loop;
                  Last := Last + 1;
                  List (Last) := Num (Text (Pos .. Text'Last));
               end if;
               if Check_Row
                    (T,
                     Row,
                     F (Field (T, Row, Col (T, "variant")), List (1 .. Last)),
                     Eps)
                 /= ""
               then
                  Failed := Failed + 1;
               end if;
            end;
         end if;
      end loop;
      if Count = 0 then
         raise Fixture_Error with "no rows of " & Function_Name;
      end if;
      return Count;
   end Replay_Count;
end Fixture_Replay;
