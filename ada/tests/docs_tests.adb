with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Sampling_Example;

package body Docs_Tests is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Ada.Containers.Count_Type;

   Doc_Path   : constant String := "docs/ada.md";
   Alire_Path : constant String := "ada/alire.toml";
   Code_Path  : constant String := "ada/examples/sampling_example.adb";

   subtype Package_Name is String (1 .. 18);

   --  Names are padded with spaces to the same length.
   Packages : constant array (1 .. 10) of Package_Name :=
     ["uniform           ",
      "inversion         ",
      "directional       ",
      "normal            ",
      "gamma             ",
      "bernoulli         ",
      "alias             ",
      "subset            ",
      "weighted_reservoir",
      "stratified        "];

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   function Has (Line, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Line, Part) > 0);

   Function_Key  : aliased constant String := "   function ";
   Procedure_Key : aliased constant String := "   procedure ";

   Call_Mark    : aliased constant String := "**Ada call";
   Units_Mark   : aliased constant String := "**Units:**";
   Errors_Mark  : aliased constant String := "**It fails when:**";
   Example_Mark : aliased constant String := "**Example:**";

   --  The name after "   function " or "   procedure ", or "".
   function Subprogram_Name (Line : String) return String is
      Keys : constant array (1 .. 2) of access constant String :=
        [Function_Key'Access, Procedure_Key'Access];
   begin
      for K of Keys loop
         if Starts (Line, K.all) then
            declare
               First : constant Positive := Line'First + K'Length;
               Last  : Natural := First;
            begin
               while Last <= Line'Last
                 and then Line (Last) not in ' ' | '(' | ';'
               loop
                  Last := Last + 1;
               end loop;
               return Line (First .. Last - 1);
            end;
         end if;
      end loop;
      return "";
   end Subprogram_Name;

   --  Checks the section of Name in the document lines.
   procedure Check_Section (Doc : Line_Vectors.Vector; Name : String) is
      Heading : constant String := "### `" & Name & "`";
      Start   : Natural := 0;
      Found   : array (1 .. 4) of Boolean := [others => False];
      Marks   : constant array (1 .. 4) of access constant String :=
        [Call_Mark'Access,
         Units_Mark'Access,
         Errors_Mark'Access,
         Example_Mark'Access];
   begin
      for I in Doc.First_Index .. Doc.Last_Index loop
         if Doc (I) = Heading then
            Start := I;
         end if;
      end loop;
      Assert (Start > 0, Doc_Path & " has no section " & Heading);
      for I in Start + 1 .. Doc.Last_Index loop
         exit when Starts (Doc (I), "#");
         for M in Marks'Range loop
            if Has (Doc (I), Marks (M).all) then
               Found (M) := True;
            end if;
         end loop;
      end loop;
      for M in Marks'Range loop
         Assert
           (Found (M),
            Doc_Path & " section " & Name & " lacks " & Marks (M).all);
      end loop;
   end Check_Section;

   procedure Test_Functions_Documented
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc   : constant Line_Vectors.Vector := Read_Lines (Doc_Path);
      Count : Natural := 0;
   begin
      for P of Packages loop
         declare
            Path  : constant String :=
              "ada/src/ricemath_sampling-"
              & Ada.Strings.Fixed.Trim (P, Ada.Strings.Both)
              & ".ads";
            Lines : constant Line_Vectors.Vector := Read_Lines (Path);
         begin
            for Line of Lines loop
               declare
                  Name : constant String := Subprogram_Name (Line);
               begin
                  if Name /= "" then
                     Check_Section (Doc, Name);
                     Count := Count + 1;
                  end if;
               end;
            end loop;
         end;
      end loop;
      Assert (Count >= 40, "too few public subprograms found:" & Count'Image);
   end Test_Functions_Documented;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Line_Vectors.Vector := Read_Lines (Alire_Path);

      function Value_Of (Key : String) return String is
         Prefix : constant String := Key & " = ";
      begin
         for Line of Lines loop
            if Starts (Line, Prefix) then
               return Line (Line'First + Prefix'Length .. Line'Last);
            end if;
         end loop;
         Assert (False, Alire_Path & " has no field " & Key);
         return "";
      end Value_Of;

      Description : constant String := Value_Of ("description");
   begin
      Assert
        (Description'Length in 3 .. 74
         and then Description (Description'First) = '"'
         and then Description (Description'Last) = '"',
         "description is not a quoted line of at most 72 characters");
      Assert
        (Starts (Value_Of ("long-description"), """"),
         "long-description is not text");
      Assert (Value_Of ("name") = """ricemath_sampling""", "name");
      Assert
        (Value_Of ("website") = """https://ricemath.com/sampling""",
         "website");
      Assert (Value_Of ("authors") = "[""Kevin J. Rice""]", "authors");
      Assert
        (Value_Of ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]",
         "maintainers");
      Assert
        (Value_Of ("maintainers-logins") = "[""justanyone""]",
         "maintainers-logins");
      Assert (Value_Of ("licenses") = """MIT OR Apache-2.0""", "licenses");
      Assert (Starts (Value_Of ("tags"), "["), "tags");
      Assert
        (Has
           (Ada.Strings.Fixed.Trim
              (Value_Of ("long-description"), Ada.Strings.Both),
            "https://ricemath.com/sampling"),
         "long-description lacks the link");
   end Test_Alire;

   Output : Line_Vectors.Vector;

   procedure Collect (Line : String) is
   begin
      Output.Append (Line);
   end Collect;

   --  The lines of the fenced block that follows Marker.
   function Block_After
     (Doc : Line_Vectors.Vector; Marker : String) return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      I      : Natural := 0;
   begin
      for J in Doc.First_Index .. Doc.Last_Index loop
         if Doc (J) = Marker then
            I := J;
         end if;
      end loop;
      Assert (I > 0, Doc_Path & " has no marker " & Marker);
      I := I + 2;
      while I <= Doc.Last_Index and then not Starts (Doc (I), "```") loop
         Result.Append (Doc (I));
         I := I + 1;
      end loop;
      return Result;
   end Block_After;

   procedure Compare
     (What : String; Want, Got : Line_Vectors.Vector; Source : String) is
   begin
      for I in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length))
      loop
         Assert
           (Want (I) = Got (I),
            Doc_Path
            & " "
            & What
            & " line"
            & I'Image
            & " differs from "
            & Source
            & ": document has '"
            & Want (I)
            & "' but expected '"
            & Got (I)
            & "'");
      end loop;
      Assert
        (Want.Length = Got.Length,
         Doc_Path & " " & What & " has a different number of lines");
   end Compare;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Line_Vectors.Vector := Read_Lines (Doc_Path);
   begin
      Compare
        ("code",
         Block_After (Doc, "<!-- ada-example-code -->"),
         Read_Lines (Code_Path),
         Code_Path);
      Output.Clear;
      Sampling_Example.Run (Collect'Access);
      Compare
        ("output",
         Block_After (Doc, "<!-- ada-example-output -->"),
         Output,
         "the program");
   end Test_Example;
end Docs_Tests;
