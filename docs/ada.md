# ricemath_interp (Ada)

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want the temperature at 10:30. `ricemath_interp` works out that missing value. This is called interpolation.
It is for engineers who write Ada 2022 and need results that are the same on every platform.
It does cubic splines, monotone PCHIP, Akima, makima, bilinear and bicubic grids, cubic evaluation with integrals, B-splines of degree 0 to 7, and smoothing splines for noisy data.
It works in `Float` (about 7 digits) and in `Long_Float` (about 16 digits).
It checks your numbers and returns an error value, not a wrong answer, when they are bad.
It uses no allocation and no exception. You give each buffer.

## Install

The crate is not in the Alire index yet. No crate named `ricemath_interp` can be fetched from the index today. Use a copy of this repository.

With Alire, make a copy of the repository, then add the crate from the folder `ada/` of the copy:

```sh
git clone https://github.com/ricemath/ricemath-interp
alr with ricemath_interp --use=<path of the copy>/ada
```

Or, from a copy of the repository, add the project file to your own project file and build with `gprbuild`:

```ada
with "path/to/ricemath-interp/ada/ricemath_interp.gpr";
```

You need an Ada 2022 compiler (GNAT 13 or newer) and `gprbuild`.

## Use

Each package with numbers is generic. You give it a float type. The type is `Float` or `Long_Float`.

```ada
with Ricemath_Interp.Grid;
with Ricemath_Interp.Pchip;

package G is new Ricemath_Interp.Grid (Long_Float);
package Slopes is new Ricemath_Interp.Pchip (Long_Float, G);
```

- `G.Vector` is an array of numbers. Its first index is any `Natural`. An index in an error counts from 0.
- A procedure gives its result in an `out` parameter. A function gives a record.
- `G.Check_Result` has the field `Ok`. When `Ok` is false, the field `Err` holds the error.
- `Message (Err)` gives the text of an error.
- `Extrapolate` is `Error_Outside` (a point outside the knots is an error) or `End_Piece` (continue the end piece).
- Slope procedures fill the buffer `D` that you give. Some need a buffer `Work`. The length is in each section.

## Example

The code and the output below come from `ada/examples/example_run.adb`. The AUnit tests keep this page equal to the program, line by line.
Build it from `ada/examples/` with `gprbuild -P example.gpr`.

<!-- code of ada/examples/example_run.adb -->

```ada
with Ada.Long_Float_Text_IO;
with Ricemath_Interp;          use Ricemath_Interp;
with Ricemath_Interp.Bilinear;
with Ricemath_Interp.Bspline;
with Ricemath_Interp.Grid;
with Ricemath_Interp.Pchip;
with Ricemath_Interp.Smoothing;

package body Example_Run is

   package Grids is new Ricemath_Interp.Grid (Long_Float);
   package Slopes is new Ricemath_Interp.Pchip (Long_Float, Grids);
   package Plane is new Ricemath_Interp.Bilinear (Long_Float, Grids);
   package Curve is new Ricemath_Interp.Bspline (Long_Float, Grids);
   package Smooth is new Ricemath_Interp.Smoothing (Long_Float, Grids);

   function Image (V : Long_Float) return String is
      Text : String (1 .. 12);
   begin
      Ada.Long_Float_Text_IO.Put (Text, V, Aft => 3, Exp => 0);
      for I in Text'Range loop
         if Text (I) /= ' ' then
            return Text (I .. Text'Last);
         end if;
      end loop;
      return Text;
   end Image;

   procedure Run (Put_Line : not null access procedure (S : String)) is
      X     : constant Grids.Vector := [0.0, 1.0, 3.0];
      Y     : constant Grids.Vector := [0.0, 1.0, 5.0];
      D     : Grids.Vector (0 .. 2) := [others => 0.0];
      Check : Grids.Check_Result;
      Axis  : constant Grids.Vector := [0.0, 1.0];
      Z     : constant Grids.Vector := [0.0, 1.0, 2.0, 3.0];
   begin
      Check := Grids.Check_Grid ("x", X, 2);
      Put_Line ("good grid: " & Boolean'Image (Check.Ok));
      Slopes.Pchip_Slopes (X, Y, D, Check);
      Put_Line ("slope at 1: " & Image (D (1)));

      declare
         Hit : constant Plane.Evaluation :=
           Plane.Bilinear (Axis, Axis, Z, [0.5, 0.5]);
      begin
         Put_Line ("bilinear value: " & Image (Hit.Value (0)));
         Put_Line ("bilinear d/dx: " & Image (Hit.Value (1)));
      end;

      declare
         Points   : constant Grids.Vector := [0.0, 1.0, 2.0, 3.0, 4.0];
         Squares  : constant Grids.Vector := [0.0, 1.0, 4.0, 9.0, 16.0];
         No_Weight : constant Grids.Vector (1 .. 0) := [others => 0.0];
         Knots    : Grids.Vector (0 .. 8) := [others => 0.0];
         Coef     : Grids.Vector (0 .. 4) := [others => 0.0];
         Work     : Grids.Vector (0 .. Curve.Work_Len (5, 3) - 1) :=
           [others => 0.0];
         Fit      : Grids.Vector (0 .. 4) := [others => 0.0];
         Slope    : Grids.Vector (0 .. 4) := [others => 0.0];
         Smooth_Work : Grids.Vector (0 .. Smooth.Work_Len (5) - 1) :=
           [others => 0.0];
         Value    : Long_Float;
         Result   : Smooth.Fit_Result;
      begin
         Curve.Interpolate (Points, Squares, 3, Knots, Coef, Work, Check);
         Curve.Value_At (Knots, Coef, 3, 2.5, Value, Check);
         Put_Line ("B-spline at 2.5: " & Image (Value));
         Smooth.Fit_Lambda
           (Points, Squares, No_Weight, 0.0, Fit, Slope, Smooth_Work, Result,
            Check);
         Put_Line ("degrees of freedom: " & Image (Result.Edf));
      end;

      Check := Grids.Check_Grid ("x", [0.0, 1.0, 1.0], 2);
      Put_Line ("bad grid: " & Message (Check.Err));
      declare
         Miss : constant Plane.Evaluation :=
           Plane.Bilinear (Axis, Axis, Z, [2.0, 0.5]);
      begin
         Put_Line ("outside: " & Message (Miss.Err));
      end;
   end Run;

end Example_Run;
```

