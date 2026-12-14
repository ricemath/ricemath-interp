with AUnit.Test_Fixtures;

package Ricemath_Interp_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Test_Version (F : in out Fixture);
   procedure Test_Messages (F : in out Fixture);
   procedure Test_Float (F : in out Fixture);
   procedure Test_Long_Float (F : in out Fixture);
end Ricemath_Interp_Tests;
