with AUnit.Test_Cases;
with Cosmo_Tests;
package body Cosmo_Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Case_Access : constant AUnit.Test_Cases.Test_Case_Access :=
        new Cosmo_Tests.Test_Case;
   begin
      S.Add_Test (Case_Access);
      return S;
   end Suite;
end Cosmo_Suite;
