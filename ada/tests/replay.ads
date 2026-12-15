--  Comparison rules of the replay of a fixture (test code), as in
--  tests/common/mod.rs of the Rust crate.

package Replay is

   --  True when Y is finite and |Y - O| <= K * Eps * Scale. When the bound is
   --  zero, only an equal value passes. Ratio gets the largest of its value
   --  and |Y - O| / (K * Eps * Scale), as the Rust helper does.
   function Near
     (Y, O, K, Eps, Scale : Long_Float; Worst : in out Long_Float)
      return Boolean;

   --  True when the two values have the same bits (a NaN equals a NaN).
   function Same_Bits (A, B : Long_Float) return Boolean;

   --  The route P rule: Scaled is within 4 Eps Scale max (Factor, 1) of
   --  Base * Factor.
   function Scaled_Ok
     (Scaled, Base, Factor, Eps, Scale : Long_Float) return Boolean;

end Replay;
