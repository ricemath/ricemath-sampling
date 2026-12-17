with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Reader
  with SPARK_Mode => Off  --  Numeric fields use floating-point arithmetic.
is
   Tab : constant Character := Character'Val (9);

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Left));

   function Count_Fields (Line : String) return Positive is
      N : Positive := 1;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Fields;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Width  : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural :=
              Raw'Last
              - Boolean'Pos
                  (Raw'Length > 0
                   and then Raw (Raw'Last) = Character'Val (13));
            Line : constant String := Raw (Raw'First .. Last);
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Width = 0 then
               Width := Count_Fields (Line);
               Result.Header.Append (Line);
            elsif Count_Fields (Line) /= Width then
               Ada.Text_IO.Close (File);
               raise Fixture_Error
                 with
                   Path
                   & " line "
                   & Image (Number)
                   & ": got "
                   & Image (Count_Fields (Line))
                   & " fields, want "
                   & Image (Width);
            else
               Result.Rows.Append (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Width = 0 then
         raise Fixture_Error with Path & ": no header";
      end if;
      return Result;
   end Read;

   function Row_Count (T : Table) return Natural
   is (Natural (T.Rows.Length));

   function Column_Count (T : Table) return Positive
   is (Count_Fields (T.Header.First_Element));

   function Split (Line : String; Column : Positive) return String is
      First : Positive := Line'First;
      Index : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Index = Column then
               return Line (First .. I - 1);
            end if;
            Index := Index + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Split;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Column_Count (T) loop
         if Split (T.Header.First_Element, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (T : Table; Row : Positive; Column : Positive) return String
   is (Split (T.Rows (Row), Column));

   function Num (Text : String) return Long_Float is
      Big : Long_Float := 1.0;  --  a variable: no static folding
   begin
      Big := Long_Float'Last;
      Big := Big * 2.0;
      if Text = "nan" then
         return Big - Big;
      elsif Text = "inf" then
         return Big;
      elsif Text = "-inf" then
         return -Big;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Text & """";
   end Num;
end Fixture_Reader;