<!-- expected output of ada/examples/example_run.adb -->

```text
good grid: TRUE
slope at 1: 1.286
bilinear value: 1.500
bilinear d/dx: 2.000
B-spline at 2.5: 6.250
degrees of freedom: 5.000
bad grid: grid x is not strictly increasing at index 2
outside: the point is outside the grid
```

The last two lines show the error case. `Check_Grid` finds a knot that is not larger than the knot before it. `Bilinear` finds a point outside the grid.

## Functions

Each function has its units, its result and its errors. A slope is in the unit of the values divided by the unit of the knots. All errors are values: no function raises an exception.


### Check_Grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Ada call:** `Grid.Check_Grid (Name : String; X : Vector; Min_Points : Natural) return Check_Result`

**Inputs:**
- `Name`: the name that the error shows. At most 64 characters.
- `X`: the knots; any one unit.
- `Min_Points`: the least number of knots; a count.

**Result:** A `Check_Result`. `Ok` is true when the list is good.

**Errors:** `Too_Few_Points`, `Not_Finite`, `Not_Increasing`.

**Example:**

```ada
R : constant G.Check_Result := G.Check_Grid ("x", [0.0, 1.0, 3.0], 2);
-- R.Ok is True
```

### Check_Values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Ada call:** `Grid.Check_Values (Name : String; V : Vector; Len : Natural) return Check_Result`

**Inputs:**
- `Name`: the name that the error shows. At most 64 characters.
- `V`: the values; any one unit.
- `Len`: the length that `V` must have; a count.

**Result:** A `Check_Result`. `Ok` is true when the list is good.

**Errors:** `Length_Mismatch` (checked first), `Not_Finite`.

**Example:**

```ada
R : constant G.Check_Result := G.Check_Values ("y", [0.0, 1.0], 3);
-- R.Ok is False: R.Err is Length_Mismatch
```

### Find_Interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Ada call:** `Grid.Find_Interval (X : Vector; T : Real) return Natural`

**Inputs:**
- `X`: the knots, at least 2, increasing. The function does not check them.
- `T`: the point; the unit of `X`.

**Result:** The number of the piece, counted from 0. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.

**Errors:** None. Use `Check_Grid` first.

**Example:**

```ada
I : constant Natural := G.Find_Interval ([0.0, 1.0, 3.0], 2.0);
-- I is 1
```

### Check_Point

**In plain words:** Tells you if a point is a finite number.

**Ada call:** `Grid.Check_Point (Name : String; T : Real) return Check_Result`

**Inputs:**
- `Name`: the name that the error shows. At most 64 characters.
- `T`: the point; any unit.

**Result:** A `Check_Result`.

**Errors:** `Invalid_Input` when `T` is not finite.

**Example:**

```ada
R : constant G.Check_Result := G.Check_Point ("t", 1.0);
-- R.Ok is True
```

### Locate

**In plain words:** Gives the piece that holds a point, and refuses a point outside the knots when the rule says so.

**Ada call:** `Grid.Locate (Name : String; X : Vector; T : Real; Rule : Extrapolate) return Locate_Result`

**Inputs:**
- `Name`: the name that the error shows.
- `X`: the knots.
- `T`: the point; the unit of `X`.
- `Rule`: `Error_Outside` or `End_Piece`.

