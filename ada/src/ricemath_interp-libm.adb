--  Ports of sqrt, sqrtf, fma and fmaf.
--
--  The fma code follows the generic algorithms of the Rust crate "libm"
--  0.2.16 (src/math/generic/fma.rs and fma_wide.rs), which come from musl.
--  The crate libm is under the MIT licence:
--  Copyright (c) the libm authors; Copyright (c) the musl authors.
--  Permission is granted, free of charge, to use, copy, modify and
--  distribute this software, if this notice stays in all copies. The
--  software has no warranty. The full text is in the MIT licence of libm.
--
--  The sqrt code is an exact integer square root with one rounding. Sqrt is
--  correctly rounded in IEEE 754, so it gives the bits of libm.

with Ada.Unchecked_Conversion;
with Interfaces; use Interfaces;

package body Ricemath_Interp.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit conversion.
is

   type U128 is mod 2**128;

   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   Sig_Bits  : constant := 52;
   Exp_Bias  : constant := 1023;
   Exp_Sat   : constant := 2047;
   Sig_Mask  : constant Unsigned_64 := 2**Sig_Bits - 1;
   Quiet_NaN : constant Unsigned_64 := 16#7FF8_0000_0000_0000#;
   Unbias    : constant := Exp_Bias + Sig_Bits + 1;
   Zero_Inf  : constant := Exp_Sat - Unbias;

   function Bit_Length (V : U128) return Natural is
      T : U128 := V;
      N : Natural := 0;
   begin
      while T /= 0 loop
         T := T / 2;
         N := N + 1;
      end loop;
      return N;
   end Bit_Length;

   function To_Real (V : Unsigned_64) return Long_Float
   is (Long_Float (Long_Long_Integer (V)));

   --  Sqrt ----------------------------------------------------------------

   function Isqrt (Value : U128) return U128 is
      N   : U128 := Value;
      Res : U128 := 0;
      Bit : U128 := 2**126;
   begin
      while Bit > N loop
         Bit := Bit / 4;
      end loop;
      while Bit /= 0 loop
         if N >= Res + Bit then
            N := N - (Res + Bit);
            Res := Res / 2 + Bit;
         else
            Res := Res / 2;
         end if;
         Bit := Bit / 4;
      end loop;
      return Res;
   end Isqrt;

   function Sqrt (X : Long_Float) return Long_Float is
   begin
      if X /= X or else X = 0.0 or else X > Long_Float'Last then
         return X;
      elsif X < 0.0 then
         return From_Bits (Quiet_NaN);
      end if;
      declare
         Frac : constant Long_Float := Long_Float'Fraction (X);
         M    : U128 :=
           U128 (Long_Long_Integer (Long_Float'Scaling (Frac, 53)));
         E    : Integer := Long_Float'Exponent (X) - 53;
      begin
         if E mod 2 /= 0 then
            M := M * 2;
            E := E - 1;
         end if;
         declare
            N      : constant U128 := M * 2**72;
            R      : constant U128 := Isqrt (N);
            Sticky : constant Boolean := R * R /= N;
            K      : constant Natural := Bit_Length (R) - 53;
            Q      : U128 := R / 2**K;
            Rest   : constant U128 := R mod 2**K;
            Half   : constant U128 := 2**(K - 1);
         begin
            if Rest > Half
              or else (Rest = Half and then (Sticky or else Q mod 2 = 1))
            then
               Q := Q + 1;
            end if;
            return
              Long_Float'Scaling
                (Long_Float (Long_Long_Integer (Q)), E / 2 - 36 + K);
         end;
      end;
   end Sqrt;

   function Sqrtf (X : Float) return Float is
   begin
      --  A double rounding is exact for sqrt: 53 >= 2 * 24 + 2.
      return Float (Sqrt (Long_Float (X)));
   end Sqrtf;

   --  Fma, f64 ------------------------------------------------------------

   type Norm is record
      M   : Unsigned_64;
      E   : Integer;
      Neg : Boolean;
   end record;

   function Exp_Field (Bits : Unsigned_64) return Integer
   is (Integer (Shift_Right (Bits, Sig_Bits) and Exp_Sat));

   function Normal (X : Long_Float) return Norm is
      Bits : Unsigned_64 := To_Bits (X);
      E    : Integer := Exp_Field (Bits);
      Neg  : constant Boolean := Shift_Right (Bits, 63) /= 0;
   begin
      if E = 0 then
         --  Normalize a subnormal value by a multiplication.
         Bits := To_Bits (Long_Float'Scaling (X, 63));
         E := Exp_Field (Bits);
         E := (if E = 0 then 2**11 else E - 63);
      end if;
      return
        (M   => Shift_Left ((Bits and Sig_Mask) or 2**Sig_Bits, 1),
         E   => E - Unbias,
         Neg => Neg);
   end Normal;

   --  Shift Z into line with the product R (exponent E). Z gets the aligned
   --  value, R and E may change. The sticky bit goes in the lowest bit.
   procedure Align
     (Nz : Norm; R : in out U128; E : in out Integer; Z : out U128)
   is
      D : Integer := Nz.E - E;
      M : constant U128 := U128 (Nz.M);
   begin
      if D > 0 then
         if D < 64 then
            Z := M * 2**D;
            return;
         end if;
         Z := M * 2**64;
         D := D - 64;
         E := Nz.E - 64;
         if D = 0 then
            null;
         elsif D < 64 then
            R := R / 2**D or (if R mod 2**D /= 0 then 1 else 0);
         else
            R := 1;
         end if;
      else
         D := -D;
         if D = 0 then
            Z := M;
         elsif D < 64 then
            Z := M / 2**D or (if M mod 2**D /= 0 then 1 else 0);
         else
            Z := 1;
         end if;
      end if;
   end Align;

   function Finish (T : U128; E : Integer; Neg : Boolean) return Long_Float is
      L       : constant Natural := Bit_Length (T);
      Hi      : U128;
      Ex      : Integer := E;
      R, C    : Long_Float;
      Sign    : constant Long_Float := (if Neg then -1.0 else 1.0);
      Max_Pow : constant := 63 + Exp_Bias;
   begin
      if L > 63 then
         Hi := T / 2**(L - 63) or (if T mod 2**(L - 63) /= 0 then 1 else 0);
         Ex := Ex + L - 63;
      else
         Hi := T * 2**(63 - L);
         Ex := Ex - (63 - L);
      end if;
      R := Sign * To_Real (Unsigned_64 (Hi));
      if Ex < -(Max_Pow - 2) then
         if Ex = -(Max_Pow - 1) then
            C := Sign * 2.0**63;
            if R = C then
               return Sign * Long_Float'Scaling (1.0, -1022);
            elsif Hi mod 2**11 /= 0 then
               --  Add a top bit, so the one lost bit cannot round twice.
               R := Sign * To_Real (Unsigned_64 (Hi / 2 or Hi mod 2 or 2**62));
               R := 2.0 * R - C;
            end if;
         else
            R :=
              Sign
              * To_Real
                  (Unsigned_64
                     ((Hi / 2**10 or (if Hi mod 2**10 /= 0 then 1 else 0))
                      * 2**10));
         end if;
      end if;
      return Long_Float'Scaling (R, Ex);
   end Finish;

   function Fma (X, Y, Z : Long_Float) return Long_Float is
      Nx  : constant Norm := Normal (X);
      Ny  : constant Norm := Normal (Y);
      Nz  : constant Norm := Normal (Z);
      R   : U128;
      E   : Integer;
      Zv  : U128;
      Neg : Boolean;
   begin
      if Nx.E >= Zero_Inf or else Ny.E >= Zero_Inf then
         return X * Y + Z;
      elsif Nz.E >= Zero_Inf then
         return (if Nz.E > Zero_Inf then X * Y else Z);
      end if;
      R := U128 (Nx.M) * U128 (Ny.M);
      E := Nx.E + Ny.E;
      Align (Nz, R, E, Zv);
      Neg := Nx.Neg /= Ny.Neg;
      if Neg = Nz.Neg then
         R := R + Zv;
      elsif R >= Zv then
         R := R - Zv;
      else
         R := Zv - R;
         Neg := not Neg;
      end if;
      if R = 0 then
         return X * Y + Z;
      end if;
      return Finish (R, E, Neg);
   end Fma;

   --  Fma, f32: the f64 type is wide enough, if no double rounding occurs.

   function Fmaf (X, Y, Z : Float) return Float is
      Xy     : constant Long_Float := Long_Float (X) * Long_Float (Y);
      Zb     : constant Long_Float := Long_Float (Z);
      Result : constant Long_Float := Xy + Zb;
      Ui     : Unsigned_64 := To_Bits (Result);
      Excess : constant Unsigned_64 := Ui and (2**29 - 1);
      Neg    : constant Boolean := Shift_Right (Ui, 63) /= 0;
      Err    : Long_Float;
   begin
      if Excess /= 2**28
        or else Exp_Field (Ui) = Exp_Sat
        or else (Result - Xy = Zb and then Result - Zb = Xy)
      then
         return Float (Result);
      end if;
      Err := (if Neg = (Zb > Xy) then Xy - Result + Zb else Zb - Result + Xy);
      Ui := (if Neg = (Err < 0.0) then Ui + 1 else Ui - 1);
      return Float (From_Bits (Ui));
   end Fmaf;

end Ricemath_Interp.Libm;
