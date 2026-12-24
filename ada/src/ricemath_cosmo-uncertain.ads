with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Uncertain with
    SPARK_Mode => Off --  Floating point propagation.
is
   use M;
   use M.Types;
   Max_Inputs : constant := 8;
   subtype Input_Index is Positive range 1 .. Max_Inputs;

   --  A nominal value with a standard deviation (zero means exact).
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   type Gradient is array (Input_Index) of Real;
   type Correlation is array (Input_Index, Input_Index) of Real;
   Identity : constant Correlation :=
     [for I in Input_Index =>
        [for J in Input_Index => (if I = J then 1.0 else 0.0)]];

   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   --  One output of a measured call: value, deviation, gradient and Note.
   type Output is record
      Note     : Note_Kind := No_Note;
      Val      : Real := 0.0;
      Std_Dev  : Real := 0.0;
      Grad     : Gradient := [others => 0.0];
      Name_Len : Natural range 0 .. Max_Text := 0;
      Name     : String (1 .. Max_Text) := [others => ' '];
   end record;

   type Measured_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Out_Put : Output;

         when False =>
            Err : Error;
      end case;
   end record;

   Value_Unavailable : exception;

   --  Finite and not negative, else Invalid_Input naming std_dev.
   function Check_Std_Dev (S : Real) return Error;
   --  Raises Value_Unavailable when the note is Unavailable.
   function Value (O : Output) return Real;
   --  "" for no note, else "near_limit: <input>" or "unavailable: <input>".
   function Image (O : Output) return String;
   --  sqrt (sum g(i) g(j) u(i) u(j) r(i,j)); identity correlation by default.
   function Propagate
     (G : Gradient; U : Gradient; R : Correlation := Identity) return Real;
   --  Range check of input Idx: a two-standard-deviation interval outside
   --  Lo .. Hi gives Near_Limit and keeps the value and deviation.
   function Make
     (Val  : Real;
      G, U : Gradient;
      R    : Correlation;
      X    : Measured;
      Lo   : Real;
      Hi   : Real;
      Name : String) return Output;
   --  A seam at runtime step S for the largest side deviation Std.
   --  S <= 0.01 Std (or Std = 0): Near_Limit, deviation Std + S and the
   --  gradient G scaled by (Std + S)/Std. Else Unavailable.
   function Corner
     (Val : Real; G : Gradient; Std, S : Real; Name : String) return Output;
end Ricemath_Cosmo.Uncertain;