**Result:** A `Locate_Result`. When `Ok` is true, `Index` is the piece, counted from 0.

**Errors:** `Invalid_Input`, `Outside_Grid`.

**Example:**

```ada
L : constant G.Locate_Result := G.Locate ("t", [0.0, 1.0, 3.0], 2.0, Error_Outside);
-- L.Index is 1
```

### Get

**In plain words:** Reads one element of a vector and checks the place.

**Ada call:** `Grid.Get (Values : Vector; Index : Natural; Value : out Real; Result : out Check_Result)`

**Inputs:**
- `Values`: the vector.
- `Index`: the place, counted from 0.

**Result:** `Value` is the element. `Result` tells if the place was valid.

**Errors:** `Invalid_Input` when `Index` is not in the vector.

**Example:**

```ada
G.Get ([5.0, 6.0], 1, V, R);
-- V is 6.0
```

### Set

**In plain words:** Writes one element of a vector and checks the place.

**Ada call:** `Grid.Set (Values : in out Vector; Index : Natural; Value : Real; Result : out Check_Result)`

**Inputs:**
- `Values`: the vector.
- `Index`: the place, counted from 0.
- `Value`: the new element.

**Result:** `Values` holds the new element. `Result` tells if the place was valid.

**Errors:** `Invalid_Input` when `Index` is not in the vector.

**Example:**

