with Cosmo_Tests;
package body Cosmo_Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Cosmo_Tests.Test_Case);
      return S;
   end Suite;
end Cosmo_Suite;
