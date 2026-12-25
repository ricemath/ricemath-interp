--  Finite-difference weights on any grid, and derivatives of sampled data with uncertainty.
--  A port of src/fd_weights.rs. At most 32 nodes or window points.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Fd_Weights with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   Max_Nodes : constant := 32;

   type Stencil_Kind is (Central, Forward, Backward);

   --  The weights c_j with sum_j c_j p (x_j) = p^(m) (x0) for every polynomial p of degree
   --  below the number of nodes. With x in X, a weight of order m is in 1/X^m.
   --  Nodes: 1 to 32 distinct finite values in any order; Derivative_Order < Nodes'Length;
   --  W has Nodes'Length elements; Work has at least that many (read only).
   --  Errors: Too_Few_Points, Invalid_Input, Not_Finite, Duplicate_Points,
   --  Length_Mismatch "out", Buffer_Too_Short "work", Out_Of_Range "out".
   procedure Fd_Weights
     (X0               : Real;
      Nodes            : Vector;
      Derivative_Order : Natural;
      W                : in out Vector;
      Work             : Vector;
      Result           : out Check_Result);

   --  A table of (Max_Order + 1) * n values: row m (n values) is the weights of order m.
   procedure Fd_Weights_All_Orders
     (X0         : Real;
      Nodes      : Vector;
      Max_Order  : Natural;
      W          : in out Vector;
      Result     : out Check_Result);

   --  Weights for spacing 1 (divide by h^m for spacing h). Central: Derivative_Order +
   --  Accuracy_Order - 1 points rounded up to odd, nodes -k .. k. Forward: Derivative_Order +
   --  Accuracy_Order points, nodes 0 .. n-1. Backward: nodes -(n-1) .. 0. Count is the
   --  number of points. Errors: Invalid_Input, Buffer_Too_Short "out", Out_Of_Range.
   procedure Fd_Stencil_Uniform
     (Derivative_Order : Natural;
      Accuracy_Order   : Natural;
      Kind             : Stencil_Kind;
      W                : in out Vector;
      Count            : out Natural;
      Result           : out Check_Result);

   --  The derivative at each x (i) from the window of Points samples around it (Y/X^m). The
   --  window starts at i - (Points - 1) / 2, moved to stay inside the data. D has X'Length
   --  elements. Errors: grid and value errors, Invalid_Input, Length_Mismatch "out".
   procedure Derivative_Sampled
     (X, Y             : Vector;
      Derivative_Order : Natural;
      Points           : Natural;
      D                : in out Vector;
      Result           : out Check_Result);

   --  The derivative at Xq in [x (0), x (last)], from the window of the interval that holds Xq.
   --  Errors as Derivative_Sampled, and Outside_Grid.
   procedure Derivative_At
     (X, Y             : Vector;
      Xq               : Real;
      Derivative_Order : Natural;
      Points           : Natural;
      Value            : out Real;
      Result           : out Check_Result);

   --  With uncertainty: u^2 = sum_j c_j^2 u_j^2 for independent samples; U_Y is finite and not
   --  negative.
   procedure Derivative_Sampled_U
     (X, Y, U_Y        : Vector;
      Derivative_Order : Natural;
      Points           : Natural;
      D, D_U           : in out Vector;
      Result           : out Check_Result);

   procedure Derivative_At_U
     (X, Y, U_Y        : Vector;
      Xq               : Real;
      Derivative_Order : Natural;
      Points           : Natural;
      Value            : out Real;
      Uncertainty      : out Real;
      Result           : out Check_Result);

   --  sqrt (sum_j c_j^2) for the weights c.
   function Noise_Gain (Weights : Vector) return Real;
end Ricemath_Interp.Fd_Weights;
