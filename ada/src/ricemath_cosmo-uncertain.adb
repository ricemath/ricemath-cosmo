package body Ricemath_Cosmo.Uncertain
  with SPARK_Mode => Off --  Floating point propagation.
is
   use M.Ops;

   procedure Set_Name (O : in out Output; Name : String) is
      N : constant Natural := Natural'Min (Name'Length, Max_Text);
   begin
      O.Name_Len := N;
      O.Name (1 .. N) := Name (Name'First .. Name'First + N - 1);
   end Set_Name;

   function Check_Std_Dev (S : Real) return Error is
   begin
      if Is_Nan (S) or else not Is_Finite (S) or else S < 0.0 then
         return
           Invalid_Input_Error ("std_dev", "must be finite and not negative");
      end if;
      return (Kind => Ok);
   end Check_Std_Dev;

   function Value (O : Output) return Real is
   begin
      if O.Note = Unavailable then
         raise Value_Unavailable
           with "value is unavailable: " & O.Name (1 .. O.Name_Len);
      end if;
      return O.Val;
   end Value;

   function Image (O : Output) return String is
      N : constant String := O.Name (1 .. O.Name_Len);
   begin
      case O.Note is
         when No_Note     =>
            return "";

         when Near_Limit  =>
            return "near_limit: " & N;

         when Unavailable =>
            return "unavailable: " & N;
      end case;
   end Image;

   function Propagate
     (G : Gradient; U : Gradient; R : Correlation := Identity) return Real
   is
      V : Real := 0.0;
   begin
      for I in Input_Index loop
         for J in Input_Index loop
            V := V + G (I) * G (J) * U (I) * U (J) * R (I, J);
         end loop;
      end loop;
      return Sqrt (Max (V, 0.0));
   end Propagate;

   function Make
     (Val  : Real;
      G, U : Gradient;
      R    : Correlation;
      X    : Measured;
      Lo   : Real;
      Hi   : Real;
      Name : String) return Output
   is
      O : Output;
      W : constant Real := 2.0 * X.Std_Dev;
   begin
      O.Val := Val;
      O.Grad := G;
      O.Std_Dev := Propagate (G, U, R);
      if X.Std_Dev > 0.0 and then (X.Value - W < Lo or else X.Value + W > Hi)
      then
         O.Note := Near_Limit;
         Set_Name (O, Name);
      end if;
      return O;
   end Make;

   function Corner
     (Val : Real; G : Gradient; Std, S : Real; Name : String) return Output
   is
      O : Output;
   begin
      O.Val := Val;
      O.Grad := G;
      Set_Name (O, Name);
      if Std <= 0.0 then
         O.Note := Near_Limit;
      elsif S <= 0.01 * Std then
         O.Note := Near_Limit;
         O.Std_Dev := Std + S;
         for I in Input_Index loop
            O.Grad (I) := G (I) * ((Std + S) / Std);
         end loop;
      else
         O.Note := Unavailable;
         O.Std_Dev := Std;
      end if;
      return O;
   end Corner;
end Ricemath_Cosmo.Uncertain;
