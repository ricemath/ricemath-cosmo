--  Test code: reader for the .tsv files of tests/fixtures (same rules as tests/common/table.rs).
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   Fixture_Error : exception;

   package Field_Vectors is new Ada.Containers.Vectors
     (Positive, Ada.Strings.Unbounded.Unbounded_String, Ada.Strings.Unbounded."=");
   package Row_Vectors is new Ada.Containers.Vectors
     (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Lines that start with '#' are skipped. The first other line holds the column names.
   --  A row with another number of fields raises Fixture_Error; the message names the line.
   function Parse (Name, Text : String) return Table;
   function Read (Path : String) return Table;

   --  Index of a column, or 0 when it is absent.
   function Col (T : Table; Name : String) return Natural;
   function Field (T : Table; Row : Positive; Column : String) return String;

   --  A number field: "nan", "inf", "-inf" and decimal text. "-" is no value (Present False).
   procedure Number (Text : String; Value : out Long_Float; Present : out Boolean);

end Fixture_Reader;
