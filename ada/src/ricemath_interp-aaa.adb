with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Aaa
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   Max_Sweeps : constant := 40;

   type Index_List is array (0 .. Largest_Degree - 1) of Natural;

   function Work_Len (N : Natural; Max_Degree : Natural) return Natural
   is (N + N * Max_Degree + 2 * Max_Degree * Max_Degree + Max_Degree);

   --  Dot product of Len entries of A from IA and of B from IB (absolute indices).
   function Dot
     (A : Vector; IA : Natural; B : Vector; IB : Natural; Len : Natural)
      return Real
   is
      S : Real := 0.0;
   begin
      for T in 0 .. Len - 1 loop
         S := Ops.Mul_Add (A (IA + T), B (IB + T), S);
      end loop;
      return S;
   end Dot;

   --  Householder factorisation of the N x M column-major matrix at OA of W (leading
   --  dimension LD) into the M x M upper triangular matrix at OU of W.
   procedure Triangular (W : in out Vector; OA, LD, N, M, OU : Natural) is
      Norm, Head, Alpha, VV, S, X : Real;
   begin
      for K in 0 .. Natural'Min (N, M) - 1 loop
         declare
            Col : constant Natural := OA + K * LD;
            Len : constant Natural := N - K;
         begin
            Norm := Ops.Sqrt (Dot (W, Col + K, W, Col + K, Len));
            if Norm /= 0.0 then
               Head := W (Col + K);
               Alpha := (if Head > 0.0 then -Norm else Norm);
               W (Col + K) := Head - Alpha;
               VV := Dot (W, Col + K, W, Col + K, Len);
               if VV = 0.0 then
                  W (Col + K) := Alpha;
               else
                  for C in K + 1 .. M - 1 loop
                     declare
                        CC : constant Natural := OA + C * LD;
                     begin
                        S := 2.0 * Dot (W, Col + K, W, CC + K, Len) / VV;
                        for I in K .. N - 1 loop
                           W (CC + I) := W (CC + I) - S * W (Col + I);
                        end loop;
                     end;
                  end loop;
                  W (Col + K) := Alpha;
                  for I in K + 1 .. N - 1 loop
                     W (Col + I) := 0.0;
                  end loop;
               end if;
            end if;
         end;
      end loop;
      for J in 0 .. M - 1 loop
         for I in 0 .. M - 1 loop
            X := (if I <= J and then I < N then W (OA + I + J * LD) else 0.0);
            W (OU + I + J * M) := X;
         end loop;
      end loop;
   end Triangular;

   --  One-sided Jacobi rotations on the columns of U (at OU) with V (at OV) from the
   --  identity. Returns the index of the column of smallest norm.
   function Smallest_Vector
     (W : in out Vector; OU, OV, M : Natural) return Natural
   is
      Eps                                                     :
        constant Real := Real'Model_Epsilon * 2.0;
      Rotated                                                 : Boolean;
      Alpha, Beta, Gamma, Zeta, T, C, Cs, A, B, Nj, Best_Norm : Real;
      Best                                                    : Natural := 0;
   begin
      for I in 0 .. M * M - 1 loop
         W (OV + I) := (if I mod (M + 1) = 0 then 1.0 else 0.0);
      end loop;
      for Sweep in 1 .. Max_Sweeps loop
         Rotated := False;
         for P in 0 .. M - 1 loop
            for Q in P + 1 .. M - 1 loop
               declare
                  CP : constant Natural := OU + P * M;
                  CQ : constant Natural := OU + Q * M;
               begin
                  Alpha := Dot (W, CP, W, CP, M);
                  Beta := Dot (W, CQ, W, CQ, M);
                  Gamma := Dot (W, CP, W, CQ, M);
                  if Gamma /= 0.0
                    and then abs Gamma
                             > Eps * Ops.Sqrt (Alpha) * Ops.Sqrt (Beta)
                  then
                     Rotated := True;
                     Zeta := (Beta - Alpha) / (2.0 * Gamma);
                     T := 1.0 / (abs Zeta + Ops.Sqrt (1.0 + Zeta * Zeta));
                     if Zeta < 0.0 then
                        T := -T;
                     end if;
                     C := 1.0 / Ops.Sqrt (1.0 + T * T);
                     Cs := C * T;
                     for I in 0 .. M - 1 loop
                        A := W (CP + I);
                        B := W (CQ + I);
                        W (CP + I) := C * A - Cs * B;
                        W (CQ + I) := Cs * A + C * B;
                        A := W (OV + P * M + I);
                        B := W (OV + Q * M + I);
                        W (OV + P * M + I) := C * A - Cs * B;
                        W (OV + Q * M + I) := Cs * A + C * B;
                     end loop;
                  end if;
               end;
            end loop;
         end loop;
         exit when not Rotated;
      end loop;
      Best_Norm := Real'Last;
      for J in 0 .. M - 1 loop
         Nj := Dot (W, OU + J * M, W, OU + J * M, M);
         if Nj < Best_Norm then
            Best_Norm := Nj;
            Best := J;
         end if;
      end loop;
      return Best;
   end Smallest_Vector;

   function Is_Support (Idx : Index_List; M, I : Natural) return Boolean is
   begin
      for J in 0 .. M - 1 loop
         if Idx (J) = I then
            return True;
         end if;
      end loop;
      return False;
   end Is_Support;

   function Fail (E : Error) return Fit_Result
   is (False, E);

   function Invalid (Name, Reason : String) return Fit_Result
   is (Fail ((Invalid_Input, To_Text (Name), To_Text (Reason))));

   --  Checks every argument of Fit; Ok = True when all are valid.
   function Check_Fit
     (Z, F                 : Vector;
      Tolerance            : Real;
      Max_Degree           : Natural;
      Out_Len, Work_Length : Natural) return Fit_Result
   is
      N : constant Natural := Z'Length;
   begin
      if F'Length /= N then
         return Fail ((Length_Mismatch, To_Text ("f"), N, F'Length));
      end if;
      if N < 2 then
         return Fail ((Too_Few_Points, To_Text ("z"), N, 2));
      end if;
      for I in Z'Range loop
         if not Ops.Is_Finite (Z (I)) then
            return Fail ((Not_Finite, To_Text ("z"), I - Z'First));
         end if;
      end loop;
      for I in F'Range loop
         if not Ops.Is_Finite (F (I)) then
            return Fail ((Not_Finite, To_Text ("f"), I - F'First));
         end if;
      end loop;
      if not Ops.Is_Finite (Tolerance) or else Tolerance < 0.0 then
         return Invalid ("tolerance", "must be finite and 0 or more");
      end if;
      if Max_Degree = 0 or else Max_Degree > Largest_Degree then
         return Invalid ("max_degree", "must be 1 to 60");
      end if;
      if Out_Len < 3 * Max_Degree then
         return
           Fail ((Buffer_Too_Short, To_Text ("out"), 3 * Max_Degree, Out_Len));
      end if;
      if Work_Length < Work_Len (N, Max_Degree) then
         return
           Fail
             ((Buffer_Too_Short,
               To_Text ("work"),
               Work_Len (N, Max_Degree),
               Work_Length));
      end if;
      for I in Z'First + 1 .. Z'Last loop
         for J in Z'First .. I - 1 loop
            if Z (I) = Z (J) then
               return Invalid ("z", "sample points must be all different");
            end if;
         end loop;
      end loop;
      return (Ok => True, M => 0);
   end Check_Fit;

   procedure Fit
     (Z, F       : Vector;
      Tolerance  : Real;
      Max_Degree : Natural;
      Output     : in out Vector;
      Work       : in out Vector;
      Result     : out Fit_Result)
   is
      N      : constant Natural := Z'Length;
      Checks : constant Fit_Result :=
        Check_Fit (Z, F, Tolerance, Max_Degree, Output'Length, Work'Length);
   begin
      if not Checks.Ok then
         Result := Checks;
         return;
      end if;
      declare
         DMax                                                     :
           constant Natural := Natural'Min (Max_Degree, N - 1);
         DD                                                       :
           constant Natural := Max_Degree * Max_Degree;
         OR_0                                                     :
           constant Natural := Work'First;
         OA                                                       :
           constant Natural := OR_0 + N;
         OU                                                       :
           constant Natural := OA + N * Max_Degree;
         OV                                                       :
           constant Natural := OU + DD;
         OW                                                       :
           constant Natural := OV + DD;
         Idx                                                      :
           Index_List := [others => 0];
         M                                                        : Natural :=
           0;
         Fmax, Mean, Threshold, Err, Worst, E, Num, Den, C, Value : Real;
         Pick, Rows, Best                                         : Natural;
         Count                                                    : Natural;
      begin
         Fmax := 0.0;
         Mean := 0.0;
         for I in F'Range loop
            Fmax := Real'Max (Fmax, abs F (I));
            Mean := Mean + F (I);
         end loop;
         Mean := Mean / Ops.From_U32 (N);
         for I in 0 .. N - 1 loop
            Work (OR_0 + I) := Mean;
         end loop;
         Threshold := Tolerance * Fmax;
         loop
            Pick := 0;
            Worst := -1.0;
            for I in 0 .. N - 1 loop
               E := abs (F (F'First + I) - Work (OR_0 + I));
               if E > Worst then
                  Worst := E;
                  Pick := I;
               end if;
            end loop;
            Idx (M) := Pick;
            M := M + 1;
            --  The matrix of the other samples.
            Rows := 0;
            for I in 0 .. N - 1 loop
               if not Is_Support (Idx, M, I) then
                  for J in 0 .. M - 1 loop
                     Work (OA + Rows + J * N) :=
                       (F (F'First + I) - F (F'First + Idx (J)))
                       / (Z (Z'First + I) - Z (Z'First + Idx (J)));
                  end loop;
                  Rows := Rows + 1;
               end if;
            end loop;
            Triangular (Work, OA, N, Rows, M, OU);
            Best := Smallest_Vector (Work, OU, OV, M);
            for J in 0 .. M - 1 loop
               Work (OW + J) := Work (OV + Best * M + J);
            end loop;
            --  The fit at every sample, and the largest error at the other samples.
            Err := 0.0;
            for I in 0 .. N - 1 loop
               if Is_Support (Idx, M, I) then
                  Work (OR_0 + I) := F (F'First + I);
               else
                  Num := 0.0;
                  Den := 0.0;
                  for J in 0 .. M - 1 loop
                     C :=
                       Work (OW + J)
                       / (Z (Z'First + I) - Z (Z'First + Idx (J)));
                     Num := Num + C * F (F'First + Idx (J));
                     Den := Den + C;
                  end loop;
                  Value := Num / Den;
                  if not Ops.Is_Finite (Value) then
                     Result :=
                       Fail
                         ((Kind    => Out_Of_Range,
                           OR_Name => To_Text ("value")));
                     return;
                  end if;
                  Work (OR_0 + I) := Value;
                  Err := Real'Max (Err, abs (F (F'First + I) - Value));
               end if;
            end loop;
            exit when Err <= Threshold or else M >= DMax;
         end loop;
         Count := M;
         for J in 0 .. Count - 1 loop
            Output (Output'First + J) := Z (Z'First + Idx (J));
            Output (Output'First + Count + J) := F (F'First + Idx (J));
            Output (Output'First + 2 * Count + J) := Work (OW + J);
         end loop;
         Result := (Ok => True, M => Count);
      end;
   end Fit;

   function Eval (Output : Vector; X : Real) return Evaluation is
      M                  : constant Natural := Output'Length / 3;
      Num, Den, C, Value : Real := 0.0;
   begin
      if Output'Length = 0 or else Output'Length mod 3 /= 0 then
         return
           (False,
            (Invalid_Input,
             To_Text ("out"),
             To_Text ("length must be 3 * m with m at least 1")));
      end if;
      if not Ops.Is_Finite (X) then
         return (False, (Not_Finite, To_Text ("x"), 0));
      end if;
      for J in 0 .. M - 1 loop
         declare
            Zj : constant Real := Output (Output'First + J);
         begin
            if X = Zj then
               return (True, Output (Output'First + M + J));
            end if;
            C := Output (Output'First + 2 * M + J) / (X - Zj);
            Num := Num + C * Output (Output'First + M + J);
            Den := Den + C;
         end;
      end loop;
      Value := Num / Den;
      if Ops.Is_Finite (Value) then
         return (True, Value);
      end if;
      return (False, (Kind => Out_Of_Range, OR_Name => To_Text ("value")));
   end Eval;
end Ricemath_Interp.Aaa;
