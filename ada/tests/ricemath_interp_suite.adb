with AUnit.Test_Caller;
with Ricemath_Interp_Tests;

package body Ricemath_Interp_Suite is

   package Caller is new AUnit.Test_Caller (Ricemath_Interp_Tests.Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create
        ("Version equals Cargo.toml", Ricemath_Interp_Tests.Test_Version'Access));
      S.Add_Test (Caller.Create
        ("Error texts equal the Rust Display text",
         Ricemath_Interp_Tests.Test_Messages'Access));
      S.Add_Test (Caller.Create
        ("Constants for Float", Ricemath_Interp_Tests.Test_Float'Access));
      S.Add_Test (Caller.Create
        ("Constants for Long_Float",
         Ricemath_Interp_Tests.Test_Long_Float'Access));
      return S;
   end Suite;

end Ricemath_Interp_Suite;
