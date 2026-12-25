--  Tests of Ricemath_Interp.Grid for one float type (test code): ports of the
--  Rust tests of src/grid.rs and the replay of the fixture rows of the linear
--  method, which uses the grid checks and the point rule before it evaluates.

generic
   type Real is digits <>;
package Grid_Tests is

   --  Replay slope and bilinear rows and check the module properties.
   procedure Check_Interpolation;
   --  Replay every PCHIP fixture and port the Rust PCHIP properties.
   procedure Check_Pchip;
   --  Replay every spline and periodic slope fixture and port the Rust buffer tests.
   procedure Check_Spline;
   --  Replay bicubic fixtures and check tensor, node, slope and error properties.
   procedure Check_Bicubic;
   --  Replay B-spline and smoothing spline reference files; check invalid input.
   procedure Check_Splines;
   --  Check the rational interpolant on exact cubic data and invalid input.
   procedure Check_Rational;
   --  Replay the AAA reference file and check invalid input.
   procedure Check_Aaa;
   --  Replay N-dimensional grid and scattered-point reference files; check invalid input.
   procedure Check_Ndgrid;
   --  Replay the influence weights file; check the uncertainty functions and invalid input.
   procedure Check_Uncertain;
   --  Replay the sorted batch on the linear and hermite rows of the points file; check invalid input.
   procedure Check_Batch;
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
