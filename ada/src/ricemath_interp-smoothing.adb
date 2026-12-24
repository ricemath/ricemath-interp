with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Smoothing
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   --  Products that feed a sum are written a * b + c in separate operations,
   --  as in the Rust code; the project switch -ffp-contract=off keeps it so.

   function Work_Len (N : Natural) return Natural
   is (N * 7);

   --  A value that is outside the vector reads as 0 and is not written.
   function Rd (V : Vector; I : Integer) return Real
   is (if I < 0 or else I >= V'Length then 0.0 else V (V'First + I));

   procedure Wr (V : in out Vector; I : Integer; Item : Real) is
   begin
      if I >= 0 and then I < V'Length then
         V (V'First + I) := Item;
      end if;
   end Wr;

   function Zero_Based (V : Vector) return Vector is
      R : Vector (0 .. V'Length - 1);
   begin
      for I in R'Range loop
         R (I) := V (V'First + I);
      end loop;
      return R;
   end Zero_Based;

   --  W is empty for unit weights.
   function Inv_W (W : Vector; I : Integer) return Real
   is (if W'Length = 0 then 1.0 else 1.0 / Rd (W, I));

   function Inv_H (X : Vector; I : Integer) return Real
   is (1.0 / (Rd (X, I + 1) - Rd (X, I)));

   function Q_At (X : Vector; J, R : Integer) return Real is
   begin
      case R is
         when 0      =>
            return Inv_H (X, J);

         when 1      =>
            return -(Inv_H (X, J) + Inv_H (X, J + 1));

         when 2      =>
            return Inv_H (X, J + 1);

         when others =>
            return 0.0;
      end case;
   end Q_At;

   function B_At (X, W : Vector; J, D : Integer) return Real is
      S : Real := 0.0;
   begin
      for R in D .. 2 loop
         S := Q_At (X, J, R) * Q_At (X, J + D, R - D) * Inv_W (W, J + R) + S;
      end loop;
      return S;
   end B_At;

   procedure Check_All
     (X, Y, W, Fit, Slopes, Work : Vector;
      M                          : out Natural;
      Result                     : out Check_Result)
   is
      N : Natural;
   begin
      M := 0;
      Result := Check_Grid ("x", X, 3);
      if not Result.Ok then
         return;
      end if;
      N := X'Length;
      Result := Check_Values ("y", Y, N);
      if not Result.Ok then
         return;
      end if;
      if W'Length > 0 then
         Result := Check_Values ("w", W, N);
         if not Result.Ok then
            return;
         end if;
         for V of W loop
            if V <= 0.0 then
               Result :=
                 (False,
                  (Invalid_Input,
                   To_Text ("w"),
                   To_Text ("weights must be greater than 0")));
               return;
            end if;
         end loop;
      end if;
      if Fit'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("fit"), N, Fit'Length));
      elsif Slopes'Length /= N then
         Result :=
           (False, (Length_Mismatch, To_Text ("slopes"), N, Slopes'Length));
      elsif Work'Length < Work_Len (N) then
         Result :=
           (False,
            (Buffer_Too_Short, To_Text ("work"), Work_Len (N), Work'Length));
      else
         M := N - 2;
      end if;
   end Check_All;

   function Lambda_Scale (X, W : Vector; M : Natural) return Real is
      Tr, Tb : Real := 0.0;
   begin
      for J in 0 .. M - 1 loop
         Tr := Tr + (1.0 / Inv_H (X, J) + 1.0 / Inv_H (X, J + 1)) / 3.0;
         Tb := Tb + B_At (X, W, J, 0);
      end loop;
      return Tr / Tb;
   end Lambda_Scale;

   type Solved is record
      Lambda, Sse, Dof_Res : Real := 0.0;
   end record;

   procedure Assemble
     (X, Y, W : Vector; Lambda : Real; Work : in out Vector; M : Natural)
   is
      G0     : constant Integer := 3 * M;
      A1, A2 : Real;
      S      : Real;
   begin
      for J in 0 .. M - 1 loop
         Wr
           (Work,
            J,
            (1.0 / Inv_H (X, J) + 1.0 / Inv_H (X, J + 1))
            / 3.0
            + Lambda * B_At (X, W, J, 0));
         A1 := 0.0;
         A2 := 0.0;
         if J + 1 < M then
            A1 := 1.0 / Inv_H (X, J + 1) / 6.0 + Lambda * B_At (X, W, J, 1);
            if J + 2 < M then
               A2 := Lambda * B_At (X, W, J, 2);
            end if;
         end if;
         Wr (Work, M + J, A1);
         Wr (Work, 2 * M + J, A2);
         S := 0.0;
         for R in 0 .. 2 loop
            S := Q_At (X, J, R) * Rd (Y, J + R) + S;
         end loop;
         Wr (Work, G0 + J, S);
      end loop;
   end Assemble;

   procedure Factor
     (Work : in out Vector; M : Natural; Result : out Check_Result)
   is
      G0           : constant Integer := 3 * M;
      D, C1, C2    : Real;
      L1, L2, U, V : Real;
   begin
      Result := (Ok => True);
      for J in 0 .. M - 1 loop
         D := Rd (Work, J);
         if not (D > 0.0 and then Ops.Is_Finite (D)) then
            Result := (False, (Out_Of_Range, To_Text ("lambda")));
            return;
         end if;
         C1 := Rd (Work, M + J);
         C2 := Rd (Work, 2 * M + J);
         L1 := C1 / D;
         L2 := C2 / D;
         if J + 1 < M then
            Wr (Work, J + 1, Rd (Work, J + 1) - L1 * C1);
            Wr (Work, M + J + 1, Rd (Work, M + J + 1) - L2 * C1);
         end if;
         if J + 2 < M then
            Wr (Work, J + 2, Rd (Work, J + 2) - L2 * C2);
         end if;
         Wr (Work, M + J, L1);
         Wr (Work, 2 * M + J, L2);
      end loop;
      for J in 0 .. M - 1 loop
         U := Rd (Work, G0 + J);
         Wr (Work, G0 + J + 1, Rd (Work, G0 + J + 1) - Rd (Work, M + J) * U);
         if J + 2 < M then
            Wr
              (Work,
               G0 + J + 2,
               Rd (Work, G0 + J + 2) - Rd (Work, 2 * M + J) * U);
         end if;
      end loop;
      for J in reverse 0 .. M - 1 loop
         V := Rd (Work, G0 + J) / Rd (Work, J);
         V := V - Rd (Work, M + J) * Rd (Work, G0 + J + 1);
         V := V - Rd (Work, 2 * M + J) * Rd (Work, G0 + J + 2);
         Wr (Work, G0 + J, V);
      end loop;
   end Factor;

   procedure Solve
     (X, Y, W : Vector;
      Lambda  : Real;
      Work    : in out Vector;
      M       : Natural;
      Result  : out Solved;
      Status  : out Check_Result)
   is
      G0                     : constant Integer := 3 * M;
      Z                      : constant Integer := 4 * M;
      L1, L2, Z1, Z2         : Real;
      N                      : constant Integer := M + 2;
      Tr, Ss, Quad, V, Qj, C : Real;
      First, Last, Lo, Hi    : Integer;
      Sse, Dof_Res           : Real;
   begin
      Result := (others => 0.0);
      Assemble (X, Y, W, Lambda, Work, M);
      Factor (Work, M, Status);
      if not Status.Ok then
         return;
      end if;
      for I in reverse 0 .. M - 1 loop
         L1 := Rd (Work, M + I);
         L2 := Rd (Work, 2 * M + I);
         Z1 := -(L1 * Rd (Work, Z + I + 1) + L2 * Rd (Work, Z + M + I + 1));
         Z2 := -(L1 * Rd (Work, Z + M + I + 1) + L2 * Rd (Work, Z + I + 2));
         Wr (Work, Z + M + I, Z1);
         Wr (Work, Z + 2 * M + I, Z2);
         Wr (Work, Z + I, 1.0 / Rd (Work, I) - L1 * Z1 - L2 * Z2);
      end loop;
      Tr := 0.0;
      Ss := 0.0;
      for I in 0 .. N - 1 loop
         First := Integer'Max (I - 2, 0);
         Last := Integer'Min (I, Integer'Max (M - 1, 0));
         Quad := 0.0;
         V := 0.0;
         for J in First .. Last loop
            Qj := Q_At (X, J, I - J);
            V := Qj * Rd (Work, G0 + J) + V;
            for K in First .. Last loop
               Lo := Integer'Min (J, K);
               Hi := Integer'Max (J, K);
               Quad :=
                 Qj
                 * Q_At (X, K, I - K)
                 * Rd (Work, Z + (Hi - Lo) * M + Lo)
                 + Quad;
            end loop;
         end loop;
         C := Inv_W (W, I);
         Tr := C * Quad + Tr;
         Ss := C * V * V + Ss;
      end loop;
      Sse := Lambda * Lambda * Ss;
      Dof_Res := Lambda * Tr;
      if not (Ops.Is_Finite (Sse) and then Ops.Is_Finite (Dof_Res)) then
         Status := (False, (Out_Of_Range, To_Text ("lambda")));
         return;
      end if;
      Result := (Lambda, Sse, Dof_Res);
   end Solve;

   procedure Emit
     (X, Y, W     : Vector;
      S           : Solved;
      Work        : Vector;
      Fit, Slopes : in out Vector;
      Result      : out Fit_Result;
      Status      : out Check_Result)
   is
      N                   : constant Integer := X'Length;
      M                   : constant Integer := N - 2;
      G0                  : constant Integer := 3 * M;
      First, Last         : Integer;
      V, H, Secant, D, Dl : Real;
      function Gam (P : Integer) return Real
      is (if P = 0 or else P > M then 0.0 else Rd (Work, G0 + P - 1));
   begin
      Result := (others => 0.0);
      Status := (Ok => True);
      for I in 0 .. N - 1 loop
         First := Integer'Max (I - 2, 0);
         Last := Integer'Min (I, Integer'Max (M - 1, 0));
         V := 0.0;
         for J in First .. Last loop
            V := Q_At (X, J, I - J) * Rd (Work, G0 + J) + V;
         end loop;
         Wr (Fit, I, Rd (Y, I) - S.Lambda * V * Inv_W (W, I));
      end loop;
      for I in 0 .. N - 2 loop
         H := Rd (X, I + 1) - Rd (X, I);
         Secant := (Rd (Fit, I + 1) - Rd (Fit, I)) / H;
         D := Secant - H * (2.0 * Gam (I) + Gam (I + 1)) / 6.0;
         Wr (Slopes, I, D);
         if I + 2 = N then
            Dl := Secant + H * (Gam (I) + 2.0 * Gam (I + 1)) / 6.0;
            Wr (Slopes, I + 1, Dl);
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         if not (Ops.Is_Finite (Rd (Fit, I))
                 and then Ops.Is_Finite (Rd (Slopes, I)))
         then
            Status := (False, (Out_Of_Range, To_Text ("fit")));
            return;
         end if;
      end loop;
      Result := (S.Lambda, Ops.From_U32 (N) - S.Dof_Res, S.Sse);
   end Emit;

   function Decades return Natural
   is (Real'Machine_Mantissa / 4);

   function Pow10 (D : Natural) return Real is
      P : Real := 1.0;
   begin
      for K in 1 .. D loop
         P := P * 10.0;
      end loop;
      return P;
   end Pow10;

   function Geo (A, B : Real) return Real
   is (Ops.Sqrt (A) * Ops.Sqrt (B));

   procedure Fit_Lambda
     (X, Y, W           : Vector;
      Lambda            : Real;
      Fit, Slopes, Work : in out Vector;
      Result            : out Fit_Result;
      Status            : out Check_Result)
   is
      XX : constant Vector := Zero_Based (X);
      YY : constant Vector := Zero_Based (Y);
      WW : constant Vector := Zero_Based (W);
      M  : Natural;
      S  : Solved;
   begin
      Result := (others => 0.0);
      Check_All (XX, YY, WW, Fit, Slopes, Work, M, Status);
      if not Status.Ok then
         return;
      end if;
      if not (Ops.Is_Finite (Lambda) and then Lambda >= 0.0) then
         Status :=
           (False,
            (Invalid_Input,
             To_Text ("lambda"),
             To_Text ("must be finite and not negative")));
         return;
      end if;
      Solve (XX, YY, WW, Lambda, Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      Emit (XX, YY, WW, S, Work, Fit, Slopes, Result, Status);
   end Fit_Lambda;

   procedure Fit_Sse
     (X, Y, W           : Vector;
      Target            : Real;
      Fit, Slopes, Work : in out Vector;
      Result            : out Fit_Result;
      Status            : out Check_Result)
   is
      XX                    : constant Vector := Zero_Based (X);
      YY                    : constant Vector := Zero_Based (Y);
      WW                    : constant Vector := Zero_Based (W);
      M                     : Natural;
      S                     : Solved;
      Span, L0, Lo, Hi, Mid : Real;
   begin
      Result := (others => 0.0);
      Check_All (XX, YY, WW, Fit, Slopes, Work, M, Status);
      if not Status.Ok then
         return;
      end if;
      if not (Ops.Is_Finite (Target) and then Target > 0.0) then
         Status :=
           (False,
            (Invalid_Input,
             To_Text ("target"),
             To_Text ("must be finite and greater than 0")));
         return;
      end if;
      Span := Pow10 (Decades);
      L0 := Lambda_Scale (XX, WW, M);
      Lo := L0 / Span;
      Hi := L0 * Span;
      Solve (XX, YY, WW, Lo, Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      if S.Sse >= Target then
         Status :=
           (False,
            (Invalid_Input,
             To_Text ("target"),
             To_Text ("below the error at the smallest lambda")));
         return;
      end if;
      Solve (XX, YY, WW, Hi, Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      if S.Sse <= Target then
         Status :=
           (False,
            (Invalid_Input,
             To_Text ("target"),
             To_Text ("not below the error of the least-squares line")));
         return;
      end if;
      for K in 1 .. 100 loop
         Mid := Geo (Lo, Hi);
         Solve (XX, YY, WW, Mid, Work, M, S, Status);
         if not Status.Ok then
            return;
         end if;
         if S.Sse < Target then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      Solve (XX, YY, WW, Geo (Lo, Hi), Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      Emit (XX, YY, WW, S, Work, Fit, Slopes, Result, Status);
   end Fit_Sse;

   procedure Gcv_Score
     (X, Y, W : Vector;
      Lambda  : Real;
      Work    : in out Vector;
      M       : Natural;
      Score   : out Real;
      Status  : out Check_Result)
   is
      S : Solved;
   begin
      Score := 0.0;
      Solve (X, Y, W, Lambda, Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      if S.Dof_Res > 0.0 then
         Score := Ops.From_U32 (M + 2) * S.Sse / (S.Dof_Res * S.Dof_Res);
      else
         Score := Real'Last;
      end if;
   end Gcv_Score;

   procedure Fit_Gcv
     (X, Y, W           : Vector;
      Fit, Slopes, Work : in out Vector;
      Result            : out Fit_Result;
      Status            : out Check_Result)
   is
      XX                                 : constant Vector := Zero_Based (X);
      YY                                 : constant Vector := Zero_Based (Y);
      WW                                 : constant Vector := Zero_Based (W);
      M                                  : Natural;
      S                                  : Solved;
      D                                  : constant Natural := Decades;
      Step                               : constant Real := Ops.Sqrt (10.0);
      L0, Lo, Best, Best_V, Last, Lam, V : Real;
      A, Cc, B, Vb, L, R, Vl, Vr         : Real;
   begin
      Result := (others => 0.0);
      Check_All (XX, YY, WW, Fit, Slopes, Work, M, Status);
      if not Status.Ok then
         return;
      end if;
      L0 := Lambda_Scale (XX, WW, M);
      Lo := L0 / Pow10 (D);
      Best := Lo;
      Best_V := Real'Last;
      Last := Lo;
      Lam := Lo;
      for K in 0 .. 4 * D loop
         Gcv_Score (XX, YY, WW, Lam, Work, M, V, Status);
         if not Status.Ok then
            return;
         end if;
         if V < Best_V then
            Best := Lam;
            Best_V := V;
         end if;
         Last := Lam;
         if K < 4 * D then
            Lam := Lam * Step;
         end if;
      end loop;
      A := Best;
      Cc := Best;
      B := Best;
      Vb := Best_V;
      if Best > Lo then
         A := Best / Step;
      end if;
      if Best < Last then
         Cc := Best * Step;
      end if;
      for K in 1 .. 30 loop
         L := Geo (A, B);
         R := Geo (B, Cc);
         Gcv_Score (XX, YY, WW, L, Work, M, Vl, Status);
         if not Status.Ok then
            return;
         end if;
         Gcv_Score (XX, YY, WW, R, Work, M, Vr, Status);
         if not Status.Ok then
            return;
         end if;
         if Vl < Vb and then Vl <= Vr then
            Cc := B;
            B := L;
            Vb := Vl;
         elsif Vr < Vb then
            A := B;
            B := R;
            Vb := Vr;
         else
            A := L;
            Cc := R;
         end if;
      end loop;
      Solve (XX, YY, WW, B, Work, M, S, Status);
      if not Status.Ok then
         return;
      end if;
      Emit (XX, YY, WW, S, Work, Fit, Slopes, Result, Status);
   end Fit_Gcv;

end Ricemath_Interp.Smoothing;
