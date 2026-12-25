--  Interpolated values with the uncertainty that the table points give them.
--  A port of src/uncertain.rs: influence weights, uncertainty of linear and cubic
--  values (independent points, covariance matrix, uncertain query point), the
--  covariance of two query points, and PCHIP and Akima with an uncertain query point.
with Ricemath_Interp.Grid;
with Ricemath_Interp.Spline;
with Ricemath_Interp.Cubic;
with Ricemath_Interp.Pchip;
with Ricemath_Interp.Akima;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
   with package Splines is new Ricemath_Interp.Spline (Real, Grids);
   with package Cubics is new Ricemath_Interp.Cubic (Real, Grids);
   with package Pchips is new Ricemath_Interp.Pchip (Real, Grids);
   with package Akimas is new Ricemath_Interp.Akima (Real, Grids);
package Ricemath_Interp.Uncertain with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  Formula: weights of linear interpolation; two are not 0 and they sum to 1.
   --  Units: X in any one unit; XQ in that unit and inside the grid.
   --  W has the length of X. Errors in order: X (Too_Few_Points, Not_Finite,
   --  Not_Increasing), W Length_Mismatch "out", Invalid_Input "xq", Outside_Grid.
   procedure Influence_Weights_Linear
     (X : Vector; XQ : Real; W : in out Vector; Result : out Check_Result);

   --  Formula: weights of a cubic spline, L_i = S(x, e_i) - S(x, 0) at XQ.
   --  Cost n squared. W has length n; Work has at least 3 n values.
   --  Errors: as the linear weights, then Buffer_Too_Short "work", then the
   --  errors of Cubic_Spline_Slopes and Eval.
   procedure Influence_Weights_Cubic
     (X      : Vector;
      End_At : Splines.End_Condition;
      XQ     : Real;
      W      : in out Vector;
      Work   : in out Vector;
      Result : out Check_Result);

   --  Formula: u^2 = a' V a for the two table points around XQ, V the n by n
   --  covariance matrix in row order. Value is the linear value, U its uncertainty.
   --  Errors: grid X, Y; "t" (invalid or outside); Length_Mismatch "cov";
   --  Not_Finite "cov"; Invalid_Input "cov" for a negative variance.
   procedure Linear_U_Cov
     (X, Y, Cov : Vector;
      XQ        : Real;
      Value, U  : out Real;
      Result    : out Check_Result);

   --  Formula: u^2 = sum L_i^2 u_i^2 + (slope * U_Xq)^2, for independent points.
   --  Errors: grid X, Y, U_Y (Invalid_Input "u_y" if negative), Invalid_Input
   --  "u_xq", then "t" (invalid or outside), Out_Of_Range "value".
   procedure Linear_U_Xq
     (X, Y, U_Y    : Vector;
      XQ, U_Xq     : Real;
      Value, U     : out Real;
      Result       : out Check_Result);

   --  Formula: sum L_i(xq1) L_i(xq2) u_i^2. Units: Y squared.
   --  Errors: grid X, U_Y, then Invalid_Input "xq" or Outside_Grid for each point.
   procedure Covariance_Between_Linear
     (X, U_Y   : Vector;
      XQ1, XQ2 : Real;
      Value    : out Real;
      Result   : out Check_Result);

   --  Cubic spline value and its uncertainty with a covariance matrix Cov.
   --  Work needs 4 n values. Errors: grid X, Y, Buffer_Too_Short "work", the
   --  weights, then the "cov" errors of Linear_U_Cov.
   procedure Cubic_U_Cov
     (X, Y, Cov : Vector;
      End_At    : Splines.End_Condition;
      XQ        : Real;
      Work      : in out Vector;
      Value, U  : out Real;
      Result    : out Check_Result);

   --  Cubic spline value and its uncertainty, independent points and an
   --  uncertain query point. Work needs 4 n values.
   --  Errors: grid X, Y, U_Y, "u_xq", Buffer_Too_Short "work", then the weights.
   procedure Cubic_U_Xq
     (X, Y, U_Y : Vector;
      End_At    : Splines.End_Condition;
      XQ, U_Xq  : Real;
      Work      : in out Vector;
      Value, U  : out Real;
      Result    : out Check_Result);

   --  Covariance of two cubic spline values from one table. Work needs 5 n values.
   --  Errors: grid X, U_Y, Buffer_Too_Short "work", then the weights.
   procedure Covariance_Between_Cubic
     (X, U_Y   : Vector;
      End_At   : Splines.End_Condition;
      XQ1, XQ2 : Real;
      Work     : in out Vector;
      Value    : out Real;
      Result   : out Check_Result);

   --  PCHIP value and uncertainty by central differences of the points that
   --  can influence XQ. Rule_Switch is true when the forward and backward
   --  differences of a point differ by more than 10 %. Work needs 3 n values.
   --  Errors: grid X, Y, U_Y, "u_xq", "xq", Buffer_Too_Short "work", slopes errors.
   procedure Pchip_U_Xq
     (X, Y, U_Y   : Vector;
      XQ, U_Xq    : Real;
      Work        : in out Vector;
      Value, U    : out Real;
      Rule_Switch : out Boolean;
      Result      : out Check_Result);

   --  The same for the Akima slope rule (six points can influence XQ).
   procedure Akima_U_Xq
     (X, Y, U_Y   : Vector;
      XQ, U_Xq    : Real;
      Work        : in out Vector;
      Value, U    : out Real;
      Rule_Switch : out Boolean;
      Result      : out Check_Result);
end Ricemath_Interp.Uncertain;
