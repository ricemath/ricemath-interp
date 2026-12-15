with Ricemath_Interp.Cubic;
with Ricemath_Interp.Float_Ops;
with Ricemath_Interp.Spline;

package body Ricemath_Interp.Bicubic
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Cub is new Ricemath_Interp.Cubic (Real, Grids);
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package S is new Ricemath_Interp.Spline (Real, Grids);
   function Check (X, Y, Z : Vector) return Check_Result is
      R : Check_Result := Check_Grid ("x", X, 2);
   begin
      if R.Ok then
         R := Check_Grid ("y", Y, 2);
      end if;
      if R.Ok then
         R := Check_Values ("z", Z, X'Length * Y'Length);
      end if;
      return R;
   end Check;
   procedure Solve
     (Axis, Line : Vector;
      Scratch, D : in out Vector;
      Result     : out Check_Result) is
   begin
      S.Cubic_Spline_Slopes
        (Axis,
         Line,
         S.End_Condition'(Not_A_Knot, 0.0, 0.0),
         Scratch,
         D,
         Result);
      if not Result.Ok then
         Result := (False, (Out_Of_Range, To_Text ("slopes")));
      end if;
   end Solve;
   procedure Bicubic_Slopes
     (X, Y, Z      : Vector;
      Work, Slopes : in out Vector;
      Result       : out Check_Result)
   is
      NX : constant Natural := X'Length;
      NY : constant Natural := Y'Length;
      N  : constant Natural := NX * NY;
      M  : constant Natural := Natural'Max (NX, NY);
      F  : constant Natural := Slopes'First;
      W  : constant Natural := Work'First;
   begin
      Result := Check (X, Y, Z);
      if not Result.Ok then
         return;
      end if;
      if Slopes'Length /= 3 * N then
         Result :=
           (False,
            (Length_Mismatch, To_Text ("slopes"), 3 * N, Slopes'Length));
         return;
      end if;
      if Work'Length < 3 * M then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("work"), 3 * M, Work'Length));
         return;
      end if;
      for J in 0 .. NY - 1 loop
         for I in 0 .. NX - 1 loop
            Work (W + I) := Z (Z'First + I * NY + J);
         end loop;
         Solve
           (X,
            Work (W .. W + NX - 1),
            Work (W + M .. W + 2 * M - 1),
            Work (W + 2 * M .. W + 2 * M + NX - 1),
            Result);
         if not Result.Ok then
            return;
         end if;
         for I in 0 .. NX - 1 loop
            Slopes (F + I * NY + J) := Work (W + 2 * M + I);
         end loop;
      end loop;
      for I in 0 .. NX - 1 loop
         Solve
           (Y,
            Z (Z'First + I * NY .. Z'First + (I + 1) * NY - 1),
            Work (W + M .. W + 2 * M - 1),
            Slopes (F + N + I * NY .. F + N + (I + 1) * NY - 1),
            Result);
         if not Result.Ok then
            return;
         end if;
         Solve
           (Y,
            Slopes (F + I * NY .. F + (I + 1) * NY - 1),
            Work (W + M .. W + 2 * M - 1),
            Slopes (F + 2 * N + I * NY .. F + 2 * N + (I + 1) * NY - 1),
            Result);
         if not Result.Ok then
            return;
         end if;
      end loop;
      if (for some Value of Slopes => not Ops.Is_Finite (Value)) then
         Result := (False, (Out_Of_Range, To_Text ("slopes")));
      end if;
   end Bicubic_Slopes;
   function Check_Evaluation
     (X, Y, Z, Slopes : Vector; P : Point; Rule : Extrapolate)
      return Check_Result
   is
      N : constant Natural := X'Length * Y'Length;
      R : Check_Result := Check (X, Y, Z);
   begin
      if R.Ok then
         R := Check_Values ("slopes", Slopes, 3 * N);
      end if;
      if not R.Ok then
         return R;
      end if;
      for Coordinate of P loop
         R := Check_Point ("p", Coordinate);
         if not R.Ok then
            return R;
         end if;
      end loop;
      if Rule = Error_Outside
        and then (P (0) not in X (X'First) .. X (X'Last)
                  or else P (1) not in Y (Y'First) .. Y (Y'Last))
      then
         return (False, (Kind => Outside_Grid));
      end if;
      return (Ok => True);
   end Check_Evaluation;
   function Bicubic
     (X, Y, Z, Slopes : Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation
   is
      N          : constant Natural := X'Length * Y'Length;
      F          : constant Natural := Slopes'First;
      R          : constant Check_Result :=
        Check_Evaluation (X, Y, Z, Slopes, P, Rule);
      I, J, A, B : Natural;
      type Edge_Values is array (0 .. 1, 0 .. 3) of Real;
      Edge       : Edge_Values;
      V, VX, G   : Cub.Triple;
   begin
      if not R.Ok then
         return (False, R.Err);
      end if;
      I := X'First + Find_Interval (X, P (0));
      J := Y'First + Find_Interval (Y, P (1));
      for K in 0 .. 1 loop
         A := (I - X'First) * Y'Length + J - Y'First + K;
         B := A + Y'Length;
         V :=
           Cub.Hermite_Local
             (X (I),
              X (I + 1),
              Z (Z'First + A),
              Z (Z'First + B),
              Slopes (F + A),
              Slopes (F + B),
              P (0));
         G :=
           Cub.Hermite_Local
             (X (I),
              X (I + 1),
              Slopes (F + N + A),
              Slopes (F + N + B),
              Slopes (F + 2 * N + A),
              Slopes (F + 2 * N + B),
              P (0));
         Edge (K, 0) := V (0);
         Edge (K, 1) := V (1);
         Edge (K, 2) := G (0);
         Edge (K, 3) := G (1);
      end loop;
      V :=
        Cub.Hermite_Local
          (Y (J),
           Y (J + 1),
           Edge (0, 0),
           Edge (1, 0),
           Edge (0, 2),
           Edge (1, 2),
           P (1));
      VX :=
        Cub.Hermite_Local
          (Y (J),
           Y (J + 1),
           Edge (0, 1),
           Edge (1, 1),
           Edge (0, 3),
           Edge (1, 3),
           P (1));
      if not Ops.Is_Finite (V (0))
        or else not Ops.Is_Finite (VX (0))
        or else not Ops.Is_Finite (V (1))
      then
         return (False, (Out_Of_Range, To_Text ("value")));
      end if;
      return (True, [V (0), VX (0), V (1)]);
   end Bicubic;
end Ricemath_Interp.Bicubic;
