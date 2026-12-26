with Ada.Text_IO;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Parameter_Sets;

procedure Halo_Example is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package H is new Ricemath_Cosmo.Halo (M);
   package P is new Ricemath_Cosmo.Parameter_Sets (M);
   use M.Types;

   Set  : P.Cosmology_Set;
   Err  : constant Ricemath_Cosmo.Error :=
     P.Cosmology_Set_By_Key ("planck2018_ttteee_lowe_lensing", Set);
   Made : constant M.Model_Result := P.Cosmology_From_Set (Set);

   procedure Show (Label : String; R : Result) is
   begin
      if R.Ok then
         Ada.Text_IO.Put_Line (Label & Long_Float'Image (R.Value));
      else
         Ada.Text_IO.Put_Line (Label & " error: " & Ricemath_Cosmo.Message (R.Err));
      end if;
   end Show;
begin
   if Err.Kind /= Ok then
      Ada.Text_IO.Put_Line ("no set");
      return;
   end if;
   declare
      Radius : constant Result := H.Halo_Radius_Kpc (Made.Value, 0.0, 1.0e12, 200.0);
   begin
      Show ("radius in kpc:", Radius);
      Show
        ("speed at the radius in km/s:",
         H.Nfw_Circular_Velocity_Km_S (1.0e12, Radius.Value, 8.0, Radius.Value));
   end;
   Show ("scale in kpc per arcsec:", P.Proper_Kpc_Per_Arcsec (Made.Value, 1.0));
   Show ("radius of a halo of mass -1:", H.Halo_Radius_Kpc (Made.Value, 0.0, -1.0, 200.0));
end Halo_Example;
