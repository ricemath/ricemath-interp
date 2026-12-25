--  Floater-Hormann rational interpolation: a barycentric interpolant without real poles.
--  The caller gives every array; nothing is allocated.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Rational with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   type Evaluation (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Weights w_k = sum over i of (-1)**i * prod over j in i .. i+D, j /= k, of h/(x_k - x_j),
   --  with h the mean step. X has at least 2 increasing knots (any unit); D is in 0 .. N-1
   --  where X'Length = N; W has at least X'Length entries (its first X'Length are set).
   --  Errors in order: X count/finite/order; D > N-1: Invalid_Input "d"; W too short:
   --  Buffer_Too_Short "w".
   procedure Floater_Hormann_Weights
     (X : Vector; D : Natural; W : in out Vector; Result : out Check_Result);

   --  r(t) = (sum w_k y_k/(t-x_k)) / (sum w_k/(t-x_k)); y_k exactly at a knot. T and X share a
   --  unit; Y and the result share a unit. W has X'Length entries from the weights procedure.
   --  Errors: X, then Y and W (length, finite), T not finite: Not_Finite "t", Outside_Grid
   --  under Error_Outside, Invalid_Input "w" when the weights sum to zero at T.
   function Barycentric_Rational_Eval
     (X, Y, W : Vector; T : Real; Rule : Extrapolate := Error_Outside)
      return Evaluation;

   --  r'(t), in Y units per X unit. Errors as above; Invalid_Input "w" when the weight at
   --  the knot T is zero.
   function Barycentric_Rational_Derivative
     (X, Y, W : Vector; T : Real; Rule : Extrapolate := Error_Outside)
      return Evaluation;

   --  Weights into W, then r(t). Errors: those of the two parts, in that order.
   function Floater_Hormann
     (X, Y : Vector;
      D    : Natural;
      W    : in out Vector;
      T    : Real;
      Rule : Extrapolate := Error_Outside) return Evaluation;
end Ricemath_Interp.Rational;
