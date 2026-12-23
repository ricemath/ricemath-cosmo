with AUnit.Assertions; use AUnit.Assertions;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Quick_Start;

--  Checks docs/ada.md against the example and against the public functions.
procedure Doc_Tests is
   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use Line_Vectors;

   Page : constant String := "../docs/ada.md";

   function Read_Lines (Path : String) return Vector is
      F : Ada.Text_IO.File_Type;
      R : Vector;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         R.Append (Ada.Text_IO.Get_Line (F));
      end loop;
      Ada.Text_IO.Close (F);
      return R;
   end Read_Lines;

   --  Index of the first line after the fence line that follows the heading.
   function Block_Start (Lines : Vector; Heading, Fence : String) return Positive is
      I : Positive := 1;
   begin
      while Lines (I) /= Heading loop
         I := I + 1;
      end loop;
      while Lines (I) /= Fence loop
         I := I + 1;
      end loop;
      return I + 1;
   end Block_Start;

   --  The line of the page where the block differs from Want, or 0.
   function Mismatch (Lines, Want : Vector; Start : Positive) return Natural is
   begin
      for K in 1 .. Natural (Want.Length) loop
         if Start + K - 1 > Natural (Lines.Length)
           or else String'(Lines.Element (Start + K - 1)) /= String'(Want.Element (K))
         then
            return Start + K - 1;
         end if;
      end loop;
      return (if Lines.Element (Start + Natural (Want.Length)) = "```" then 0
              else Start + Natural (Want.Length));
   end Mismatch;

   function Name_Of (Line : String) return String is
      Key : constant String := "   function ";
   begin
      if Line'Length > Key'Length and then Line (Line'First .. Line'First + Key'Length - 1) = Key
      then
         declare
            Rest : constant String := Line (Line'First + Key'Length .. Line'Last);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
         begin
            return (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
         end;
      end if;
      return "";
   end Name_Of;

   function Lines_Of_Example return Vector is
      F : Ada.Text_IO.File_Type;
      Out_Path : constant String := "../target/ada/example_out.txt";
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Out_Path);
      Ada.Text_IO.Set_Output (F);
      Quick_Start;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (F);
      return Read_Lines (Out_Path);
   end Lines_Of_Example;

   Doc  : constant Vector := Read_Lines (Page);
   Code : constant Vector := Read_Lines ("examples/quick_start.adb");
   Got  : constant Vector := Lines_Of_Example;

   Units : constant array (1 .. 9) of access constant String :=
     [new String'("density"), new String'("distance"), new String'("hubble"),
      new String'("inverse"), new String'("inverse_time"), new String'("scale"),
      new String'("time"), new String'("transverse"), new String'("volume")];

   Count : Natural := 0;
begin
   --  The program text of the page equals examples/quick_start.adb.
   declare
      L : constant Natural := Mismatch (Doc, Code, Block_Start (Doc, "## Quick start", "```ada"));
   begin
      Assert (L = 0, "docs/ada.md line" & L'Image & ": example code differs");
   end;

   --  The output of the page equals the output of the example.
   declare
      Start : constant Positive := Block_Start (Doc, "The output is:", "```text");
      L     : constant Natural := Mismatch (Doc, Got, Start);
   begin
      Assert (L = 0, "docs/ada.md line" & L'Image & ": example output differs");
      --  A changed output line is found, and the test names its line.
      declare
         Bad : Vector := Doc;
      begin
         Bad.Replace_Element (Start + 1, "changed");
         Assert (Mismatch (Bad, Got, Start) = Start + 1, "a changed line is named");
      end;
   end;

   --  Each public function of the units has a section.
   for U of Units loop
      for Line of Read_Lines ("src/ricemath_cosmo-" & U.all & ".ads") loop
         declare
            N : constant String := Name_Of (Line);
         begin
            if N /= "" and then N /= "Solve_Rising" then
               Count := Count + 1;
               Assert (Doc.Contains ("### " & N), "docs/ada.md has no section for " & N);
            end if;
         end;
      end loop;
   end loop;
   Assert (Count = 38, "public function count is" & Count'Image);
   Assert (Doc.Contains ("### Create"), "docs/ada.md has no section for Create");
end Doc_Tests;
