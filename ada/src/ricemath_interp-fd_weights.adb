with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Fd_Weights
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   subtype Buffer is Vector (0 .. Max_Nodes - 1);

   function Invalid (Name, Reason : String) return Check_Result
   is (False, (Invalid_Input, To_Text (Name), To_Text (Reason)));

   function Factorial (M : Natural) return Real is
      R : Real := 1.0;
   begin
      for K in 2 .. M loop
         R := R * Ops.From_U32 (K);
      end loop;
      return R;
   end Factorial;

   function Check_Nodes (X0 : Real; Nodes : Vector) return Check_Result is
      N : constant Natural := Nodes'Length;
      F : constant Natural := Nodes'First;
   begin
      if N = 0 then
         return (False, (Too_Few_Points, To_Text ("nodes"), 0, 1));
      elsif N > Max_Nodes then
         return Invalid ("nodes", "at most 32 nodes");
      elsif not Ops.Is_Finite (X0) then
         return Invalid ("x0", "must be finite");
      end if;
      for I in 0 .. N - 1 loop
         if not Ops.Is_Finite (Nodes (F + I)) then
            return (False, (Not_Finite, To_Text ("nodes"), I));
         end if;
      end loop;
      for Second in 0 .. N - 1 loop
         for First in 0 .. Second - 1 loop
            if Nodes (F + First) = Nodes (F + Second) then
               return (False, (Duplicate_Points, First, Second));
            end if;
         end loop;
      end loop;
      return (Ok => True);
   end Check_Nodes;

   --  Coefficients of the Lagrange basis polynomial of node J in powers of (x - x0).
   procedure Lagrange (X0 : Real; Nodes : Vector; J : Natural; P : out Buffer)
   is
      F                 : constant Natural := Nodes'First;
      Degree            : Natural := 0;
      Shift, Den, Lower : Real;
   begin
      P := [others => 0.0];
      P (0) := 1.0;
      for I in 0 .. Nodes'Length - 1 loop
         if I /= J then
            Shift := Nodes (F + I) - X0;
            Den := Nodes (F + J) - Nodes (F + I);
            for K in reverse 0 .. Degree + 1 loop
               Lower := (if K > 0 then P (K - 1) else 0.0);
               P (K) := (Lower - Shift * P (K)) / Den;
            end loop;
            Degree := Degree + 1;
         end if;
      end loop;
   end Lagrange;

   function All_Finite (V : Vector) return Boolean
   is (for all Q of V => Ops.Is_Finite (Q));

   function Out_Of_Range_Out return Check_Result
   is (False, (Out_Of_Range, To_Text ("out")));

   --  The weights of order M into W (first index W'First).
   procedure Core (X0 : Real; Nodes : Vector; M : Natural; W : in out Vector)
   is
      Scale : constant Real := Factorial (M);
      P     : Buffer;
   begin
      for J in 0 .. Nodes'Length - 1 loop
         Lagrange (X0, Nodes, J, P);
         W (W'First + J) := Scale * P (M);
      end loop;
   end Core;

   procedure Fd_Weights
     (X0               : Real;
      Nodes            : Vector;
      Derivative_Order : Natural;
      W                : in out Vector;
      Work             : Vector;
      Result           : out Check_Result)
   is
      N : constant Natural := Nodes'Length;
   begin
      Result := Check_Nodes (X0, Nodes);
      if not Result.Ok then
         return;
      end if;
      if Derivative_Order >= N then
         Result :=
           Invalid ("derivative_order", "must be below the number of nodes");
      elsif W'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("out"), N, W'Length));
      elsif Work'Length < N then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("work"), N, Work'Length));
      else
         Core (X0, Nodes, Derivative_Order, W);
         if not All_Finite (W) then
            Result := Out_Of_Range_Out;
         end if;
      end if;
   end Fd_Weights;

   procedure Fd_Weights_All_Orders
     (X0        : Real;
      Nodes     : Vector;
      Max_Order : Natural;
      W         : in out Vector;
      Result    : out Check_Result)
   is
      N : constant Natural := Nodes'Length;
      P : Buffer;
   begin
      Result := Check_Nodes (X0, Nodes);
      if not Result.Ok then
         return;
      end if;
      if Max_Order >= N then
         Result := Invalid ("max_order", "must be below the number of nodes");
      elsif W'Length /= (Max_Order + 1) * N then
         Result :=
           (False,
            (Length_Mismatch, To_Text ("out"), (Max_Order + 1) * N, W'Length));
      else
         for J in 0 .. N - 1 loop
            Lagrange (X0, Nodes, J, P);
            for M in 0 .. Max_Order loop
               W (W'First + M * N + J) := Factorial (M) * P (M);
            end loop;
         end loop;
         if not All_Finite (W) then
            Result := Out_Of_Range_Out;
         end if;
      end if;
   end Fd_Weights_All_Orders;

   procedure Fd_Stencil_Uniform
     (Derivative_Order : Natural;
      Accuracy_Order   : Natural;
      Kind             : Stencil_Kind;
      W                : in out Vector;
      Count            : out Natural;
      Result           : out Check_Result)
   is
      C     : Natural;
      First : Integer;
      Nodes : Buffer;
   begin
      Count := 0;
      if Derivative_Order = 0 then
         Result := Invalid ("derivative_order", "must be at least 1");
         return;
      elsif Accuracy_Order = 0 then
         Result := Invalid ("accuracy_order", "must be at least 1");
         return;
      elsif Derivative_Order + Accuracy_Order > Max_Nodes + 1 then
         Result :=
           Invalid ("accuracy_order", "the stencil has more than 32 points");
         return;
      end if;
      case Kind is
         when Central  =>
            C := Derivative_Order + Accuracy_Order - 1;
            C := C + (1 - C mod 2);
            First := -((C - 1) / 2);

         when Forward  =>
            C := Derivative_Order + Accuracy_Order;
            First := 0;

         when Backward =>
            C := Derivative_Order + Accuracy_Order;
            First := -(C - 1);
      end case;
      if C > Max_Nodes then
         Result :=
           Invalid ("accuracy_order", "the stencil has more than 32 points");
         return;
      elsif W'Length < C then
         Result := (False, (Buffer_Too_Short, To_Text ("out"), C, W'Length));
         return;
      end if;
      for K in 0 .. C - 1 loop
         Nodes (K) := Real (First + K);
      end loop;
      Core (0.0, Nodes (0 .. C - 1), Derivative_Order, W);
      if All_Finite (W (W'First .. W'First + C - 1)) then
         Count := C;
         Result := (Ok => True);
      else
         Result := Out_Of_Range_Out;
      end if;
   end Fd_Stencil_Uniform;

   function Check_Sampled
     (X, Y : Vector; Derivative_Order, Points : Natural) return Check_Result
   is
      R : Check_Result := Check_Grid ("x", X, 2);
   begin
      if not R.Ok then
         return R;
      end if;
      R := Check_Values ("y", Y, X'Length);
      if not R.Ok then
         return R;
      elsif Points > Max_Nodes then
         return Invalid ("points", "at most 32 points");
      elsif Points > X'Length then
         return Invalid ("points", "more than the number of samples");
      elsif Derivative_Order >= Points then
         return Invalid ("derivative_order", "must be below points");
      end if;
      return (Ok => True);
   end Check_Sampled;

   function Check_Uncertainty (U_Y : Vector; N : Natural) return Check_Result
   is
   begin
      if U_Y'Length /= N then
         return (False, (Length_Mismatch, To_Text ("u_y"), N, U_Y'Length));
      elsif (for some U of U_Y => not Ops.Is_Finite (U) or else U < 0.0) then
         return Invalid ("u_y", "must be finite and not negative");
      end if;
      return (Ok => True);
   end Check_Uncertainty;

   function Centered_Start (I, N, Points : Natural) return Natural is
      Back : constant Natural := (Points - 1) / 2;
      S    : constant Natural := (if I > Back then I - Back else 0);
   begin
      return Natural'Min (S, N - Points);
   end Centered_Start;

   --  Value and uncertainty of the window that starts at Start (0-based). U may be empty.
   procedure Window
     (X, Y, U         : Vector;
      With_U          : Boolean;
      Start           : Natural;
      X0              : Real;
      M, Points       : Natural;
      Value, Variance : out Real)
   is
      W   : Buffer;
      Sub : constant Vector :=
        X (X'First + Start .. X'First + Start + Points - 1);
      T   : Real;
   begin
      Core (X0, Sub, M, W);
      Value := 0.0;
      Variance := 0.0;
      for J in 0 .. Points - 1 loop
         Value := Value + W (J) * Y (Y'First + Start + J);
         if With_U then
            T := W (J) * U (U'First + Start + J);
            Variance := Variance + T * T;
         end if;
      end loop;
   end Window;

   procedure Sampled
     (X, Y, U_Y        : Vector;
      With_U           : Boolean;
      Derivative_Order : Natural;
      Points           : Natural;
      D, D_U           : in out Vector;
      Result           : out Check_Result)
   is
      N    : constant Natural := X'Length;
      V, S : Real;
   begin
      Result := Check_Sampled (X, Y, Derivative_Order, Points);
      if not Result.Ok then
         return;
      end if;
      if With_U then
         Result := Check_Uncertainty (U_Y, N);
         if not Result.Ok then
            return;
         end if;
      end if;
      if D'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("out"), N, D'Length));
         return;
      elsif With_U and then D_U'Length /= N then
         Result :=
           (False, (Length_Mismatch, To_Text ("out_u"), N, D_U'Length));
         return;
      end if;
      for I in 0 .. N - 1 loop
         Window
           (X,
            Y,
            U_Y,
            With_U,
            Centered_Start (I, N, Points),
            X (X'First + I),
            Derivative_Order,
            Points,
            V,
            S);
         D (D'First + I) := V;
         if With_U then
            D_U (D_U'First + I) := Ops.Sqrt (S);
         end if;
      end loop;
      if not All_Finite (D) then
         Result := Out_Of_Range_Out;
      elsif With_U and then not All_Finite (D_U) then
         Result := (False, (Out_Of_Range, To_Text ("out_u")));
      end if;
   end Sampled;

   procedure Derivative_Sampled
     (X, Y             : Vector;
      Derivative_Order : Natural;
      Points           : Natural;
      D                : in out Vector;
      Result           : out Check_Result)
   is
      Unused : Vector (1 .. 0);
      Spare  : Vector (1 .. 0);
   begin
      Sampled
        (X, Y, Unused, False, Derivative_Order, Points, D, Spare, Result);
   end Derivative_Sampled;

   procedure Derivative_Sampled_U
     (X, Y, U_Y        : Vector;
      Derivative_Order : Natural;
      Points           : Natural;
      D, D_U           : in out Vector;
      Result           : out Check_Result) is
   begin
      Sampled (X, Y, U_Y, True, Derivative_Order, Points, D, D_U, Result);
   end Derivative_Sampled_U;

   procedure At_Query
     (X, Y, U_Y        : Vector;
      With_U           : Boolean;
      Xq               : Real;
      Derivative_Order : Natural;
      Points           : Natural;
      Value, Unc       : out Real;
      Result           : out Check_Result)
   is
      N   : constant Natural := X'Length;
      K   : Natural := 0;
      Var : Real;
   begin
      Value := 0.0;
      Unc := 0.0;
      Result := Check_Sampled (X, Y, Derivative_Order, Points);
      if not Result.Ok then
         return;
      end if;
      if With_U then
         Result := Check_Uncertainty (U_Y, N);
         if not Result.Ok then
            return;
         end if;
      end if;
      if not Ops.Is_Finite (Xq) then
         Result := Invalid ("xq", "must be finite");
         return;
      elsif Xq < X (X'First) or else Xq > X (X'Last) then
         Result := (False, (Kind => Outside_Grid));
         return;
      end if;
      while K + 1 < N and then X (X'First + K + 1) <= Xq loop
         K := K + 1;
      end loop;
      Window
        (X,
         Y,
         U_Y,
         With_U,
         Centered_Start (K, N, Points),
         Xq,
         Derivative_Order,
         Points,
         Value,
         Var);
      Unc := Ops.Sqrt (Var);
      if not Ops.Is_Finite (Value) then
         Result := (False, (Out_Of_Range, To_Text ("value")));
      elsif not Ops.Is_Finite (Unc) then
         Result := (False, (Out_Of_Range, To_Text ("uncertainty")));
      end if;
   end At_Query;

   procedure Derivative_At
     (X, Y             : Vector;
      Xq               : Real;
      Derivative_Order : Natural;
      Points           : Natural;
      Value            : out Real;
      Result           : out Check_Result)
   is
      Unused : Vector (1 .. 0);
      Spare  : Real;
   begin
      At_Query
        (X,
         Y,
         Unused,
         False,
         Xq,
         Derivative_Order,
         Points,
         Value,
         Spare,
         Result);
   end Derivative_At;

   procedure Derivative_At_U
     (X, Y, U_Y        : Vector;
      Xq               : Real;
      Derivative_Order : Natural;
      Points           : Natural;
      Value            : out Real;
      Uncertainty      : out Real;
      Result           : out Check_Result) is
   begin
      At_Query
        (X,
         Y,
         U_Y,
         True,
         Xq,
         Derivative_Order,
         Points,
         Value,
         Uncertainty,
         Result);
   end Derivative_At_U;

   function Noise_Gain (Weights : Vector) return Real is
      S : Real := 0.0;
   begin
      for C of Weights loop
         S := S + C * C;
      end loop;
      return Ops.Sqrt (S);
   end Noise_Gain;
end Ricemath_Interp.Fd_Weights;