```ada
G.Set (Buf, 0, 9.0, R);
-- Buf (0) is 9.0
```

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Ada call:** `Cubic.Eval (X, Y, D : Vector; T : Real; Rule : Extrapolate; Values : out Triple; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 2, increasing; any unit.
- `Y`: the values, one for each knot.
- `D`: the slope at each knot; the unit of `Y` per the unit of `X`.
- `T`: the point; the unit of `X`.
- `Rule`: `Error_Outside` or `End_Piece`.

**Result:** The result `Values` has three numbers: the value, the slope, and the second derivative. The units are `Y`, `Y` per `X`, and `Y` per `X` squared.

**Errors:** Grid and value errors, `Invalid_Input` for `T`, `Outside_Grid`, and `Out_Of_Range` for a result that is not finite.

**Example:**

```ada
C.Eval (X, Y, D, 0.5, Error_Outside, V, R);
-- V (0) is the value at 0.5
```

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

**Ada call:** `Cubic.Integral (X, Y, D : Vector; A, B : Real; Rule : Extrapolate; Value : out Real; Result : out Check_Result)`

**Inputs:**
- `X`, `Y`, `D`: as for `Eval`.
- `A`: the start point; the unit of `X`.
- `B`: the end point; the unit of `X`. It may be smaller than `A`.
- `Rule`: `Error_Outside` or `End_Piece`.

**Result:** `Value` is the area; the unit of `Y` times the unit of `X`.

**Errors:** Grid and value errors, `Invalid_Input` for `A` and then `B`, `Outside_Grid`, `Out_Of_Range`.

**Example:**

```ada
C.Integral (X, Y, D, 0.0, 3.0, Error_Outside, Area, R);
-- Area is the area from 0 to 3
```

### Hermite_Local

**In plain words:** Gives the value, slope and bend of one cubic piece. Bilinear and bicubic use it.

**Ada call:** `Cubic.Hermite_Local (X0, X1, Y0, Y1, D0, D1, T : Real) return Triple`

**Inputs:**
- `X0`, `X1`: the two knots, finite.
- `Y0`, `Y1`: the values at the knots.
- `D0`, `D1`: the slopes at the knots.
- `T`: the point; the unit of `X`.

**Result:** Three numbers: the value, the slope, and the second derivative of the piece at `T`.

**Errors:** None. The caller checks the input.

**Example:**

```ada
V : constant C.Triple := C.Hermite_Local (0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.5);
-- V (0) is 0.5
```

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Ada call:** `Spline.Cubic_Spline_Slopes (X, Y : Vector; End_At : End_Condition; Work, D : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 2, finite, increasing; any unit.
- `Y`: the values, one for each knot; any unit.
- `End_At`: a record with `Kind` (`Not_A_Knot`, `Natural_Spline`, `Clamped` or `Second_Derivative`) and `Left` and `Right`. `Clamped` reads the slopes at the ends; `Second_Derivative` reads the second derivatives.
- `Work`: a buffer with at least as many elements as `X`.
- `D`: the slopes, filled by the call; the unit of `Y` per the unit of `X`.

**Result:** `D` holds the slopes.

**Errors:** Grid and value errors, `Invalid_Input` for an end value that is not finite, `Length_Mismatch` for `D`, `Buffer_Too_Short` for `Work`, `Out_Of_Range` for `D`.

**Example:**

```ada
S.Cubic_Spline_Slopes (X, Y, (Kind => Not_A_Knot, others => 0.0), Work, D, R);
```

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Ada call:** `Periodic.Periodic_Spline_Slopes (X, Y : Vector; Work, D : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 3, finite, increasing; any unit.
- `Y`: the values; the first and the last must be equal.
- `Work`: a buffer with at least twice as many elements as `X`.
- `D`: the slopes, filled by the call.

**Result:** `D` holds the slopes. The last slope equals the first.

**Errors:** Grid and value errors, `Invalid_Input` when the end values differ, `Length_Mismatch`, `Buffer_Too_Short`, `Out_Of_Range`.

**Example:**

```ada
P.Periodic_Spline_Slopes (X, Y, Work, D, R);
```

### B-splines (package Bspline)

**In plain words:** A B-spline is a smooth curve of degree 0 to 7 that you write as a sum of small bell-shaped pieces. `Interpolate` finds the curve through your points, and `Value_At` gives its value at a point. The plain call comes first; the other calls follow it.

Make the package with `package Curve is new Ricemath_Interp.Bspline (Long_Float, Grids);`. A spline of degree `K` has `n` coefficients and `n + K + 1` knots. You give every output buffer. `Work` holds `Curve.Work_Len (n, K)` values. Every call returns `Result : out Check_Result`; no call raises an exception.

- `Work_Len (N_Coef, K) return Natural`: the length of `Work`, `N_Coef * (3 * K + 2)`.
- `Interpolate (X, Y, K, T, C, Work, Result)`: the curve through the points `X`, `Y` (at least `K + 1` points, `X` increasing). `T` gets `X'Length + K + 1` knots and `C` gets `X'Length` coefficients. The ends are not-a-knot.
- `Interpolate_End (X, Y, K, Kind, Left, Right, T, C, Work, Result)`: the same with `Kind` = `Not_A_Knot_End`, `Natural_End` or `Clamped_End`. `Natural_End` and `Clamped_End` need an odd `K`; they give `X'Length + K - 1` coefficients and `X'Length + 2 * K` knots. `Clamped_End` reads `(K - 1) / 2` end derivatives of order 1, 2, ... from `Left` and `Right`.
- `Interpolate_Knots (T, X, Y, K, C, Work, Result)`: the curve through the points on knots `T` that you choose. `X` has one point for each coefficient and meets the Schoenberg-Whitney condition (each basis function has a point inside its support).
- `Least_Squares (T, X, Y, K, C, Work, Result)`: the curve on knots `T` with the smallest sum of squared errors at the points. `X` is not decreasing and has at least as many points as coefficients.
- `Value_At (T, C, K, X, Value, Result)`: the value at `X` inside the knot range, in the unit of `C`.
- `Derivative (T, C, K, X, Order, Rule, Value, Result)`: the derivative of order `Order` (unit of `C` per unit of `X` to the power `Order`). With `Rule = End_Piece`, `X` may lie outside the knot range.
- `Integral (T, C, K, A, B, Value, Result)`: the integral from `A` to `B` (unit of `C` times unit of `X`).
- `Basis (T, K, X, Values, Span, Result)`: the `K + 1` non-zero basis functions at `X`; `Span` is the index `i`, so the values belong to the functions `i - K` to `i`.
- `Basis_Derivs (T, K, X, Order, Values, Span, Result)`: the derivatives of order 0 to `Order` of those functions, row by row.
- `Insert_Knot (T, C, K, X, T_Out, C_Out, Result)`: add the knot `X`; the curve does not change. `T_Out` and `C_Out` are one longer than `T` and `C`.

**Errors:** `Too_Few_Points`, `Not_Finite` and `Not_Increasing` for the knots or the points; `Length_Mismatch` for a buffer or `C`; `Buffer_Too_Short` for `Work` or `Values`; `Invalid_Input` for a degree above 7, an even degree with natural or clamped ends, an order above the degree, a bad point or a failed Schoenberg-Whitney condition; `Outside_Grid` for a point outside the knot range; `Out_Of_Range` when a result is not finite.

**Example:**

```ada
Curve.Interpolate (X, Y, 3, Knots, Coef, Work, R);
Curve.Value_At (Knots, Coef, 3, 2.5, V, R);
```

The program of the Example section above does this for the points `x*x` and prints `B-spline at 2.5: 6.250`.

### Smoothing splines (package Smoothing)

**In plain words:** Fits a smooth curve to noisy data. The curve follows the trend and does not chase every wiggle. `Fit_Gcv` picks the amount of smoothing for you. The plain call comes first.

Make the package with `package Smooth is new Ricemath_Interp.Smoothing (Long_Float, Grids);`. `X` is increasing with at least 3 points. `W` is an empty vector (every weight 1) or has one weight above 0 for each point. `Fit` and `Slopes` have one value for each point: the fitted values (unit of `Y`) and the slopes (unit of `Y` per unit of `X`) at the knots. They are the `Y` and `D` of a piecewise cubic. `Work` has at least `Smooth.Work_Len (N)` = `7 * N` values. The result `Fit_Result` has `Lambda` (the smoothing used), `Edf` (the effective degrees of freedom, from 2 to `N`) and `Sse` (the weighted squared error).

- `Fit_Gcv (X, Y, W, Fit, Slopes, Work, Result, Status)`: chooses the smoothing by generalised cross-validation (the best score of a scan, then a refinement).
- `Fit_Sse (X, Y, W, Target, Fit, Slopes, Work, Result, Status)`: finds the smoothing so that the weighted squared error equals `Target` (above 0).
- `Fit_Lambda (X, Y, W, Lambda, Fit, Slopes, Work, Result, Status)`: uses the smoothing `Lambda` that you give (finite, not below 0). With 0 the curve is the natural cubic spline through the points.
- `Work_Len (N) return Natural`: the length of `Work`.

**Errors (in `Status`):** `Too_Few_Points`, `Not_Increasing`, `Not_Finite`, `Length_Mismatch` for `Y`, `W`, `Fit` or `Slopes`, `Buffer_Too_Short` for `Work`, `Invalid_Input` for a weight, `Lambda` or `Target`, and `Out_Of_Range`.

**Example:**

```ada
Smooth.Fit_Lambda (X, Y, No_Weight, 0.0, Fit, Slope, Work, Fit_Info, R);
```

The program of the Example section above prints `degrees of freedom: 5.000` for five points and `Lambda` 0.

### Grids in 3 and more dimensions (package Ndgrid)

**In plain words:** Gives the value between the knots of a table with 1 to 8 axes, and for 3 axes also the slopes and a smooth tricubic form.

Make the package with `package Nd is new Ricemath_Interp.Ndgrid (Long_Float, Grids);`. You pass the knots of all axes one after the other in `Axes`, and the number of knots of each axis in `Counts` (for example `[2, 3, 2]`). `Z` has the last axis changing fastest: `Z ((I * NY + J) * NW + K)` is the value at knot `(I, J, K)`. `P` has one coordinate for each axis, in the units of the axes. The calls are `Linear_ND` (value), `Linear_ND_Grad` (value and one slope for each axis in `Grad`), `Linear3` (`[value, d/dx, d/dy, d/dw]`), `Nearest_ND` (the nearest knot), `Tricubic_Slopes_Len`, `Tricubic_Slopes` (`Work` has 3 times the longest axis) and `Tricubic`. The last argument `Rule` is `Outside_Error` (the default, gives `Outside_Grid`), `Outside_Edge` or `Outside_Extend`. A result is a record with `Ok` and a `Value` or an `Err`; no exception is raised.

```ada
declare
   A : constant Vector := [0.0, 1.0];
   Z : constant Vector := [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];  --  z = x + 2 y + 3 w
   R : constant Nd.Quad_Result := Nd.Linear3 (A, A, A, Z, [0.5, 0.5, 0.5]);
begin
   --  R.Values = [3.0, 1.0, 2.0, 3.0]
   null;
end;
```

### Scattered points (package Scattered)

**In plain words:** Gives a smooth value between points that do not lie on a grid, by radial basis functions or by inverse-distance weighting.

Make the package with `package Sc is new Ricemath_Interp.Scattered (Long_Float, Grids);`. `Pts` holds the points one after the other (`Pts (I * Dim + K)`), `Dim` is 1, 2 or 3, and `Y` holds one value for each point. Call `RBF_Fit` once with a `Kernel` (`Thin_Plate` is the plain call; `Cubic`, `Gaussian` and `Multiquadric` are options), `Shape` (used by `Gaussian` and `Multiquadric`, above 0) and `Smoothing` (0 passes through every point). `Work` has `RBF_Work_Len` values and `Coef` has `RBF_Coef_Len` values; the call also gives the condition estimate. Then call `RBF_Value` for each point. `IDW_Value` is inverse-distance weighting with a whole-number `Power` (2 is usual). Two equal points give `Duplicate_Points` with both indices; a system that is too badly conditioned gives `Ill_Conditioned` and no result.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Ada call:** `Pchip.Pchip_Slopes (X, Y : Vector; D : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 2, finite, increasing; any unit.
- `Y`: the values, one for each knot; any unit.
- `D`: the slopes, filled by the call. It needs no work buffer.

**Result:** `D` holds the slopes.

**Errors:** Grid and value errors, `Length_Mismatch` for `D`, `Out_Of_Range`.

**Example:**

```ada
Slopes.Pchip_Slopes (X, Y, D, R);
```

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Ada call:** `Akima.Akima_Slopes (X, Y : Vector; D : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 2, finite, increasing; any unit.
- `Y`: the values, one for each knot; any unit.
- `D`: the slopes, filled by the call. It needs no work buffer.

**Result:** `D` holds the slopes.

**Errors:** Grid and value errors, `Length_Mismatch` for `D`, `Out_Of_Range`.

**Example:**

```ada
A.Akima_Slopes (X, Y, D, R);
```

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Ada call:** `Akima.Makima_Slopes (X, Y : Vector; D : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`: the knots, at least 2, finite, increasing; any unit.
- `Y`: the values, one for each knot; any unit.
- `D`: the slopes, filled by the call. It needs no work buffer.

**Result:** `D` holds the slopes.

**Errors:** Grid and value errors, `Length_Mismatch` for `D`, `Out_Of_Range`.

**Example:**

```ada
A.Makima_Slopes (X, Y, D, R);
```

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Ada call:** `Bilinear.Bilinear (X, Y, Z : Vector; P : Point; Rule : Extrapolate := Error_Outside) return Evaluation`

**Inputs:**
- `X`, `Y`: the knots of the two axes, at least 2 each; any unit.
- `Z`: the values, `nx * ny` of them. `Z (I * ny + J)` is the node `(I, J)`.
- `P`: the point `[X, Y]`.
- `Rule`: `Error_Outside` (the default) or `End_Piece`.

**Result:** An `Evaluation`. When `Ok` is true, `Value` has the value, the slope along `X` and the slope along `Y`.

**Errors:** Grid and value errors, `Invalid_Input` for `P`, `Outside_Grid`, `Out_Of_Range`.

**Example:**

```ada
E : constant Plane.Evaluation := Plane.Bilinear (Axis, Axis, Z, [0.5, 0.5]);
-- E.Value (0) is the value
```

### Linear_Values_Sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Ada call:** `Batch.Linear_Values_Sorted (X, Y, T : Vector; Rule : Extrapolate; Out_V : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`, `Y`: the knots (at least 2) and the values of the broken line.
- `T`: the points, finite and in order from small to large; same unit as the knots.
- `Rule`: `Error_Outside` or `End_Piece`.
- `Out_V`: the output buffer, with the same length as `T`.

**Result:** `Result.Ok` is true and the values are in `Out_V`. Each value is the value of the line at the point.

**Errors:** Grid and value errors for `X` and `Y`, `Length_Mismatch` for `out`, `Invalid_Input` for `t` (a point is not finite or is smaller than the point before it), `Outside_Grid`, `Out_Of_Range`. The values before the first bad point are written.

**Example:**

```ada
Batch.Linear_Values_Sorted ([0.0, 1.0, 3.0], [0.0, 2.0, 4.0], [0.5, 1.0, 1.5], End_Piece, Out_V, Result);
-- Out_V is [1.0, 2.0, 2.5]
```

### Cubic_Values_Sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Ada call:** `Batch.Cubic_Values_Sorted (X, Y, D, T : Vector; Rule : Extrapolate; Out_V : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`, `Y`, `D`: the knots (at least 2), the values and the slopes of the curve.
- `T`: the points, finite and in order from small to large; same unit as the knots.
- `Rule`: `Error_Outside` or `End_Piece`.
- `Out_V`: the output buffer, with the same length as `T`.

**Result:** `Result.Ok` is true and the values are in `Out_V`. Each value is the value that `Cubic.Eval` gives, with the same bits.

**Errors:** Grid and value errors for `X`, `Y` and `D`, `Length_Mismatch` for `out`, `Invalid_Input` for `t` (a point is not finite or is smaller than the point before it), `Outside_Grid`, `Out_Of_Range`. The values before the first bad point are written.

**Example:**

```ada
Batch.Cubic_Values_Sorted ([0.0, 1.0], [0.0, 1.0], [1.0, 1.0], [0.0, 0.5, 1.0], End_Piece, Out_V, Result);
-- Out_V is [0.0, 0.5, 1.0]
```

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Ada call:** `Bicubic.Bicubic_Slopes (X, Y, Z : Vector; Work, Slopes : in out Vector; Result : out Check_Result)`

**Inputs:**
- `X`, `Y`: the knots of the two axes, at least 2 each; any unit.
- `Z`: the values, `nx * ny` of them.
- `Work`: a buffer with at least `3 * max (nx, ny)` elements.
- `Slopes`: `3 * nx * ny` elements, filled by the call: the slopes along `X`, along `Y`, and the cross slopes.

**Result:** `Slopes` holds the three groups of slopes.

**Errors:** Grid and value errors, `Length_Mismatch`, `Buffer_Too_Short`, `Out_Of_Range` for a slope that is not finite.

**Example:**

```ada
B.Bicubic_Slopes (X, Y, Z, Work, Slopes, R);
```

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**Ada call:** `Bicubic.Bicubic (X, Y, Z, Slopes : Vector; P : Point; Rule : Extrapolate := Error_Outside) return Evaluation`

**Inputs:**
- `X`, `Y`, `Z`: as for `Bicubic_Slopes`.
- `Slopes`: the result of `Bicubic_Slopes`.
- `P`: the point `[X, Y]`.
- `Rule`: `Error_Outside` (the default) or `End_Piece`.

**Result:** An `Evaluation`. When `Ok` is true, `Value` has the value, the slope along `X` and the slope along `Y`.

**Errors:** Grid and value errors, `Invalid_Input` for `P`, `Outside_Grid`, `Out_Of_Range`.

**Example:**

```ada
E : constant B.Evaluation := B.Bicubic (X, Y, Z, Slopes, [0.5, 0.5]);
```

Not in this language: Linear::new, Linear::eval, Linear::value, Linear::derivative, Linear::integral, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The Ada library has no `Linear` type and no `PiecewiseCubic` type. Use `Cubic.Eval` and `Cubic.Integral` with the slopes from the slope procedures. For many sorted points use `Batch.Linear_Values_Sorted` and `Batch.Cubic_Values_Sorted`.

## Finite-difference weights and derivatives of sampled data

The package `Ricemath_Interp.Fd_Weights` is a port of `src/fd_weights.rs`; it is generic over `Real` and a `Grid` package like the others. It has at most 32 nodes or window points. A weight of order m is in 1/X^m; a derivative is in Y/X^m. Each procedure has a `Result : out Check_Result` and raises no exception for bad input.

- `Fd_Weights (X0, Nodes, Derivative_Order, W, Work, Result)`: the weights for the nodes. `W` has `Nodes'Length` values, `Work` at least as many. Example: `Fd_Weights (0.0, [-1.0, 0.0, 1.0], 1, W, Work, R)` gives `-0.5, 0.0, 0.5`.
- `Fd_Weights_All_Orders (X0, Nodes, Max_Order, W, Result)`: a table with one row of weights for each order.
- `Fd_Stencil_Uniform (Derivative_Order, Accuracy_Order, Kind, W, Count, Result)`: a standard stencil for spacing 1; `Kind` is `Central`, `Forward` or `Backward`.
- `Derivative_Sampled`, `Derivative_At`, `Derivative_Sampled_U`, `Derivative_At_U`: the derivative of data on a grid, at each sample or at one point, with the uncertainty of the samples.
- `Noise_Gain (Weights)`: `sqrt (sum c^2)`.

Errors are `Too_Few_Points`, `Not_Finite`, `Duplicate_Points`, `Not_Increasing`, `Length_Mismatch`, `Buffer_Too_Short`, `Invalid_Input`, `Outside_Grid` and `Out_Of_Range`.

## Values with uncertainty

The child package `Ricemath_Interp.Uncertain` is a port of `src/uncertain.rs`. Make it with `package Unc is new Ricemath_Interp.Uncertain (Long_Float, Grids, Splines, Cubics, Pchips, Akimas);` where each of the five packages is made from `Ricemath_Interp.Spline`, `Cubic`, `Pchip` and `Akima` with the same `Grids`. Each table point `Y (I)` has an uncertainty `U_Y (I)` (not negative). Each procedure has a `Result : out Check_Result` and raises no exception for bad input.

- `Influence_Weights_Linear (X, XQ, W, Result)` and `Influence_Weights_Cubic (X, End_At, XQ, W, Work, Result)`: the weights of each table point at `XQ`. They sum to 1. `W` has `X'Length` values; `Work` has at least `3 * X'Length` values.
- `Linear_U_Xq (X, Y, U_Y, XQ, U_Xq, Value, U, Result)`: the linear value and its uncertainty for independent points and an uncertain `XQ`. With `U_Xq = 0.0` this is `linear_u` of the C library. `Linear_U_Cov` takes the covariance matrix `Cov` (`N * N` values, by rows) in place of `U_Y`.
- `Cubic_U_Xq (X, Y, U_Y, End_At, XQ, U_Xq, Work, Value, U, Result)` and `Cubic_U_Cov`: the same for a cubic spline; `Work` has at least `4 * X'Length` values. With `U_Xq = 0.0` the first is `cubic_u` of the C library.
- `Covariance_Between_Linear (X, U_Y, XQ1, XQ2, Value, Result)` and `Covariance_Between_Cubic (X, U_Y, End_At, XQ1, XQ2, Work, Value, Result)`: the covariance of two values from one table; `Work` has at least `5 * X'Length` values.
- `Pchip_U_Xq` and `Akima_U_Xq (X, Y, U_Y, XQ, U_Xq, Work, Value, U, Rule_Switch, Result)`: the value and uncertainty by central differences; `Work` has at least `3 * X'Length` values. `Rule_Switch` is true when the linear propagation is not reliable (use a Monte Carlo run). With `U_Xq = 0.0` they are `pchip_u` and `akima_u` of the C library.

Errors are the errors of the Rust functions: `Too_Few_Points`, `Not_Increasing`, `Not_Finite`, `Length_Mismatch`, `Buffer_Too_Short`, `Invalid_Input` (a negative uncertainty or variance), `Outside_Grid` and `Out_Of_Range`. Example: `Unc.Linear_U_Xq ([0.0, 1.0], [10.0, 20.0], [0.2, 0.2], 0.5, 0.0, V, U, R)` gives `V = 15.0` and `U = 0.1414`. The test is `Check_Uncertain` of `ada/tests`; it replays `tests/uncertain_data/weights.tsv` and checks the hand cases and the invalid input.

## Coverage of the C header

The test `Each C function is in ada/src or has a reason` (`ada/tests/coverage_check.adb`) reads `capi/include/ricemath_interp.h` and fails with the name of each C function that Ada does not have. Some functions have another name in Ada: `bspline_value` is `Bspline.Value_At`, `aaa_fit` is `Aaa.Fit`, `cubic_eval` is `Cubic.Eval`, and `smoothing_spline_lambda`, `smoothing_spline_sse` and `smoothing_spline_gcv` are `Smoothing.Fit_Lambda`, `Fit_Sse` and `Fit_Gcv`. Ada does not have these, for the reason given: `version` (the constant `Version`), `status_name`, `error_kind` and `error_kind_name` (the `Error` record and `Message` give them), and `linear_eval` and `linear_integral` (there is no one-dimensional linear package; `Bilinear` and `Grid.Locate` give the method). `linear_values_sorted` and `cubic_values_sorted` are `Batch.Linear_Values_Sorted` and `Batch.Cubic_Values_Sorted`.

## Rational interpolation without poles

The child package `RiceMath_Interp.Rational` has `Floater_Hormann_Weights (X, D, W)`, `Barycentric_Rational_Eval`, `Barycentric_Rational_Derivative` and `Floater_Hormann`. `X` is strictly increasing with at least 2 nodes; `D` is from 0 to N-1, and 3 is a good start. `W` has one weight for each node. The errors are the same as for the Rust functions: too few nodes, nodes that do not increase, a value that is not finite, `D` above N-1, and a `W` that is too short (`Buffer_Too_Short`). The tests are in `Check_Rational` of `ada/tests`.

## Rational approximation (AAA)

The child package `RiceMath_Interp.Aaa` has `Work_Len (N, Max_Degree)`, `Fit (Z, F, Tolerance, Max_Degree, Output, Work, Result)` and `Eval (Output, X)`. `Z` has at least 2 finite, different values; `F` has the same length; `Tolerance` is finite and 0 or more; `Max_Degree` is 1 to 60. `Output` has `3 * Max_Degree` entries and `Work` has `Work_Len (Z'Length, Max_Degree)` entries. `Result.M` is the number of support points; `Output (0 .. 3 * Result.M - 1)` holds the support points, their values and the weights. `Eval` gives the value at `X` in the unit of `F`. The errors are values, as for the Rust functions: `Too_Few_Points`, `Not_Finite`, `Length_Mismatch`, `Invalid_Input`, `Buffer_Too_Short` and `Out_Of_Range` (a pole). Example: samples of `1/(x+1)` at `x = 0 .. 5` give `M = 2`, and `Eval` at `2.5` gives `0.285714`. The test is `Check_Aaa` of `ada/tests`; it replays `tests/aaa_data/aaa.tsv` (in `Long_Float`; the `Float` run checks the example and the invalid input) and checks this example.


## Errors

An error is a value of the type `Error`. The field `Kind` tells which one it is. `Message` gives the text.

| Kind | Text |
|---|---|
| `Too_Few_Points` | `grid x has 1 points, needs at least 2` |
| `Not_Increasing` | `grid x is not strictly increasing at index 2` |
| `Not_Finite` | `y[1] is not finite` |
| `Length_Mismatch` | `y has length 2, expected 3` |
| `Buffer_Too_Short` | `work has length 3, needs at least 6` |
| `Invalid_Input` | `invalid input y: endpoint values must be equal` |
| `Outside_Grid` | `the point is outside the grid` |
| `Out_Of_Range` | `d is out of the range of the float type` |

## Results

The Ada code takes the steps of the Rust code. A product that feeds a sum is not fused: the build uses `-ffp-contract=off`. The results are within the tolerances of the Rust tests.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md) has every release.

- **Ada 0.1.1:** the first version of the Ada library. It has the grid checks, the slopes (not-a-knot, natural, clamped, second derivative given, periodic, PCHIP, Akima and makima), cubic evaluation with integrals, and bilinear and bicubic grids.

## Licence

MIT or Apache 2.0, at your option.

## Help

Report a problem or ask a question at [the issues page](https://github.com/ricemath/ricemath-interp/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
