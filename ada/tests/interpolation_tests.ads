--  Given generated rows and Rust properties, check the Ada module results.
generic
   type Real is digits <>;
package Interpolation_Tests with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   --  Replay all four fixture routes and check properties and error order.
   procedure Run;
end Interpolation_Tests;
