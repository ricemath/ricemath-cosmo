package body Ricemath_Cosmo
  with SPARK_Mode => On
is

   function Invalid_Input_Error (Name, Reason : String) return Error is
      R : Error (Invalid_Input);
   begin
      R.Name_Last := Name'Length;
      R.Name_Text (1 .. Name'Length) := Name;
      R.Reason_Last := Reason'Length;
      R.Reason_Text (1 .. Reason'Length) := Reason;
      return R;
   end Invalid_Input_Error;

   function No_Value_Error (Reason : String) return Error is
      R : Error (No_Value);
   begin
      R.Why_Last := Reason'Length;
      R.Why_Text (1 .. Reason'Length) := Reason;
      return R;
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
      R : Error (No_Convergence);
   begin
      R.Why_Last := Reason'Length;
      R.Why_Text (1 .. Reason'Length) := Reason;
      return R;
   end No_Convergence_Error;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok             =>
            return "";

         when Invalid_Input  =>
            return
              "invalid input "
              & E.Name_Text (1 .. E.Name_Last)
              & ": "
              & E.Reason_Text (1 .. E.Reason_Last);

         when No_Value       =>
            return "no value: " & E.Why_Text (1 .. E.Why_Last);

         when No_Convergence =>
            return "no convergence: " & E.Why_Text (1 .. E.Why_Last);
      end case;
   end Message;

end Ricemath_Cosmo;
