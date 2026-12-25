--  Given exact cubic data, check weights, value and slope of the rational interpolant,
--  node values, the one-call form and invalid input (no reference file exists for this method).
with Ricemath_Interp.Rational;
separate (Grid_Tests)
procedure Check_Rational is
   package R is new Ricemath_Interp.Rational (Real, G);
   Wide : constant Boolean := Real'Machine_Mantissa > 24;
   Tol  : constant Real := (if Wide then 1.0E-8 else 2.0E-2);

   function F (T : Real) return Real is (1.0 + T * (-2.0 + T * (0.5 + T * 0.25)));
   function Fd (T : Real) return Real is (-2.0 + T * (1.0 + T * 0.75));

   X : constant Vector := [0.0, 0.3, 1.1, 1.5, 2.6, 3.0, 4.2];
   Y : Vector (X'Range);
   W : Vector (X'Range) := [others => 0.0];
   Res : Check_Result;

   procedure Close (Got, Want : Real; What : String) is
   begin
      Assert (abs (Got - Want) <= Tol, What & ": got" & Long_Float'Image (Long_Float (Got)));
   end Close;
begin
   for K in X'Range loop
      Y (K) := F (X (K));
   end loop;
   R.Floater_Hormann_Weights (X, 3, W, Res);
   Assert (Res.Ok, "weights");
   for T of Vector'[0.1, 0.77, 2.0, 3.9, 4.2, 5.0] loop
      declare
         V : constant R.Evaluation := R.Barycentric_Rational_Eval (X, Y, W, T, End_Piece);
         D : constant R.Evaluation :=
           R.Barycentric_Rational_Derivative (X, Y, W, T, End_Piece);
         W2 : Vector (X'Range);
         O : constant R.Evaluation := R.Floater_Hormann (X, Y, 3, W2, T, End_Piece);
      begin
         Assert (V.Ok and D.Ok and O.Ok, "evaluation failed");
         Close (V.Value, F (T), "value");
         Close (D.Value, Fd (T), "slope");
         Assert (O.Value = V.Value, "one call equals two calls");
      end;
   end loop;
   for K in X'Range loop
      declare
         V : constant R.Evaluation := R.Barycentric_Rational_Eval (X, Y, W, X (K));
         D : constant R.Evaluation := R.Barycentric_Rational_Derivative (X, Y, W, X (K));
      begin
         Assert (V.Ok and then V.Value = Y (K), "node value is exact");
         Assert (D.Ok, "node slope");
         Close (D.Value, Fd (X (K)), "node slope");
      end;
   end loop;
   --  Invalid input.
   R.Floater_Hormann_Weights (X, 7, W, Res);
   Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "d too large");
   R.Floater_Hormann_Weights (X, 1, W (0 .. 3), Res);
   Assert (not Res.Ok and then Res.Err.Kind = Buffer_Too_Short, "w too short");
   declare
      V : constant R.Evaluation := R.Barycentric_Rational_Eval (X, Y, W, 9.0);
   begin
      Assert (not V.Ok and then V.Err.Kind = Outside_Grid, "outside");
   end;
end Check_Rational;
