with Ada.Containers.Vectors;

--  The scanner of the config text: the same subset, errors and byte ranges
--  as src/config.rs. Offsets are bytes from 0, as in Rust. Nothing here
--  reads a file or the environment.
package Ricemath_Cosmo.Config with
    SPARK_Mode => Off --  Text scanner with vectors.
is
   --  The kinds, in the order of the Rust enum; None is no error.
   type Config_Kind is
     (None,
      Unknown_Key,
      Unknown_Set,
      Bad_Number,
      Out_Of_Range,
      Negative_Std_Dev,
      Bad_Syntax,
      Too_Deep,
      Duplicate_Key,
      Duplicate_Section,
      Not_Supported);

   --  The text of the Rust Display of the kind.
   function Kind_Text (Kind : Config_Kind) return String;

   --  Line is 1 for the first line and 0 for a call of Set. The byte range
   --  is [Start, Finish).
   type Config_Error is record
      Kind   : Config_Kind := None;
      Line   : Natural := 0;
      Start  : Natural := 0;
      Finish : Natural := 0;
   end record;

   --  "line N: text".
   function Message (E : Config_Error) return String
   with Pre => E.Kind /= None;

   Env_Prefix : constant String := "RICEMATH_COSMO_";

   --  One key: value line, or a block header.
   type Entry_Rec is record
      Line   : Natural := 0;
      Ks, Ke : Natural := 0;
      Vs, Ve : Natural := 0;
      Ps, Pe : Natural := 0;
      Header : Boolean := False;
      Is_Env : Boolean := False;
   end record;

   package Entry_Vectors is new Ada.Containers.Vectors (Positive, Entry_Rec);

   --  The entries up to the first scan error, and that error (None when
   --  the text is correct).
   procedure Scan
     (Text    : String;
      Env     : Boolean;
      Entries : out Entry_Vectors.Vector;
      Error   : out Config_Error);

   --  The name of a .env line as a key: lower case, "__" as ".".
   function Env_Key (Name : String; Ok : out Boolean) return String;

   --  The full key of an entry; Error is set when the key is too long or
   --  is not a key.
   function Full_Key
     (Text : String; E : Entry_Rec; Error : out Config_Error) return String;
end Ricemath_Cosmo.Config;
