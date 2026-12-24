--  Natural cubic smoothing splines. A port of src/smoothing.rs.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Smoothing with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  The result of a fit: the smoothing parameter Lambda that was used
   --  (weights times Y squared per X cubed), the effective degrees of
   --  freedom Edf (between 2 and n) and the weighted squared error Sse
   --  (Y squared times weight).
   type Fit_Result is record
      Lambda : Real := 0.0;
      Edf    : Real := 0.0;
      Sse    : Real := 0.0;
   end record;

   --  Work length for N points: 7 N.
   function Work_Len (N : Natural) return Natural;

   --  Fit the natural cubic smoothing spline of (X, Y) for the parameter
   --  Lambda: it minimises sum w(i) (y(i) - g(i))^2 + Lambda integral g''^2.
   --  X is strictly increasing with at least 3 points. W is empty (unit
   --  weights) or has one weight above 0 for each point. Fit gets the fitted
   --  values (Y unit) and Slopes the slopes (Y per X) at the knots, n values
   --  each; they are the y and d of a piecewise cubic. Work needs Work_Len (n)
   --  values. Lambda is finite and not negative.
   --  Errors: Too_Few_Points, Not_Increasing, Not_Finite, Length_Mismatch
   --  (y, w, fit, slopes), Buffer_Too_Short "work", Invalid_Input (w, lambda),
   --  Out_Of_Range.
   procedure Fit_Lambda
     (X, Y, W            : Vector;
      Lambda             : Real;
      Fit, Slopes, Work  : in out Vector;
      Result             : out Fit_Result;
      Status             : out Check_Result);

   --  Find Lambda so that the weighted squared error equals Target (Y
   --  squared times weight), then fit as Fit_Lambda. Target is finite and
   --  above 0 and lies between the error at the smallest and the largest
   --  Lambda of the search. Errors: those of Fit_Lambda, Invalid_Input "target".
   procedure Fit_Sse
     (X, Y, W            : Vector;
      Target             : Real;
      Fit, Slopes, Work  : in out Vector;
      Result             : out Fit_Result;
      Status             : out Check_Result);

   --  Choose Lambda by generalised cross-validation, then fit as Fit_Lambda.
   --  Result carries the chosen Lambda. Errors: those of Fit_Lambda.
   procedure Fit_Gcv
     (X, Y, W            : Vector;
      Fit, Slopes, Work  : in out Vector;
      Result             : out Fit_Result;
      Status             : out Check_Result);

end Ricemath_Interp.Smoothing;
