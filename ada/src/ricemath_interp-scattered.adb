with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Scattered
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Eps : constant Real := 2.0**(1 - Real'Machine_Mantissa);

   --  The u32::MAX of the Rust crate for an estimate that is not finite.
   Huge_Log : constant Long_Long_Integer := 4_294_967_295;

   function Fail (E : Error) return Check_Result
   is (False, E);

   function RBF_Tail_Len (K : Kernel; Dim : Natural) return Natural
   is (case K is
         when Thin_Plate | Cubic => Dim + 1,
         when Multiquadric       => 1,
         when Gaussian           => 0);

   function RBF_Coef_Len (K : Kernel; Dim, N : Natural) return Natural
   is (N + RBF_Tail_Len (K, Dim));

   function RBF_Work_Len (K : Kernel; Dim, N : Natural) return Natural
   is (RBF_Coef_Len (K, Dim, N) * RBF_Coef_Len (K, Dim, N));

   function Dist2
     (A : Vector; AI : Natural; B : Vector; BI : Natural; Dim : Natural)
      return Real
   is
      Acc : Real := 0.0;
      D   : Real;
   begin
      for K in 0 .. Dim - 1 loop
         D := A (A'First + AI * Dim + K) - B (B'First + BI * Dim + K);
         Acc := Ops.Mul_Add (D, D, Acc);
      end loop;
      return Acc;
   end Dist2;

   function Phi (K : Kernel; R2, Shape : Real) return Real is
   begin
      case K is
         when Thin_Plate   =>
            return (if R2 > 0.0 then 0.5 * R2 * Fn.Log (R2) else 0.0);

         when Cubic        =>
            return R2 * Ops.Sqrt (R2);

         when Gaussian     =>
            return Fn.Exp (-(Shape * Shape * R2));

         when Multiquadric =>
            return Ops.Sqrt (Ops.Mul_Add (Shape * Shape, R2, 1.0));
      end case;
   end Phi;

   --  The tail term T of the point I: 1, then the coordinates.
   function Basis (Q : Vector; QI, Dim, T : Natural) return Real
   is (if T = 0
       then 1.0
       elsif T - 1 < Dim
       then Q (Q'First + QI * Dim + T - 1)
       else 0.0);

   function Check_Points (Dim : Natural; Pts, Y : Vector) return Check_Result
   is
   begin
      if Dim < 1 or else Dim > 3 then
         return
           Fail
             ((Invalid_Input,
               To_Text ("dim"),
               To_Text ("the dimension must be 1, 2 or 3")));
      end if;
      if Y'Length = 0 then
         return Fail ((Too_Few_Points, To_Text ("y"), 0, 1));
      end if;
      if Pts'Length /= Y'Length * Dim then
         return
           Fail
             ((Length_Mismatch, To_Text ("pts"), Y'Length * Dim, Pts'Length));
      end if;
      for I in Pts'Range loop
         if not Ops.Is_Finite (Pts (I)) then
            return Fail ((Not_Finite, To_Text ("pts"), I - Pts'First));
         end if;
      end loop;
      for I in Y'Range loop
         if not Ops.Is_Finite (Y (I)) then
            return Fail ((Not_Finite, To_Text ("y"), I - Y'First));
         end if;
      end loop;
      return (Ok => True);
   end Check_Points;

   function Check_Shape (K : Kernel; Shape : Real) return Check_Result
   is (if (K = Gaussian or else K = Multiquadric)
         and then not (Ops.Is_Finite (Shape) and then Shape > 0.0)
       then
         Fail
           ((Invalid_Input,
             To_Text ("shape"),
             To_Text ("must be finite and greater than 0")))
       else (Ok => True));

   function Idx (W, NN, I, J : Natural) return Natural
   is (W + I * NN + J);

   --  Private helpers of RBF_Fit, in the same order of calculation.
   procedure Check_Fit_Inputs
     (K                : Kernel;
      Dim              : Natural;
      Pts, Y           : Vector;
      Shape, Smoothing : Real;
      Work, Coef       : Vector;
      Result           : out Check_Result)
   is
      N    : constant Natural := Y'Length;
      NN   : constant Natural := N + RBF_Tail_Len (K, Dim);
      Same : Boolean;
   begin
      Result := Check_Points (Dim, Pts, Y);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Shape (K, Shape);
      if not Result.Ok then
         return;
      end if;
      if not (Ops.Is_Finite (Smoothing) and then Smoothing >= 0.0) then
         Result :=
           Fail
             ((Invalid_Input,
               To_Text ("smoothing"),
               To_Text ("must be finite and 0 or more")));
         return;
      end if;
      if Coef'Length /= NN then
         Result := Fail ((Length_Mismatch, To_Text ("coef"), NN, Coef'Length));
         return;
      end if;
      if Work'Length < NN * NN then
         Result :=
           Fail ((Buffer_Too_Short, To_Text ("work"), NN * NN, Work'Length));
         return;
      end if;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            Same := True;
            for D in 0 .. Dim - 1 loop
               Same :=
                 Same
                 and then Pts (Pts'First + I * Dim + D)
                          = Pts (Pts'First + J * Dim + D);
            end loop;
            if Same then
               Result := Fail ((Duplicate_Points, I, J));
               return;
            end if;
         end loop;
      end loop;
   end Check_Fit_Inputs;

   procedure Fill_System
     (K                : Kernel;
      Dim              : Natural;
      Pts, Y           : Vector;
      Shape, Smoothing : Real;
      Work             : in out Vector;
      Coef             : in out Vector)
   is
      N  : constant Natural := Y'Length;
      NN : constant Natural := N + RBF_Tail_Len (K, Dim);
      W  : constant Natural := Work'First;
      C  : constant Natural := Coef'First;
   begin
      for I in 0 .. NN - 1 loop
         for J in 0 .. NN - 1 loop
            if I < N and then J < N then
               Work (Idx (W, NN, I, J)) :=
                 Phi (K, Dist2 (Pts, I, Pts, J, Dim), Shape);
               if I = J then
                  Work (Idx (W, NN, I, J)) :=
                    Work (Idx (W, NN, I, J)) + Smoothing;
               end if;
            elsif I < N then
               Work (Idx (W, NN, I, J)) := Basis (Pts, I, Dim, J - N);
            elsif J < N then
               Work (Idx (W, NN, I, J)) := Basis (Pts, J, Dim, I - N);
            else
               Work (Idx (W, NN, I, J)) := 0.0;
            end if;
         end loop;
      end loop;
      for I in 0 .. NN - 1 loop
         Coef (C + I) := (if I < N then Y (Y'First + I) else 0.0);
      end loop;
   end Fill_System;

   procedure Eliminate
     (Work, Coef : in out Vector;
      NN         : Natural;
      Big, Small : in out Real;
      Singular   : out Boolean)
   is
      W                     : constant Natural := Work'First;
      C                     : constant Natural := Coef'First;
      Best_Abs, F, Pivot, S : Real;
      Best                  : Natural;
   begin
      Singular := False;
      for Col in 0 .. NN - 1 loop
         Best := Col;
         Best_Abs := 0.0;
         for R in Col .. NN - 1 loop
            if Ops.Abs_Of (Work (Idx (W, NN, R, Col))) > Best_Abs then
               Best_Abs := Ops.Abs_Of (Work (Idx (W, NN, R, Col)));
               Best := R;
            end if;
         end loop;
         if Ops.Is_NaN (Best_Abs) or else Best_Abs <= 0.0 then
            Singular := True;
            exit;
         end if;
         if Best /= Col then
            for X in 0 .. NN - 1 loop
               S := Work (Idx (W, NN, Col, X));
               Work (Idx (W, NN, Col, X)) := Work (Idx (W, NN, Best, X));
               Work (Idx (W, NN, Best, X)) := S;
            end loop;
            S := Coef (C + Col);
            Coef (C + Col) := Coef (C + Best);
            Coef (C + Best) := S;
         end if;
         Big := Real'Max (Big, Best_Abs);
         Small := Real'Min (Small, Best_Abs);
         Pivot := Work (Idx (W, NN, Col, Col));
         for R in Col + 1 .. NN - 1 loop
            F := Work (Idx (W, NN, R, Col)) / Pivot;
            for X in Col .. NN - 1 loop
               Work (Idx (W, NN, R, X)) :=
                 Ops.Mul_Add
                   (-F, Work (Idx (W, NN, Col, X)), Work (Idx (W, NN, R, X)));
            end loop;
            Coef (C + R) := Ops.Mul_Add (-F, Coef (C + Col), Coef (C + R));
         end loop;
      end loop;
   end Eliminate;

   procedure Back_Substitute
     (Work : Vector; Coef : in out Vector; NN : Natural)
   is
      W : constant Natural := Work'First;
      C : constant Natural := Coef'First;
      S : Real;
   begin
      for I in reverse 0 .. NN - 1 loop
         S := Coef (C + I);
         for X in I + 1 .. NN - 1 loop
            S := Ops.Mul_Add (-Work (Idx (W, NN, I, X)), Coef (C + X), S);
         end loop;
         Coef (C + I) := S / Work (Idx (W, NN, I, I));
      end loop;
   end Back_Substitute;

   procedure RBF_Fit
     (K                : Kernel;
      Dim              : Natural;
      Pts, Y           : Vector;
      Shape, Smoothing : Real;
      Work, Coef       : in out Vector;
      Condition        : out Real;
      Result           : out Check_Result)
   is
      N                 : constant Natural := Y'Length;
      NN                : constant Natural := N + RBF_Tail_Len (K, Dim);
      Big, Small, Ratio : Real;
      Singular          : Boolean;
   begin
      Condition := 0.0;
      Check_Fit_Inputs (K, Dim, Pts, Y, Shape, Smoothing, Work, Coef, Result);
      if not Result.Ok then
         return;
      end if;
      Fill_System (K, Dim, Pts, Y, Shape, Smoothing, Work, Coef);
      Big := 0.0;
      Small := Real'Last;
      Eliminate (Work, Coef, NN, Big, Small, Singular);
      if Singular then
         Result := Fail ((Kind => Ill_Conditioned, IC_Log10 => Huge_Log));
         return;
      end if;
      Back_Substitute (Work, Coef, NN);
      Ratio := Big / Small;
      if not (Ops.Is_Finite (Ratio) and then Ratio * Eps < 0.01) then
         declare
            V : Long_Float := Ops.To_F64 (Ratio);
            L : Long_Long_Integer := 0;
         begin
            if Ops.Is_Finite (Ratio) then
               while V >= 10.0 loop
                  V := V / 10.0;
                  L := L + 1;
               end loop;
            else
               L := Huge_Log;
            end if;
            Result := Fail ((Kind => Ill_Conditioned, IC_Log10 => L));
         end;
         return;
      end if;
      for V of Coef loop
         if not Ops.Is_Finite (V) then
            Result := Fail ((Out_Of_Range, To_Text ("coef")));
            return;
         end if;
      end loop;
      Condition := Ratio;
      Result := (Ok => True);
   end RBF_Fit;

   function RBF_Value
     (K : Kernel; Dim : Natural; Pts, Coef : Vector; Shape : Real; P : Vector)
      return Scalar_Result
   is
      M : constant Natural := RBF_Tail_Len (K, Dim);
      N : constant Integer := Coef'Length - M;
      R : Check_Result;
      S : Real := 0.0;
      Q : Check_Result;
   begin
      if Dim < 1 or else Dim > 3 then
         return
           (False,
            (Invalid_Input,
             To_Text ("dim"),
             To_Text ("the dimension must be 1, 2 or 3")));
      end if;
      R := Check_Shape (K, Shape);
      if not R.Ok then
         return (False, R.Err);
      end if;
      if N <= 0 then
         return
           (False,
            (Invalid_Input,
             To_Text ("coef"),
             To_Text ("too short for the kernel")));
      end if;
      if Pts'Length /= N * Dim then
         return
           (False, (Length_Mismatch, To_Text ("pts"), N * Dim, Pts'Length));
      end if;
      if P'Length /= Dim then
         return (False, (Length_Mismatch, To_Text ("p"), Dim, P'Length));
      end if;
      for T of P loop
         Q := Check_Point ("p", T);
         if not Q.Ok then
            return (False, Q.Err);
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         S :=
           Ops.Mul_Add
             (Coef (Coef'First + I),
              Phi (K, Dist2 (P, 0, Pts, I, Dim), Shape),
              S);
      end loop;
      for T in 0 .. M - 1 loop
         S := Ops.Mul_Add (Coef (Coef'First + N + T), Basis (P, 0, Dim, T), S);
      end loop;
      if not Ops.Is_Finite (S) then
         return (False, (Out_Of_Range, To_Text ("value")));
      end if;
      return (True, S);
   end RBF_Value;

   function IDW_Value
     (Dim : Natural; Pts, Y : Vector; Power : Natural; P : Vector)
      return Scalar_Result
   is
      R                            : Check_Result :=
        Check_Points (Dim, Pts, Y);
      Dmin, D, Ratio, Wt, Num, Den : Real;
      At_I                         : Natural := 0;
   begin
      if not R.Ok then
         return (False, R.Err);
      end if;
      if Power = 0 then
         return
           (False,
            (Invalid_Input, To_Text ("power"), To_Text ("must be 1 or more")));
      end if;
      if P'Length /= Dim then
         return (False, (Length_Mismatch, To_Text ("p"), Dim, P'Length));
      end if;
      for T of P loop
         R := Check_Point ("p", T);
         if not R.Ok then
            return (False, R.Err);
         end if;
      end loop;
      Dmin := Real'Last;
      for I in 0 .. Y'Length - 1 loop
         D := Ops.Sqrt (Dist2 (P, 0, Pts, I, Dim));
         if not Ops.Is_Finite (D) then
            return (False, (Out_Of_Range, To_Text ("value")));
         end if;
         if D < Dmin then
            Dmin := D;
            At_I := I;
         end if;
      end loop;
      if Dmin <= 0.0 then
         return (True, Y (Y'First + At_I));
      end if;
      Num := 0.0;
      Den := 0.0;
      for I in 0 .. Y'Length - 1 loop
         Ratio := Dmin / Ops.Sqrt (Dist2 (P, 0, Pts, I, Dim));
         Wt := 1.0;
         for Unused in 1 .. Power loop
            Wt := Wt * Ratio;
         end loop;
         Num := Ops.Mul_Add (Wt, Y (Y'First + I), Num);
         Den := Den + Wt;
      end loop;
      if not Ops.Is_Finite (Num / Den) then
         return (False, (Out_Of_Range, To_Text ("value")));
      end if;
      return (True, Num / Den);
   end IDW_Value;
end Ricemath_Interp.Scattered;
