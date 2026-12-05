package interp

// BicubicSlopes writes zx, zy, zxy in three consecutive blocks of len(x)*len(y),
// with units z/x, z/y, z/(x*y). Values use z[i*len(y)+j]. Each line solves the
// not-a-knot cubic spline equations; zxy is the y derivative of zx. Two knots
// give a line, three a parabola. No allocation is needed.
// Checks x then y (TooFewPointsError, NotFiniteError, NotIncreasingError),
// then z (LengthMismatchError, NotFiniteError), then slopes (LengthMismatchError:
// exactly 3*len(x)*len(y)), then work (BufferTooShortError: at least
// 3*max(len(x),len(y))). A spline failure or nonfinite derivative returns
// OutOfRangeError named slopes.
func BicubicSlopes[T Float](x []T, y []T, z []T, work []T, slopes []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	if err := CheckGrid("y", y, 2); err != nil {
		return err
	}
	nx, ny := len(x), len(y)
	n, m := nx*ny, max(nx, ny)
	if err := CheckValues("z", z, n); err != nil {
		return err
	}
	if len(slopes) != 3*n {
		return &LengthMismatchError{"slopes", 3 * n, len(slopes)}
	}
	if len(work) < 3*m {
		return &BufferTooShortError{"work", 3 * m, len(work)}
	}
	zx, zy, zxy := slopes[:n], slopes[n:2*n], slopes[2*n:]
	line, scratch, d := work[:m], work[m:2*m], work[2*m:]
	for j := range ny {
		for i := range nx {
			line[i] = z[i*ny+j]
		}
		if err := CubicSplineSlopes(x, line[:nx], NotAKnot[T](), scratch, d[:nx]); err != nil {
			return &OutOfRangeError{"slopes"}
		}
		for i := range nx {
			zx[i*ny+j] = d[i]
		}
	}
	for i := range nx {
		a, b := i*ny, (i+1)*ny
		if err := CubicSplineSlopes(y, z[a:b], NotAKnot[T](), scratch, zy[a:b]); err != nil {
			return &OutOfRangeError{"slopes"}
		}
		if err := CubicSplineSlopes(y, zx[a:b], NotAKnot[T](), scratch, zxy[a:b]); err != nil {
			return &OutOfRangeError{"slopes"}
		}
	}
	for _, q := range slopes {
		if !isFinite(q) {
			return &OutOfRangeError{"slopes"}
		}
	}
	return nil
}

// Bicubic returns [value, dz/dx, dz/dy], in z, z/x, z/y units, without allocation.
// The tensor Hermite formula first interpolates values and y derivatives along
// x on both y edges, then interpolates those results along y. The x derivatives
// of the edges similarly give dz/dx. z[i*len(y)+j] is the node (x[i],y[j]);
// slopes has the three blocks zx, zy, zxy from BicubicSlopes.
// Checks x, y, z, slopes in order (TooFewPointsError, NotIncreasingError,
// NotFiniteError, LengthMismatchError). z needs len(x)*len(y) entries and slopes
// three times that. Nonfinite coordinates give InvalidInputError named p before
// OutsideGridError under ExtrapolateError. EndPiece extends the boundary patch.
// Any nonfinite result gives OutOfRangeError named value.
func Bicubic[T Float](x []T, y []T, z []T, slopes []T, p [2]T, extrapolate Extrapolate) ([3]T, error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return [3]T{}, err
	}
	if err := CheckGrid("y", y, 2); err != nil {
		return [3]T{}, err
	}
	n := len(x) * len(y)
	if err := CheckValues("z", z, n); err != nil {
		return [3]T{}, err
	}
	if err := CheckValues("slopes", slopes, 3*n); err != nil {
		return [3]T{}, err
	}
	for _, q := range p {
		if err := checkPoint("p", q); err != nil {
			return [3]T{}, err
		}
	}
	if extrapolate == ExtrapolateError && (p[0] < x[0] || p[0] > x[len(x)-1] || p[1] < y[0] || p[1] > y[len(y)-1]) {
		return [3]T{}, &OutsideGridError{}
	}
	i, j := FindInterval(x, p[0]), FindInterval(y, p[1])
	var edge [2][4]T
	for k := range edge {
		a, b := i*len(y)+j+k, (i+1)*len(y)+j+k
		xs := [2]T{x[i], x[i+1]}
		f := hermiteLocal(xs, [2]T{z[a], z[b]}, [2]T{slopes[a], slopes[b]}, p[0])
		g := hermiteLocal(xs, [2]T{slopes[n+a], slopes[n+b]}, [2]T{slopes[2*n+a], slopes[2*n+b]}, p[0])
		edge[k] = [4]T{f[0], f[1], g[0], g[1]}
	}
	ys := [2]T{y[j], y[j+1]}
	v := hermiteLocal(ys, [2]T{edge[0][0], edge[1][0]}, [2]T{edge[0][2], edge[1][2]}, p[1])
	vx := hermiteLocal(ys, [2]T{edge[0][1], edge[1][1]}, [2]T{edge[0][3], edge[1][3]}, p[1])
	result := [3]T{v[0], vx[0], v[1]}
	for _, q := range result {
		if !isFinite(q) {
			return [3]T{}, &OutOfRangeError{"value"}
		}
	}
	return result, nil
}
