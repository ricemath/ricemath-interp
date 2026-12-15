with Ada.Unchecked_Conversion;
with Interfaces;

package body Replay is

   use type Interfaces.Unsigned_64;

   function Bits is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function Same_Bits (A, B : Long_Float) return Boolean
   is (Bits (A) = Bits (B));

   function Near
     (Y, O, K, Eps, Scale : Long_Float; Worst : in out Long_Float)
      return Boolean
   is
      Bound : constant Long_Float := K * Eps * Scale;
      Err   : constant Long_Float := abs (Y - O);
      Ratio : constant Long_Float :=
        (if Bound > 0.0 then Err / Bound
         elsif Err = 0.0 then 0.0
         else Long_Float'Last);
   begin
      if Ratio > Worst then
         Worst := Ratio;
      end if;
      return Y = Y and then abs Y <= Long_Float'Last and then Err <= Bound;
   end Near;

   function Scaled_Ok
     (Scaled, Base, Factor, Eps, Scale : Long_Float) return Boolean
   is
   begin
      return abs (Scaled - Base * Factor)
        <= 4.0 * Eps * Scale * Long_Float'Max (Factor, 1.0);
   end Scaled_Ok;

end Replay;
