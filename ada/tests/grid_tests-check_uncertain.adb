--  Replay of tests/uncertain_data/weights.tsv (influence weights, tolerance of the Rust test),
--  the hand cases of the Rust tests, properties of the uncertainty functions and invalid input.
with Ada.Text_IO;
with Ricemath_Interp.Spline;
with Ricemath_Interp.Cubic;
with Ricemath_Interp.Pchip;
with Ricemath_Interp.Akima;
with Ricemath_Interp.Uncertain;
separate (Grid_Tests)
procedure Check_Uncertain is
   package S is new Ricemath_Interp.Spline (Real, G);
   package Cu is new Ricemath_Interp.Cubic (Real, G);
   package P is new Ricemath_Interp.Pchip (Real, G);
   package Ak is new Ricemath_Interp.Akima (Real, G);
   package U is new Ricemath_Interp.Uncertain (Real, G, S, Cu, P, Ak);
   Wide : constant Boolean := Real'Machine_Mantissa > 24;
   Tol  : constant Real := (if Wide then 1.0E-12 else 1.0E-1);

   function Count (Str : String; Sep : Character) return Natural is
      N : Natural := 1;
   begin
      for C of Str loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   function Field (Str : String; Sep : Character; K : Positive) return String is
      First : Positive := Str'First;
      N     : Natural := 1;
   begin
      for I in Str'Range loop
         if Str (I) = Sep then
            if N = K then
               return Str (First .. I - 1);
            end if;
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      return Str (First .. Str'Last);
   end Field;

   function List (Str : String) return Vector is
      V : Vector (0 .. Count (Str, ';') - 1);
   begin
      for I in V'Range loop
         V (I) := Real (Long_Float'Value (Field (Str, ';', I + 1)));
      end loop;
      return V;
   end List;

   procedure Close (Got, Want : Real; Bound : Real; What : String) is
   begin
      Assert (abs (Got - Want) <= Bound, What & ": got" & Long_Float'Image (Long_Float (Got)));
   end Close;

   File : Ada.Text_IO.File_Type;
   Rows : Natural := 0;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/uncertain_data/weights.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            declare
               Name : constant String := Field (Line, ASCII.HT, 1);
               Vals : constant String := Field (Line, ASCII.HT, 2);
               X    : constant Vector := List (Field (Line, ASCII.HT, 3));
               XQ   : constant Real := Real (Long_Float'Value (Field (Line, ASCII.HT, 4)));
               Want : constant Vector := List (Field (Line, ASCII.HT, 5));
               V2   : constant Vector := (if Vals = "-" then [0.0, 0.0] else List (Vals));
               E    : constant S.End_Condition :=
                 (if Name = "not_a_knot" then (Not_A_Knot, 0.0, 0.0)
                  elsif Name = "natural" then (Natural_Spline, 0.0, 0.0)
                  elsif Name = "clamped" then (Clamped, V2 (0), V2 (1))
                  else (Second_Derivative, V2 (0), V2 (1)));
               Got  : Vector (0 .. X'Length - 1) := [others => 0.0];
               Work : Vector (0 .. 3 * X'Length - 1) := [others => 0.0];
               Res  : Check_Result;
            begin
               if Name = "linear" then
                  U.Influence_Weights_Linear (X, XQ, Got, Res);
               else
                  U.Influence_Weights_Cubic (X, E, XQ, Got, Work, Res);
               end if;
               Assert (Res.Ok, "weights " & Name);
               for K in Got'Range loop
                  Close (Got (K), Want (K), Tol * (1.0 + abs Want (K)), "weight " & Name);
               end loop;
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 60, "reference rows");

   --  Hand cases of the Rust test linear_hand_cases.
   declare
      X   : constant Vector := [0.0, 1.0];
      Y   : constant Vector := [10.0, 20.0];
      Uy  : constant Vector := [0.2, 0.2];
      V, Un, C : Real;
      Res : Check_Result;
   begin
      U.Linear_U_Xq (X, Y, Uy, 0.5, 0.0, V, Un, Res);
      Assert (Res.Ok and then V = 15.0, "linear value");
      Close (Un, 0.1414213562373095, 1.0E-6, "linear u");
      U.Covariance_Between_Linear (X, Uy, 0.25, 0.75, C, Res);
      Assert (Res.Ok, "covariance");
      Close (C, 0.015, 1.0E-6, "covariance value");
      declare
         Un2 : Real;
      begin
         U.Linear_U_Cov (X, Y, [0.04, 0.0, 0.0, 0.04], 0.5, V, Un2, Res);
         Assert (Res.Ok, "cov form");
         Close (Un2, Un, 1.0E-6, "cov form equals independent");
         U.Linear_U_Xq (X, Y, [0.0, 0.0], 0.5, 0.1, V, Un2, Res);
         Assert (Res.Ok, "xq form");
         Close (Un2, 1.0, 1.0E-5, "uncertain query point");
      end;
      --  Invalid input: the caller gets the error of the folder.
      U.Linear_U_Xq (X, Y, Uy, 2.5, 0.0, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Outside_Grid, "outside");
      U.Linear_U_Xq (X, Y, [0.2, -0.2], 0.5, 0.0, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "negative u_y");
      U.Linear_U_Xq (X, Y, Uy, 0.5, -1.0, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "negative u_xq");
      U.Linear_U_Cov (X, Y, [0.04, 0.0, 0.0], 0.5, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Length_Mismatch, "cov length");
      U.Linear_U_Cov (X, Y, [0.04, 0.0, 0.0, -0.04], 0.5, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "negative variance");
      U.Covariance_Between_Linear ([1.0, 1.0], Uy, 1.0, 1.0, C, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Not_Increasing, "grid");
   end;

   --  Cubic and slope-rule forms on a straight line and in covariance.
   declare
      X    : constant Vector := [0.0, 0.5, 1.25, 2.0, 3.0, 3.5, 5.0];
      N    : constant Natural := X'Length;
      Y    : Vector (X'Range);
      Uy   : constant Vector (X'Range) := [others => 0.1];
      Cov  : Vector (0 .. N * N - 1) := [others => 0.0];
      End1 : constant S.End_Condition := (Not_A_Knot, 0.0, 0.0);
      Work : Vector (0 .. 5 * N - 1) := [others => 0.0];
      W    : Vector (0 .. N - 1);
      V, Un, Un2, C : Real;
      Sw   : Boolean;
      Res  : Check_Result;
   begin
      for K in X'Range loop
         Y (K) := 2.0 * X (K) + 1.0;
         Cov (K * N + K) := 0.01;
      end loop;
      U.Cubic_U_Xq (X, Y, Uy, End1, 1.7, 0.0, Work, V, Un, Res);
      Assert (Res.Ok, "cubic_u_xq");
      Close (V, 4.4, 1.0E-4, "cubic straight line");
      U.Cubic_U_Cov (X, Y, Cov, End1, 1.7, Work, V, Un2, Res);
      Assert (Res.Ok, "cubic_u_cov");
      Close (Un2, Un, 1.0E-4, "cubic cov equals independent");
      U.Influence_Weights_Cubic (X, End1, 1.7, W, Work, Res);
      Assert (Res.Ok, "weights");
      U.Covariance_Between_Cubic (X, Uy, End1, 1.7, 1.7, Work, C, Res);
      Assert (Res.Ok, "covariance cubic");
      Close (C, Un * Un, 1.0E-4, "covariance equals variance");
      U.Pchip_U_Xq (X, Y, Uy, 1.7, 0.0, Work, V, Un, Sw, Res);
      Assert (Res.Ok and then not Sw, "pchip");
      Close (V, 4.4, 1.0E-4, "pchip straight line");
      U.Akima_U_Xq (X, Y, Uy, 1.7, 0.1, Work, V, Un, Sw, Res);
      Assert (Res.Ok and then not Sw, "akima");
      Close (V, 4.4, 1.0E-4, "akima straight line");
      --  Invalid input.
      U.Cubic_U_Xq (X, Y, Uy, End1, 1.7, 0.0, Work (0 .. 2), V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Buffer_Too_Short, "work too short");
      U.Cubic_U_Xq (X, Y, Uy, End1, 9.0, 0.0, Work, V, Un, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Outside_Grid, "cubic outside");
      U.Pchip_U_Xq (X, Y, Uy, 1.7, -0.1, Work, V, Un, Sw, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "pchip u_xq");
      U.Akima_U_Xq (X, Y, [0.1, 0.1], 1.7, 0.0, Work, V, Un, Sw, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Length_Mismatch, "akima u_y");
      U.Covariance_Between_Cubic (X, Uy, End1, 1.0, 9.0, Work, C, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Outside_Grid, "covariance outside");
   end;

   --  A slope rule that switches: the Rust test rule_switch_is_set_at_a_slope_rule_switch.
   declare
      X    : constant Vector := [0.0, 1.0, 2.0, 3.0];
      Y    : constant Vector := [0.0, 1.0, 1.0, 2.0];
      Work : Vector (0 .. 11) := [others => 0.0];
      V, Un : Real;
      Sw   : Boolean;
      Res  : Check_Result;
   begin
      U.Pchip_U_Xq (X, Y, [0.9, 0.9, 0.9, 0.9], 1.5, 0.0, Work, V, Un, Sw, Res);
      Assert (Res.Ok and then Sw, "rule switch set");
      U.Pchip_U_Xq (X, Y, [0.0, 0.0, 0.0, 0.0], 1.5, 0.0, Work, V, Un, Sw, Res);
      Assert (Res.Ok and then not Sw, "rule switch quiet");
   end;
end Check_Uncertain;
