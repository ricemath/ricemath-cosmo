with Ricemath_Cosmo.Float_Ops;

generic
   type Real is digits <>;
package Ricemath_Cosmo.Model with
    SPARK_Mode => Off --  Floating point model and quadrature.
is
   package Types is new Generic_Types (Real);
   package Ops is new Ricemath_Cosmo.Float_Ops (Real);
   use Types;
   type Cosmology is private;
   type Model_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Cosmology;

         when False =>
            Err : Error;
      end case;
   end record;
   --  H0 in km/s/Mpc; other densities dimensionless; radiation in K.
   --  Flat derives Ode0 = 1-Om0-Or0; curved derives Ok0 = 1-Om0-Ode0-Or0.
   --  Invalid_Input names the first invalid parameter, in Rust order.
   function Create
     (H0, Om0, Ode0 : Real; De : Dark_Energy; Rad : Radiation; Flat : Boolean)
      return Model_Result;
   function H0 (C : Cosmology) return Real;
   function Om0 (C : Cosmology) return Real;
   function Ode0 (C : Cosmology) return Real;
   function Ogamma0 (C : Cosmology) return Real;
   function Onu0 (C : Cosmology) return Real;
   function Ok0 (C : Cosmology) return Real;
   function De (C : Cosmology) return Dark_Energy;
   function Dark_Energy_Term (C : Cosmology; A : Real) return Real;
   function Scaled_E2 (C : Cosmology; A : Real) return Real;
   function Check
     (Name : String; X : Real; Positive : Boolean := False) return Error;
   function Value (X : Real) return Result;
   --  Dimensionless integral; fixed stack, 250 intervals, 31 waiting slots.
   --  Nonfinite samples give No_Value; exhausted limits give No_Convergence.
   function Integrate
     (F : not null access function (X : Real) return Real; Lo, Hi : Real)
      return Result;
   --  Integral of F over [0, Hi] where F (S) is like S ** Beta at 0,
   --  -1 < Beta < 0. The change S = U ** K, K = 1 / (Beta + 1), removes
   --  the singularity.
   function Integrate_Power_Tail
     (F : not null access function (X : Real) return Real; Hi, Beta : Real)
      return Result;
private
   type Cosmology is record
      H, Om, Ode, Og, Onu, Ok : Real := 0.0;
      Dark                    : Dark_Energy;
   end record;
   function H0 (C : Cosmology) return Real
   is (C.H);
   function Om0 (C : Cosmology) return Real
   is (C.Om);
   function Ode0 (C : Cosmology) return Real
   is (C.Ode);
   function Ogamma0 (C : Cosmology) return Real
   is (C.Og);
   function Onu0 (C : Cosmology) return Real
   is (C.Onu);
   function Ok0 (C : Cosmology) return Real
   is (C.Ok);
   function De (C : Cosmology) return Dark_Energy
   is (C.Dark);
end Ricemath_Cosmo.Model;
