with Ada.Text_IO;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Distance;

procedure Quick_Start is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package D is new Ricemath_Cosmo.Distance (M);
   use M.Types;

   Made : constant M.Model_Result :=
     M.Create
       (H0   => 70.0,
        Om0  => 0.3,
        Ode0 => 0.0,
        De   => (Kind => Ricemath_Cosmo.Lambda),
        Rad  => Radiation_None,
        Flat => True);

   procedure Show (Label : String; R : Result) is
   begin
      if R.Ok then
         Ada.Text_IO.Put_Line (Label & Long_Float'Image (R.Value));
      else
         Ada.Text_IO.Put_Line (Label & " error: " & Ricemath_Cosmo.Message (R.Err));
      end if;
   end Show;
begin
   Show ("luminosity distance at z = 1:", D.Luminosity_Distance (Made.Value, 1.0));
   Show ("comoving distance at z = 2:", D.Comoving_Distance (Made.Value, 2.0));
   Show ("comoving distance at z = -1:", D.Comoving_Distance (Made.Value, -1.0));
end Quick_Start;
