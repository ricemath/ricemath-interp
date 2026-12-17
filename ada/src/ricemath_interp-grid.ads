--  The grid checks, the interval search and the rule for points outside the
--  grid. A port of src/grid.rs. Every method checks the grid, then the values,
--  in the order of its parameters, so the first bad input names the error.

generic
   type Real is digits <>;
package Ricemath_Interp.Grid with
    SPARK_Mode => Off  --  Float comparisons are outside SPARK.
is

   --  Knots or values. The first index is any Natural; an error index counts
   --  from 0 at the first element, as in Rust.
   type Vector is array (Natural range <>) of Real;

   --  Ok, or the error of the first bad input.
   type Check_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Err : Error;
      end case;
   end record;

   --  The piece of a point, or the error.
   type Locate_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Index : Natural;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Check a grid of knots: at least Min_Points points, every point finite,
   --  strictly increasing.
   --  Formula: the count first; then for each index from 0, the point is
   --  finite and greater than the point before it.
   --  Units: X is in any one unit; Min_Points is a count of points.
   --  Errors: Too_Few_Points (count), Not_Finite (a knot is NaN or infinite),
   --  Not_Increasing (a knot is not greater than the one before it).
   function Check_Grid
     (Name : String; X : Vector; Min_Points : Natural) return Check_Result
   with Pre => Name'Length <= Max_Text;

   --  Check a slice of values: its length is Len and every value is finite.
   --  Formula: the length first; then the first index with a bad value.
   --  Units: V is in any one unit and need not be ordered.
   --  Errors: Length_Mismatch (checked first), Not_Finite (first such index).
   function Check_Values
     (Name : String; V : Vector; Len : Natural) return Check_Result
   with Pre => Name'Length <= Max_Text;

   --  The index I of the piece [X(I), X(I+1)] that holds T, by binary search.
   --  Formula: X(I) <= T < X(I+1) gives I; T >= the last knot gives n - 2;
   --  T < the first knot gives 0. A grid with fewer than 2 points gives 0.
   --  A NaN T gives 0.
   --  Units: X and T share one unit. No errors; the grid is not checked.
   function Find_Interval (X : Vector; T : Real) return Natural;

   --  Check that a point is finite.
   --  Errors: Invalid_Input with the name and the reason "must be finite".
   function Check_Point (Name : String; T : Real) return Check_Result
   with Pre => Name'Length <= Max_Text;

   --  The piece of a point after the checks of a point.
   --  Formula: T finite; inside [X(first), X(last)] unless Rule is End_Piece.
   --  Units: X and T share one unit.
   --  Errors: Invalid_Input (T not finite, or an empty grid), Outside_Grid.
   function Locate
     (Name : String; X : Vector; T : Real; Rule : Extrapolate)
      return Locate_Result
   with Pre => Name'Length <= Max_Text;

   --  Read the element at Index (from 0). Error: Invalid_Input "index",
   --  "outside validated slice" when Index is not in the vector.
   procedure Get
     (Values : Vector;
      Index  : Natural;
      Value  : out Real;
      Result : out Check_Result);

   --  Write the element at Index (from 0). The same error as Get.
   procedure Set
     (Values : in out Vector;
      Index  : Natural;
      Value  : Real;
      Result : out Check_Result);

end Ricemath_Interp.Grid;
