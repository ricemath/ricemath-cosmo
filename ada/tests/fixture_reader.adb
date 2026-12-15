with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;

package body Fixture_Reader is

   pragma Validity_Checks (Off);
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   function Split (Line : String) return Field_Vectors.Vector is
      R     : Field_Vectors.Vector;
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            R.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      R.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return R;
   end Split;

   procedure Add_Line (T : in out Table; Name : String; N : Positive; Raw : String) is
      Line : constant String :=
        (if Raw'Length > 0 and then Raw (Raw'Last) = Ada.Characters.Latin_1.CR
         then Raw (Raw'First .. Raw'Last - 1) else Raw);
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      if T.Columns.Is_Empty and then Line /= "" then
         T.Columns := Split (Line);
      else
         declare
            F : constant Field_Vectors.Vector := Split (Line);
         begin
            if F.Length /= T.Columns.Length then
               raise Fixture_Error
                 with Name & ": line" & N'Image & ": bad row """ & Line & """";
            end if;
            T.Rows.Append (F);
         end;
      end if;
   end Add_Line;

   function Parse (Name, Text : String) return Table is
      T     : Table;
      Start : Positive := Text'First;
      N     : Positive := 1;
      Last  : Natural := Text'Last;
   begin
      if Last >= Text'First and then Text (Last) = Ada.Characters.Latin_1.LF then
         Last := Last - 1;
      end if;
      for I in Text'First .. Last loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Add_Line (T, Name, N, Text (Start .. I - 1));
            Start := I + 1;
            N := N + 1;
         end if;
      end loop;
      if Last >= Text'First then
         Add_Line (T, Name, N, Text (Start .. Last));
      end if;
      if T.Columns.Is_Empty then
         raise Fixture_Error with Name & ": no column line";
      end if;
      return T;
   end Parse;

   function Read (Path : String) return Table is
      F    : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         Append (Text, Ada.Text_IO.Get_Line (F) & Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (F);
      return Parse (Path, To_String (Text));
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (T : Table; Row : Positive; Column : String) return String is
      C : constant Natural := Col (T, Column);
   begin
      if C = 0 then
         raise Fixture_Error with "no column " & Column;
      end if;
      return To_String (T.Rows (Row) (C));
   end Field;

   procedure Number (Text : String; Value : out Long_Float; Present : out Boolean) is
      type Bits is mod 2 ** 64;
      function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);
   begin
      Present := Text /= "-";
      Value := 0.0;
      if not Present then
         return;
      elsif Text = "nan" then
         Value := To_Float (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" then
         Value := To_Float (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" then
         Value := To_Float (16#FFF0_0000_0000_0000#);
      else
         Value := Long_Float'Value (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Text & """";
   end Number;

end Fixture_Reader;
