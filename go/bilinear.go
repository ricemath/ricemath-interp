package interp

// Bilinear returns [value, dz/dx, dz/dy], in z, z/x, z/y units, without allocation.
// z[i*len(y)+j] is the node (x[i],y[j]). In the selected cell, sx=(px-xi)/hx,
// sy=(py-yj)/hy, a=z00+sx*(z10-z00), b=z01+sx*(z11-z01); value=a+sy*(b-a).
// dx=g0+sy*(g1-g0), where g0=(z10-z00)/hx, g1=(z11-z01)/hx; dy=(b-a)/hy.
// Knots select the right cell; EndPiece extrapolation continues boundary cells.
// Errors: x then y have TooFewPointsError, NotFiniteError or NotIncreasingError;
// z has LengthMismatchError or NotFiniteError. Both coordinates are checked for
// InvalidInputError named p before OutsideGridError. Nonfinite results give
// OutOfRangeError named value. Each axis needs two knots; z needs len(x)*len(y).
func Bilinear[T Float](x, y, z []T, p [2]T, extrapolate Extrapolate) ([3]T, error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return [3]T{}, err
	}
	if err := CheckGrid("y", y, 2); err != nil {
		return [3]T{}, err
	}
	ny := len(y)
	if err := CheckValues("z", z, len(x)*ny); err != nil {
		return [3]T{}, err
	}
	for _, q := range p {
		if err := checkPoint("p", q); err != nil {
			return [3]T{}, err
		}
	}
	if extrapolate == ExtrapolateError && (p[0] < x[0] || p[0] > x[len(x)-1] || p[1] < y[0] || p[1] > y[ny-1]) {
		return [3]T{}, &OutsideGridError{}
	}
	i, j := FindInterval(x, p[0]), FindInterval(y, p[1])
	hx, hy := x[i+1]-x[i], y[j+1]-y[j]
	z00, z01, z10, z11 := z[i*ny+j], z[i*ny+j+1], z[(i+1)*ny+j], z[(i+1)*ny+j+1]
	sx, sy := (p[0]-x[i])/hx, (p[1]-y[j])/hy
	a, b := z00+T(sx*(z10-z00)), z01+T(sx*(z11-z01))
	g0, g1 := (z10-z00)/hx, (z11-z01)/hx
	v := [3]T{a + T(sy*(b-a)), g0 + T(sy*(g1-g0)), (b - a) / hy}
	for _, q := range v {
		if !isFinite(q) {
			return [3]T{}, &OutOfRangeError{"value"}
		}
	}
	return v, nil
}
