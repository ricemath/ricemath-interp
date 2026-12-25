# Methods of src/bicubic.rs

## bicubic_slopes

Computes the node slopes `zx`, `zy`, `zxy` of the not-a-knot tensor cubic spline on a rectilinear grid. `zx`: for each grid line `j` of constant `y`, the not-a-knot slopes along x (`cubic_spline_slopes`). `zy`: the same along y for each `i`. `zxy`: the slopes along y of `zx`, for each `i`. The spec cites de Boor, A Practical Guide to Splines (tensor product splines); not read.

## bicubic

Calculates the value, `dz/dx` and `dz/dy` at a point `(px, py)` in the cell `(i, j)`. The code forms the 1-D cubic Hermite form along x on the two cell edges `j` and `j+1`, from the values `z`, the slopes `zx`, and the y-slopes `zy` and `zxy`; then the Hermite form along y between the two edge results. The derivatives follow from the same steps. A point outside the grid gives an error. Source: de Boor (tensor product splines); not read.
