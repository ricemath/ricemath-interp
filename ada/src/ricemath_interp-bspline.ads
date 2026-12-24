--  B-splines of degree 0 to 7: basis, value, derivative, integral, knot
--  insertion, interpolation and least squares. A port of src/bspline.rs.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Bspline with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  The end condition of Interpolate_End. Natural and Clamped need an odd
   --  degree. Clamped uses Left and Right: (k - 1) / 2 derivatives of order
   --  1, 2, ... at each end.
   type End_Kind is (Not_A_Knot_End, Natural_End, Clamped_End);

   --  Work length for N_Coef coefficients and degree K: N_Coef * (3 K + 2).
   function Work_Len (N_Coef, K : Natural) return Natural;

   --  The K + 1 non-zero basis functions at X go to Values (first K + 1
   --  elements). Span is the index i: the functions are B(i-k) to B(i).
   --  T holds at least 2 K + 2 non-decreasing knots, K is 0 to 7, X is in
   --  [T(k), T(n)] with n = T'Length - K - 1. Units: X and T share one unit.
   --  Errors: Too_Few_Points, Not_Finite, Not_Increasing, Invalid_Input
   --  (k, t, x), Outside_Grid, Buffer_Too_Short "out".
   procedure Basis
     (T      : Vector;
      K      : Natural;
      X      : Real;
      Values : in out Vector;
      Span   : out Natural;
      Result : out Check_Result);

   --  The derivatives of order 0 to Order of the K + 1 basis functions go to
   --  Values row by row ((Order + 1) * (K + 1) values).
   --  Errors: those of Basis; Invalid_Input "order" when Order > K.
   procedure Basis_Derivs
     (T      : Vector;
      K      : Natural;
      X      : Real;
      Order  : Natural;
      Values : in out Vector;
      Span   : out Natural;
      Result : out Check_Result);

   --  The derivative of the given order of the spline at X, in Y per X to
   --  the Order. C has n = T'Length - K - 1 coefficients. With End_Piece, X
   --  may lie outside [T(k), T(n)]. Errors: those of Basis, Length_Mismatch
   --  "c", Not_Finite "c", Outside_Grid, Out_Of_Range "value".
   procedure Derivative
     (T, C   : Vector;
      K      : Natural;
      X      : Real;
      Order  : Natural;
      Rule   : Extrapolate;
      Value  : out Real;
      Result : out Check_Result);

   --  The value of the spline at X in [T(k), T(n)] (order 0, Error_Outside).
   procedure Value_At
     (T, C   : Vector;
      K      : Natural;
      X      : Real;
      Value  : out Real;
      Result : out Check_Result);

   --  The integral of the spline from A to B, both in [T(k), T(n)]
   --  (units Y times X). Errors: knot and coefficient errors, Invalid_Input
   --  (a, b), Outside_Grid, Out_Of_Range "value".
   procedure Integral
     (T, C   : Vector;
      K      : Natural;
      A, B   : Real;
      Value  : out Real;
      Result : out Check_Result);

   --  Insert the knot X (Boehm). T_Out has T'Length + 1 values and C_Out has
   --  C'Length + 1 values. The spline does not change. Errors: those of
   --  Basis; Length_Mismatch "t_out", "c_out"; Invalid_Input "x" when X
   --  occurs K + 1 times already.
   procedure Insert_Knot
     (T, C         : Vector;
      K            : Natural;
      X            : Real;
      T_Out, C_Out : in out Vector;
      Result       : out Check_Result);

   --  C gets the coefficients of the spline on the knots T that passes
   --  through (X, Y). X has n = T'Length - K - 1 points, strictly increasing,
   --  inside [T(k), T(n]), and meets the Schoenberg-Whitney conditions. Work
   --  needs Work_Len (n, K) values. Errors: knot errors, Not_Increasing,
   --  Length_Mismatch, Outside_Grid, Invalid_Input "x", Buffer_Too_Short
   --  "work", Out_Of_Range "c".
   procedure Interpolate_Knots
     (T, X, Y : Vector;
      K       : Natural;
      C, Work : in out Vector;
      Result  : out Check_Result);

   --  The not-a-knot knots go to T (X'Length + K + 1 values) and the
   --  coefficients to C (X'Length values) of the spline of degree K through
   --  (X, Y). Errors: those of Interpolate_End.
   procedure Interpolate
     (X, Y       : Vector;
      K          : Natural;
      T, C, Work : in out Vector;
      Result     : out Check_Result);

   --  Interpolate with an end condition. Natural and clamped ends need odd K
   --  and give X'Length + K - 1 coefficients and X'Length + 2 K knots.
   --  Left and Right are used by Clamped_End only.
   --  Errors: Too_Few_Points, Not_Finite, Not_Increasing, Length_Mismatch
   --  (y, t, c, left, right), Invalid_Input (k, end), Buffer_Too_Short
   --  "work", Out_Of_Range.
   procedure Interpolate_End
     (X, Y        : Vector;
      K           : Natural;
      Kind        : End_Kind;
      Left, Right : Vector;
      T, C, Work  : in out Vector;
      Result      : out Check_Result);

   --  C gets the coefficients of the spline on the knots T that minimises
   --  the sum of squared errors at (X, Y). X is non-decreasing with at least
   --  n = T'Length - K - 1 points inside [T(k), T(n)] and meets the
   --  Schoenberg-Whitney conditions. Work needs Work_Len (n, K) values.
   --  Errors: those of Interpolate_Knots; Too_Few_Points "x".
   procedure Least_Squares
     (T, X, Y : Vector;
      K       : Natural;
      C, Work : in out Vector;
      Result  : out Check_Result);

end Ricemath_Interp.Bspline;
