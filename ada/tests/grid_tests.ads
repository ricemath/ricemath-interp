--  Tests of Ricemath_Interp.Grid for one float type (test code): ports of the
--  Rust tests of src/grid.rs and the replay of the fixture rows of the linear
--  method, which uses the grid checks and the point rule before it evaluates.

with Ricemath_Interp;
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
package Grid_Tests is

   package G is new Ricemath_Interp.Grid (Real);
   --  Parse fixture input lists without a second parser.
   function List (Field : String) return G.Vector;
   --  Fixture spelling of an error, shared by module replays.
   function Code (E : Ricemath_Interp.Error) return String;

   --  The checks of a grid, in order (Rust test grid_checks_in_order).
   procedure Check_Order;

   --  The rule for the piece of a point (Rust test interval_rule).
   procedure Interval_Rule;

   --  The rule for a point outside the grid (Rust test outside_rule).
   procedure Outside_Rule;

   --  The checked access (Rust test checked_access_rejects_invalid_indices).
   procedure Checked_Access;

   --  Replay the rows of item "linear" of a points file. Rows gets the number
   --  of rows replayed, Error_Rows the number of them that must fail.
   procedure Replay (Path : String; Rows, Error_Rows : out Natural);

end Grid_Tests;
