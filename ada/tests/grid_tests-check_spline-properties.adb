--  Given smooth spline data, derivatives are continuous and end conditions hold.
separate (Grid_Tests.Check_Spline)
procedure Properties is
   --  Given a cubic, all three compatible end conditions reproduce its curve.
   procedure Polynomial is
      function Value (T : Real) return Real is
        (1.0 - T + T * T / 2.0 + T * T * T / 4.0);
      function Derivative (T : Real) return Real is (-1.0 + T + 0.75 * T * T);
      function Curvature (T : Real) return Real is (1.0 + 1.5 * T);
      X : constant Vector := [-1.0, -0.5, 0.0, 0.25, 1.0, 2.0];
      Y, D : Vector (X'Range);
      Work : Vector (10 .. 15) := [others => 0.0];
      Ends : constant array (0 .. 2) of S.End_Condition :=
        [(Not_A_Knot, 0.0, 0.0),
         (Clamped, Derivative (X (0)), Derivative (X (5))),
         (Second_Derivative, Curvature (X (0)), Curvature (X (5)))];
      R : Check_Result;
      Values : Cub.Triple;
      T : Real;
      Bound : constant Real := 64.0 * C.Epsilon * 4.0;
   begin
      for I in X'Range loop
         Y (I) := Value (X (I));
      end loop;
      for E of Ends loop
         S.Cubic_Spline_Slopes (X, Y, E, Work, D, R);
         Assert (R.Ok, "polynomial slopes");
         for I in X'Range loop
            Assert (abs (D (I) - Derivative (X (I))) <= Bound, "polynomial derivative");
         end loop;
         for K in 0 .. 32 loop
            T := -1.0 + 3.0 * Real (K) / 32.0;
            Cub.Eval (X, Y, D, T, Error_Outside, Values, R);
            Assert (R.Ok and then abs (Values (0) - Value (T)) <= Bound,
                    "polynomial value");
         end loop;
      end loop;
   end Polynomial;

   --  Given a fixture curve, C2 holds at each join and periodic ends agree.
   procedure Continuity (X, Y : Vector; Item, Extra : String) is
      D : Vector (X'Range) := [others => 0.0];
      Work : Vector (0 .. 2 * X'Length) := [others => 0.0];
      R : Check_Result;
      Left, Right : Cub.Triple;
      Min_H : Real := Real'Last;
      Scale : Real := 0.0;
      Tol : constant Real := 2.0 ** (-30);
      End_Tol : constant Real := 2.0 ** (-40);
   begin
      if Item = "spline_periodic" then
         P.Periodic_Spline_Slopes (X, Y, Work, D, R);
      else
         S.Cubic_Spline_Slopes
           (X, Y, Condition (Item, Extra), Work, D, R);
      end if;
      Assert (R.Ok, "continuity slopes");
      for I in 1 .. X'Last - 1 loop
         Cub.Eval (X (I - 1 .. I), Y (I - 1 .. I), D (I - 1 .. I),
                   X (I), Error_Outside, Left, R);
         Assert (R.Ok, "left piece");
         Cub.Eval (X (I .. I + 1), Y (I .. I + 1), D (I .. I + 1),
                   X (I), Error_Outside, Right, R);
         Assert (R.Ok and then abs (Left (2) - Right (2)) <=
                   Tol * Real'Max (abs Left (2), abs Right (2)), "C2 at join");
      end loop;
      Cub.Eval (X, Y, D, X (X'First), Error_Outside, Left, R);
      Assert (R.Ok, "left endpoint");
      Cub.Eval (X, Y, D, X (X'Last), Error_Outside, Right, R);
      Assert (R.Ok, "right endpoint");
      if Item = "spline_periodic" then
         Assert (D (D'First) = D (D'Last), "periodic first derivative");
         Assert (abs (Left (2) - Right (2)) <=
                   Tol * Real'Max (abs Left (2), abs Right (2)), "periodic second derivative");
      elsif Item = "spline_natural" then
         for I in X'First .. X'Last - 1 loop
            Min_H := Real'Min (Min_H, X (I + 1) - X (I));
         end loop;
         for V of D loop
            Scale := Real'Max (Scale, abs V);
         end loop;
         Scale := Scale / Min_H;
         Assert (abs Left (2) <= End_Tol * Scale and abs Right (2) <= End_Tol * Scale,
                 "natural ends vanish");
      end if;
   end Continuity;

   procedure Fixture_Properties is
      Table : constant Fixture.Table := Fixture.Read ("../tests/fixtures/slopes" & Suffix);
      Count : Natural := 0;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         declare
            Item : constant String := Cell (Table, Row, "item");
            Name : constant String := Cell (Table, Row, "case");
         begin
            if (Item = "spline_periodic" and then
                  (Name = "02-sine" or Name = "03-uneven"))
              or else (Item in "spline_not_a_knot" | "spline_natural" |
                               "spline_clamped" | "spline_second"
                       and then Name (Name'First .. Name'First + 2) = "04-")
            then
               Continuity (List (Cell (Table, Row, "x")), List (Cell (Table, Row, "y")),
                           Item, Cell (Table, Row, "extra"));
               Count := Count + 1;
            end if;
         end;
      end loop;
      Assert (Count = 6, "continuity fixture count");
   end Fixture_Properties;
begin
   Polynomial;
   if Real'Machine_Mantissa = 53 then
      Fixture_Properties;
   end if;
end Properties;
