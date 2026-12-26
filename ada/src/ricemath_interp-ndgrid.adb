with Ricemath_Interp.Cubic;
with Ricemath_Interp.Float_Ops;
with Ricemath_Interp.Spline;

package body Ricemath_Interp.Ndgrid
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Cub is new Ricemath_Interp.Cubic (Real, Grids);
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package S is new Ricemath_Interp.Spline (Real, Grids);

   Nak : constant S.End_Condition := (Not_A_Knot, 0.0, 0.0);

   Max_Axes : constant := 8;

   function Fail (E : Error) return Check_Result
   is (False, E);

   function Axis_Name (K : Natural) return String
   is ("axes[" & Character'Val (Character'Pos ('0') + K) & "]");

   --  The index of the first knot of axis K in Axes.
   function Start_Of
     (Axes : Vector; Counts : Count_Array; K : Natural) return Natural
   is
      First : Natural := Axes'First;
   begin
      for J in Counts'First .. K - 1 loop
         First := First + Counts (J);
      end loop;
      return First;
   end Start_Of;

   --  Checks the axes and Z; N is the number of values.
   procedure Check_Axes
     (Axes   : Vector;
      Counts : Count_Array;
      Z      : Vector;
      N      : out Natural;
      Result : out Check_Result)
   is
      Total : Natural := 0;
   begin
      N := 1;
      if Counts'Length < 1 or else Counts'Length > Max_Axes then
         Result :=
           Fail
             ((Invalid_Input,
               To_Text ("axes"),
               To_Text ("the number of axes must be from 1 to 8")));
         return;
      end if;
      for C of Counts loop
         if C > Natural'Last - Total then
            Result :=
              Fail
                ((Invalid_Input,
                  To_Text ("axes"),
                  To_Text ("the number of grid values is too large")));
            return;
         end if;
         Total := Total + C;
      end loop;
      if Total /= Axes'Length then
         Result :=
           Fail ((Length_Mismatch, To_Text ("axes"), Total, Axes'Length));
         return;
      end if;
      for K in 0 .. Counts'Length - 1 loop
         declare
            A : constant Natural := Start_Of (Axes, Counts, Counts'First + K);
            C : constant Natural := Counts (Counts'First + K);
         begin
            Result := Check_Grid (Axis_Name (K), Axes (A .. A + C - 1), 2);
            if not Result.Ok then
               return;
            end if;
            if N > Natural'Last / C then
               Result :=
                 Fail
                   ((Invalid_Input,
                     To_Text ("axes"),
                     To_Text ("the number of grid values is too large")));
               return;
            end if;
            N := N * C;
         end;
      end loop;
      Result := Check_Values ("z", Z, N);
   end Check_Axes;

   procedure Check_P (Dims : Natural; P : Vector; Result : out Check_Result) is
   begin
      Result := (Ok => True);
      if P'Length /= Dims then
         Result := Fail ((Length_Mismatch, To_Text ("p"), Dims, P'Length));
         return;
      end if;
      for T of P loop
         Result := Check_Point ("p", T);
         if not Result.Ok then
            return;
         end if;
      end loop;
   end Check_P;

   --  The coordinate to use on one axis and whether it was moved.
   procedure Place
     (X      : Vector;
      T0     : Real;
      Rule   : Outside_Rule;
      T      : out Real;
      Moved  : out Boolean;
      Result : out Check_Result) is
   begin
      T := T0;
      Moved := False;
      Result := (Ok => True);
      if T0 >= X (X'First) and then T0 <= X (X'Last) then
         return;
      end if;
      case Rule is
         when Outside_Error  =>
            Result := Fail ((Kind => Outside_Grid));

         when Outside_Extend =>
            null;

         when Outside_Edge   =>
            Moved := True;
            T := (if T0 < X (X'First) then X (X'First) else X (X'Last));
      end case;
   end Place;

   type Work_Array is array (0 .. 255) of Real;
   type Real_Axis_Array is array (0 .. Max_Axes - 1) of Real;
   type Moved_Array is array (0 .. Max_Axes - 1) of Boolean;

   --  Private helper of Core: the gradient, in the same order of calculation.
   procedure Gradient
     (Dims, Corners : Natural;
      Buf           : Work_Array;
      S_K, H        : Real_Axis_Array;
      Moved         : Moved_Array;
      Grad          : in out Vector;
      Result        : out Check_Result)
   is
      Work : Work_Array := [others => 0.0];
      Size : Natural;
      A, B : Real;
   begin
      Result := (Ok => True);
      for Want in 0 .. Dims - 1 loop
         Work (0 .. Corners - 1) := Buf (0 .. Corners - 1);
         Size := Corners;
         for K in 0 .. Dims - 1 loop
            Size := Size / 2;
            for C in 0 .. Size - 1 loop
               A := Work (C);
               B := Work (C + Size);
               if K /= Want then
                  Work (C) := A + S_K (K) * (B - A);
               elsif Moved (K) then
                  Work (C) := 0.0;
               else
                  Work (C) := (B - A) / H (K);
               end if;
            end loop;
         end loop;
         if not Ops.Is_Finite (Work (0)) then
            Result := Fail ((Out_Of_Range, To_Text ("value")));
            return;
         end if;
         Grad (Grad'First + Want) := Work (0);
      end loop;
   end Gradient;

   procedure Core
     (Axes      : Vector;
      Counts    : Count_Array;
      Z, P      : Vector;
      Rule      : Outside_Rule;
      Want_Grad : Boolean;
      Grad      : in out Vector;
      Value     : out Real;
      Result    : out Check_Result)
   is
      Dims                        : constant Natural := Counts'Length;
      N, Base, Corners, Size, Off : Natural;
      S_K, H                      : array (0 .. Max_Axes - 1) of Real :=
        [others => 0.0];
      Moved                       : array (0 .. Max_Axes - 1) of Boolean :=
        [others => False];
      Stride                      : array (0 .. Max_Axes - 1) of Natural :=
        [others => 0];
      Buf, Work                   : Work_Array := [others => 0.0];
      T                           : Real;
      Edge                        : Boolean;
      Acc                         : Natural := 1;
      A, B                        : Real;
   begin
      Value := 0.0;
      Check_Axes (Axes, Counts, Z, N, Result);
      if not Result.Ok then
         return;
      end if;
      Check_P (Dims, P, Result);
      if not Result.Ok then
         return;
      end if;
      if Want_Grad and then Grad'Length /= Dims then
         Result :=
           Fail ((Length_Mismatch, To_Text ("grad"), Dims, Grad'Length));
         return;
      end if;
      for K in reverse 0 .. Dims - 1 loop
         Stride (K) := Acc;
         Acc := Acc * Counts (Counts'First + K);
      end loop;
      Base := 0;
      for K in 0 .. Dims - 1 loop
         declare
            C : constant Natural := Counts (Counts'First + K);
            F : constant Natural := Start_Of (Axes, Counts, Counts'First + K);
            X : Vector renames Axes (F .. F + C - 1);
            I : Natural;
         begin
            Place (X, P (P'First + K), Rule, T, Edge, Result);
            if not Result.Ok then
               return;
            end if;
            I := Find_Interval (X, T);
            H (K) := X (X'First + I + 1) - X (X'First + I);
            S_K (K) := (T - X (X'First + I)) / H (K);
            Moved (K) := Edge;
            Base := Base + I * Stride (K);
         end;
      end loop;
      Corners := 2**Dims;
      for C in 0 .. Corners - 1 loop
         Off := Base;
         for K in 0 .. Dims - 1 loop
            if (C / 2**(Dims - 1 - K)) mod 2 = 1 then
               Off := Off + Stride (K);
            end if;
         end loop;
         Buf (C) := Z (Z'First + Off);
      end loop;
      if Want_Grad then
         Gradient (Dims, Corners, Buf, S_K, H, Moved, Grad, Result);
         if not Result.Ok then
            return;
         end if;
      end if;
      Size := Corners;
      for K in 0 .. Dims - 1 loop
         Size := Size / 2;
         for C in 0 .. Size - 1 loop
            A := Buf (C);
            B := Buf (C + Size);
            Buf (C) := A + S_K (K) * (B - A);
         end loop;
      end loop;
      if not Ops.Is_Finite (Buf (0)) then
         Result := Fail ((Out_Of_Range, To_Text ("value")));
         return;
      end if;
      Value := Buf (0);
      Result := (Ok => True);
   end Core;

   function Linear_ND
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule := Outside_Error) return Scalar_Result
   is
      None : Vector (1 .. 0);
      V    : Real;
      R    : Check_Result;
   begin
      Core (Axes, Counts, Z, P, Rule, False, None, V, R);
      return (if R.Ok then (True, V) else (False, R.Err));
   end Linear_ND;

   procedure Linear_ND_Grad
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule;
      Grad   : in out Vector;
      Value  : out Real;
      Result : out Check_Result) is
   begin
      Core (Axes, Counts, Z, P, Rule, True, Grad, Value, Result);
   end Linear_ND_Grad;

   function Linear3
     (X, Y, W, Z : Vector; P : Point3; Rule : Outside_Rule := Outside_Error)
      return Quad_Result
   is
      G : Vector (0 .. 2) := [others => 0.0];
      V : Real;
      R : Check_Result;
   begin
      Core
        (Vector'(X & Y & W),
         [X'Length, Y'Length, W'Length],
         Z,
         Vector (P),
         Rule,
         True,
         G,
         V,
         R);
      return
        (if R.Ok then (True, [V, G (0), G (1), G (2)]) else (False, R.Err));
   end Linear3;

   function Nearest_ND
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule := Outside_Error) return Scalar_Result
   is
      N, Off : Natural;
      R      : Check_Result;
      T      : Real;
      Edge   : Boolean;
   begin
      Check_Axes (Axes, Counts, Z, N, R);
      if not R.Ok then
         return (False, R.Err);
      end if;
      Check_P (Counts'Length, P, R);
      if not R.Ok then
         return (False, R.Err);
      end if;
      Off := 0;
      for K in 0 .. Counts'Length - 1 loop
         declare
            C       : constant Natural := Counts (Counts'First + K);
            F       : constant Natural :=
              Start_Of (Axes, Counts, Counts'First + K);
            X       : Vector renames Axes (F .. F + C - 1);
            I, Pick : Natural;
         begin
            Place (X, P (P'First + K), Rule, T, Edge, R);
            if not R.Ok then
               return (False, R.Err);
            end if;
            I := Find_Interval (X, T);
            Pick :=
              (if T - X (X'First + I) <= X (X'First + I + 1) - T
               then I
               else I + 1);
            Off := Off * C + Pick;
         end;
      end loop;
      return (True, Z (Z'First + Off));
   end Nearest_ND;

   function Tricubic_Slopes_Len (NX, NY, NW : Natural) return Natural
   is (7 * NX * NY * NW);

   --  Slopes along one axis of Src (stride Stride) into Dst.
   procedure Along
     (X      : Vector;
      Stride : Natural;
      Src    : Vector;
      Dst    : in out Vector;
      Work   : in out Vector;
      Result : out Check_Result)
   is
      M     : constant Natural := X'Length;
      W     : constant Natural := Work'First;
      Start : Natural;
   begin
      Result := (Ok => True);
      for O in 0 .. Src'Length / M - 1 loop
         Start := (O / Stride) * (Stride * M) + O mod Stride;
         for I in 0 .. M - 1 loop
            Work (W + I) := Src (Src'First + Start + I * Stride);
         end loop;
         S.Cubic_Spline_Slopes
           (X,
            Work (W .. W + M - 1),
            Nak,
            Work (W + M .. W + 2 * M - 1),
            Work (W + 2 * M .. W + 3 * M - 1),
            Result);
         if not Result.Ok then
            Result := Fail ((Out_Of_Range, To_Text ("slopes")));
            return;
         end if;
         for I in 0 .. M - 1 loop
            Dst (Dst'First + Start + I * Stride) := Work (W + 2 * M + I);
         end loop;
      end loop;
   end Along;

   procedure Tricubic_Slopes
     (X, Y, W, Z   : Vector;
      Work, Slopes : in out Vector;
      Result       : out Check_Result)
   is
      Axes            : constant Vector := X & Y & W;
      N, M, Bit, From : Natural;
      F               : constant Natural := Slopes'First;
      Strides         : constant array (0 .. 2) of Natural :=
        [Y'Length * W'Length, W'Length, 1];
   begin
      Check_Axes (Axes, [X'Length, Y'Length, W'Length], Z, N, Result);
      if not Result.Ok then
         return;
      end if;
      if Slopes'Length /= 7 * N then
         Result :=
           Fail ((Length_Mismatch, To_Text ("slopes"), 7 * N, Slopes'Length));
         return;
      end if;
      M := Natural'Max (X'Length, Natural'Max (Y'Length, W'Length));
      if Work'Length < 3 * M then
         Result :=
           Fail ((Buffer_Too_Short, To_Text ("work"), 3 * M, Work'Length));
         return;
      end if;
      for Mask in 1 .. 7 loop
         Bit := (if Mask mod 2 = 1 then 0 elsif Mask mod 4 = 2 then 1 else 2);
         From := Mask - 2**Bit;
         declare
            Dst : Vector renames
              Slopes (F + (Mask - 1) * N .. F + Mask * N - 1);
         begin
            if From = 0 then
               Along
                 ((if Bit = 0 then X elsif Bit = 1 then Y else W),
                  Strides (Bit),
                  Z,
                  Dst,
                  Work,
                  Result);
            else
               Along
                 ((if Bit = 0 then X elsif Bit = 1 then Y else W),
                  Strides (Bit),
                  Slopes (F + (From - 1) * N .. F + From * N - 1),
                  Dst,
                  Work,
                  Result);
            end if;
         end;
         if not Result.Ok then
            return;
         end if;
      end loop;
      if (for some V of Slopes => not Ops.Is_Finite (V)) then
         Result := Fail ((Out_Of_Range, To_Text ("slopes")));
      end if;
   end Tricubic_Slopes;

   function Tricubic
     (X, Y, W, Z, Slopes : Vector;
      P                  : Point3;
      Rule               : Outside_Rule := Outside_Error) return Quad_Result
   is
      Axes  : constant Vector := X & Y & W;
      N     : Natural;
      R     : Check_Result;
      T     : array (0 .. 2) of Real;
      Moved : array (0 .. 2) of Boolean;
      Cell  : array (0 .. 2) of Natural;
      type Pair is array (0 .. 1) of Real;
      type Six is array (0 .. 5) of Real;

      function Hv (S0, S1, A0, A1, B0, B1, Q : Real) return Pair is
         H : constant Cub.Triple :=
           Cub.Hermite_Local (S0, S1, A0, A1, B0, B1, Q);
      begin
         return [H (0), H (1)];
      end Hv;
   begin
      Check_Axes (Axes, [X'Length, Y'Length, W'Length], Z, N, R);
      if R.Ok then
         R := Check_Values ("slopes", Slopes, 7 * N);
      end if;
      if R.Ok then
         Check_P (3, Vector (P), R);
      end if;
      if not R.Ok then
         return (False, R.Err);
      end if;
      for K in 0 .. 2 loop
         declare
            A : constant Vector :=
              (case K is
                 when 0      => X,
                 when 1      => Y,
                 when others => W);
         begin
            Place (A, P (K), Rule, T (K), Moved (K), R);
            if not R.Ok then
               return (False, R.Err);
            end if;
            Cell (K) := Find_Interval (A, T (K));
         end;
      end loop;
      declare
         I              : constant Natural := Cell (0);
         J              : constant Natural := Cell (1);
         K              : constant Natural := Cell (2);
         NY             : constant Natural := Y'Length;
         NW             : constant Natural := W'Length;
         FW             : array (0 .. 1) of Six;
         EX             : array (0 .. 1, 0 .. 3) of Pair;
         Vblk           : constant array (0 .. 3) of Integer := [-1, 1, 3, 5];
         Dblk           : constant array (0 .. 3) of Natural := [0, 2, 4, 6];
         A, B           : Natural;
         Va, Vb         : Real;
         R0, R1, R2, R3 : Pair;
         Out_V          : Quad;

         function Sl (Blk, Idx : Natural) return Real
         is (Slopes (Slopes'First + Blk * N + Idx));
      begin
         for IW in 0 .. 1 loop
            for IY in 0 .. 1 loop
               A := (I * NY + (J + IY)) * NW + (K + IW);
               B := ((I + 1) * NY + (J + IY)) * NW + (K + IW);
               for Q in 0 .. 3 loop
                  if Vblk (Q) < 0 then
                     Va := Z (Z'First + A);
                     Vb := Z (Z'First + B);
                  else
                     Va := Sl (Vblk (Q), A);
                     Vb := Sl (Vblk (Q), B);
                  end if;
                  EX (IY, Q) :=
                    Hv
                      (X (X'First + I),
                       X (X'First + I + 1),
                       Va,
                       Vb,
                       Sl (Dblk (Q), A),
                       Sl (Dblk (Q), B),
                       T (0));
               end loop;
            end loop;
            declare
               Y0 : constant Real := Y (Y'First + J);
               Y1 : constant Real := Y (Y'First + J + 1);
            begin
               R0 :=
                 Hv
                   (Y0,
                    Y1,
                    EX (0, 0) (0),
                    EX (1, 0) (0),
                    EX (0, 1) (0),
                    EX (1, 1) (0),
                    T (1));
               R1 :=
                 Hv
                   (Y0,
                    Y1,
                    EX (0, 0) (1),
                    EX (1, 0) (1),
                    EX (0, 1) (1),
                    EX (1, 1) (1),
                    T (1));
               R2 :=
                 Hv
                   (Y0,
                    Y1,
                    EX (0, 2) (0),
                    EX (1, 2) (0),
                    EX (0, 3) (0),
                    EX (1, 3) (0),
                    T (1));
               R3 :=
                 Hv
                   (Y0,
                    Y1,
                    EX (0, 2) (1),
                    EX (1, 2) (1),
                    EX (0, 3) (1),
                    EX (1, 3) (1),
                    T (1));
            end;
            FW (IW) := [R0 (0), R0 (1), R1 (0), R2 (0), R2 (1), R3 (0)];
         end loop;
         declare
            W0 : constant Real := W (W'First + K);
            W1 : constant Real := W (W'First + K + 1);
            Vw : constant Pair :=
              Hv
                (W0,
                 W1,
                 FW (0) (0),
                 FW (1) (0),
                 FW (0) (3),
                 FW (1) (3),
                 T (2));
            Dx : constant Pair :=
              Hv
                (W0,
                 W1,
                 FW (0) (2),
                 FW (1) (2),
                 FW (0) (5),
                 FW (1) (5),
                 T (2));
            Dy : constant Pair :=
              Hv
                (W0,
                 W1,
                 FW (0) (1),
                 FW (1) (1),
                 FW (0) (4),
                 FW (1) (4),
                 T (2));
         begin
            Out_V :=
              [Vw (0),
               (if Moved (0) then 0.0 else Dx (0)),
               (if Moved (1) then 0.0 else Dy (0)),
               (if Moved (2) then 0.0 else Vw (1))];
         end;
         if (for some V of Out_V => not Ops.Is_Finite (V)) then
            return (False, (Out_Of_Range, To_Text ("value")));
         end if;
         return (True, Out_V);
      end;
   end Tricubic;
end Ricemath_Interp.Ndgrid;
