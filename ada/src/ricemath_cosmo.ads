--  Root of the Ada port of the Rust crate ricemath-cosmo.
--  SPARK_Mode On: this unit has no float arithmetic.

package Ricemath_Cosmo
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   --  Status kinds: one for each variant of the Rust Error, plus Ok.
   type Status_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);

   Max_Text : constant := 80;
   subtype Text_Length is Natural range 0 .. Max_Text;

   --  An error is a value, not an exception.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name_Last   : Text_Length := 0;
            Name_Text   : String (1 .. Max_Text) := [others => ' '];
            Reason_Last : Text_Length := 0;
            Reason_Text : String (1 .. Max_Text) := [others => ' '];

         when No_Value | No_Convergence =>
            Why_Last : Text_Length := 0;
            Why_Text : String (1 .. Max_Text) := [others => ' '];
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;
   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Message (E : Error) return String
   with Pre => E.Kind /= Ok;

   --  Enums of src/model.rs (the value parts are in the generic unit).
   type Dark_Energy_Kind is (Lambda, Constant_W, W0_Wa);

end Ricemath_Cosmo;
