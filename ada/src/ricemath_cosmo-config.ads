with Ada.Containers.Vectors;

--  The config text of the settings: the errors, the scanner of the .yml and
--  .env forms, and the text of numbers. The same as src/config.rs.
--  Offsets are byte offsets that start at 0, as in the Rust code.
package Ricemath_Cosmo.Config with
    SPARK_Mode => Off --  Text and floating point.
is
   type Config_Error_Kind is
     (Unknown_Key,
      Unknown_Set,
      Bad_Number,
      Out_Of_Range,
      Negative_Std_Dev,
      Bad_Syntax,
      Too_Deep,
      Duplicate_Key,
      Duplicate_Section,
      Not_Supported);

   function Kind_Text (Kind : Config_Error_Kind) return String;

   --  Ok is True when there is no error. Line starts at 1 (0 for a call of
   --  Set). The byte range of the key or value is [Start, Finish).
   type Config_Error is record
      Ok     : Boolean := True;
      Kind   : Config_Error_Kind := Unknown_Key;
      Line   : Natural := 0;
      Start  : Natural := 0;
      Finish : Natural := 0;
   end record;

   No_Error : constant Config_Error := (others => <>);

   function Make_Error
     (Kind   : Config_Error_Kind;
      Line   : Natural := 0;
      Start  : Natural := 0;
      Finish : Natural := 0) return Config_Error;

   --  "line N: text", the same as the Rust Display.
   function Message (E : Config_Error) return String;

   Env_Prefix : constant String := "RICEMATH_COSMO_";

   --  One `key: value` line, or a block header, of a text.
   type Entry_Record is record
      Line   : Natural := 0;
      Ks, Ke : Natural := 0;
      Vs, Ve : Natural := 0;
      Ps, Pe : Natural := 0;
      Header : Boolean := False;
      Env    : Boolean := False;
   end record;

   package Entry_Vectors is new
     Ada.Containers.Vectors (Positive, Entry_Record);

   --  Scan the text. Entries holds each entry before the first error. Stop
   --  is 0, or the scan ends before the line Stop.
   procedure Scan
     (Text    : String;
      Env     : Boolean;
      Stop    : Natural;
      Entries : out Entry_Vectors.Vector;
      Err     : out Config_Error);

   --  The full key of an entry; Ok is False when it is too long.
   function Full_Key
     (Text : String; E : Entry_Record; Ok : out Boolean) return String;

   --  The key of the name of an env line: lower case, "__" as ".".
   function Env_Key (Name : String; Ok : out Boolean) return String;

   Fraction_Limit : constant := 2 ** 53;

   --  The Long_Float nearest to Num / Den; Ok is False when Den is below 1
   --  or Num or Den is above 2**53 in size.
   function Fraction
     (Num, Den : Long_Long_Integer; Ok : out Boolean) return Long_Float;

   --  A decimal number or a fraction a/b, as in the text of the Rust code.
   function Parse_Number (V : String; Value : out Long_Float) return Boolean;

   --  The shortest text that reads back to V, without an exponent.
   function Shortest (V : Long_Float) return String;

   --  The number of digits of the shortest text of abs V.
   function Shortest_Digits (V : Long_Float) return Natural;

   --  A fraction p/q that gives V exactly, for V with more than 15 digits.
   procedure Fraction_Text
     (V : Long_Float; P, Q : out Long_Long_Integer; Found : out Boolean);
end Ricemath_Cosmo.Config;
