package interp

// Interpolation on a rectilinear grid in 3 and more dimensions. Each axis is
// strictly increasing with at least 2 knots; 1 to 8 axes. z is row-major, last
// axis fastest: z[((i0*n1+i1)*n2+i2)...]. For 3 axes of nx, ny, nw knots the
// value at (x[i],y[j],w[k]) is z[(i*ny+j)*nw+k], the order of Bilinear.

const maxAxes = 8

var axisNames = [maxAxes]string{"axes[0]", "axes[1]", "axes[2]", "axes[3]", "axes[4]", "axes[5]", "axes[6]", "axes[7]"}

// Outside selects what happens for a point outside the grid.
// The zero value is OutsideError.
type Outside int

const (
	// OutsideError returns OutsideGridError.
	OutsideError Outside = iota
	// OutsideEdge moves each coordinate outside an axis to the end of that axis;
	// the gradient component of that axis is 0.
	OutsideEdge
	// OutsideExtend continues the end cell (linear or cubic).
	OutsideExtend
)

// String returns the name of the rule; it has no units and returns no error.
func (o Outside) String() string {
	return map[Outside]string{OutsideError: "Error", OutsideEdge: "Edge", OutsideExtend: "Extend"}[o]
}

// place returns the coordinate to use on one axis and whether it was moved to the edge.
func place[T Float](x []T, t T, mode Outside) (T, bool, error) {
	first, last := x[0], x[len(x)-1]
	if t >= first && t <= last {
		return t, false, nil
	}
	switch mode {
	case OutsideExtend:
		return t, false, nil
	case OutsideEdge:
		if t < first {
			return first, true, nil
		}
		return last, true, nil
	}
	return 0, false, &OutsideGridError{}
}

// checkAxes checks the axes and z; it returns the number of values.
func checkAxes[T Float](axes [][]T, z []T) (int, error) {
	if len(axes) < 1 || len(axes) > maxAxes {
		return 0, &InvalidInputError{"axes", "the number of axes must be from 1 to 8"}
	}
	n := 1
	for k, a := range axes {
		if err := CheckGrid(axisNames[k], a, 2); err != nil {
			return 0, err
		}
		if n > (1<<62)/len(a) {
			return 0, &InvalidInputError{"axes", "the number of grid values is too large"}
		}
		n *= len(a)
	}
	return n, CheckValues("z", z, n)
}

func checkP[T Float](axes [][]T, p []T) error {
	if len(p) != len(axes) {
		return &LengthMismatchError{"p", len(axes), len(p)}
	}
	for _, t := range p {
		if err := checkPoint("p", t); err != nil {
			return err
		}
	}
	return nil
}

func finiteValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &OutOfRangeError{"value"}
	}
	return v, nil
}

// linearCore is the multilinear interpolation; grad may be nil.
func linearCore[T Float](axes [][]T, z, p []T, outside Outside, grad []T, wantGrad bool) (T, error) {
	if _, err := checkAxes(axes, z); err != nil {
		return 0, err
	}
	if err := checkP(axes, p); err != nil {
		return 0, err
	}
	dims := len(axes)
	if wantGrad && len(grad) != dims {
		return 0, &LengthMismatchError{"grad", dims, len(grad)}
	}
	var s, h [maxAxes]T
	var moved [maxAxes]bool
	var stride [maxAxes]int
	acc := 1
	for k := dims - 1; k >= 0; k-- {
		stride[k] = acc
		acc *= len(axes[k])
	}
	base := 0
	for k := range dims {
		x := axes[k]
		t, edge, err := place(x, p[k], outside)
		if err != nil {
			return 0, err
		}
		i := FindInterval(x, t)
		hk := x[i+1] - x[i]
		h[k], s[k], moved[k] = hk, (t-x[i])/hk, edge
		base += i * stride[k]
	}
	corners := 1 << dims
	var buf, work [1 << maxAxes]T
	// Corner c has bit (dims-1-k) set when it is the upper knot of axis k.
	for c := range corners {
		off := base
		for k := range dims {
			if (c>>(dims-1-k))&1 == 1 {
				off += stride[k]
			}
		}
		buf[c] = z[off]
	}
	if wantGrad {
		for want := range dims {
			copy(work[:corners], buf[:corners])
			size := corners
			for k := range dims {
				size /= 2
				for c := range size {
					a, b := work[c], work[c+size]
					switch {
					case k != want:
						work[c] = a + T(s[k]*(b-a))
					case moved[k]:
						work[c] = 0
					default:
						work[c] = (b - a) / h[k]
					}
				}
			}
			v, err := finiteValue(work[0])
			if err != nil {
				return 0, err
			}
			grad[want] = v
		}
	}
	size := corners
	for k := range dims {
		size /= 2
		for c := range size {
			a, b := buf[c], buf[c+size]
			buf[c] = a + T(s[k]*(b-a))
		}
	}
	return finiteValue(buf[0])
}

// LinearND returns the multilinear interpolation of z at p on N axes (1 to 8),
// in z units. axes[k] holds the knots of axis k (axis units), p one coordinate
// for each axis. In the cell of p the 2^N corner values are folded one axis at
// a time, a+s(b-a), first axis first; for 2 axes the result equals Bilinear bit
// for bit. Errors: InvalidInputError named axes (0 or more than 8 axes);
// TooFewPointsError, NotFiniteError, NotIncreasingError named axes[k];
// LengthMismatchError for z and p; NotFiniteError for z; InvalidInputError named
// p; OutsideGridError under OutsideError; OutOfRangeError named value.
func LinearND[T Float](axes [][]T, z, p []T, outside Outside) (T, error) {
	return linearCore(axes, z, p, outside, nil, false)
}

// LinearNDGrad is LinearND with the partial derivatives written to grad
// (length N, z units per axis unit). At a cell face the cell on the right is
// used. Under OutsideEdge the component of a moved axis is 0. A wrong length of
// grad gives LengthMismatchError named grad.
func LinearNDGrad[T Float](axes [][]T, z, p []T, outside Outside, grad []T) (T, error) {
	return linearCore(axes, z, p, outside, grad, true)
}

// Linear3 returns [value, d/dx, d/dy, d/dw] for linear interpolation on a 3-D
// grid; z[(i*len(y)+j)*len(w)+k] is the value at (x[i],y[j],w[k]). The method
// and errors are those of LinearNDGrad with 3 axes.
func Linear3[T Float](x, y, w, z []T, p [3]T, outside Outside) ([4]T, error) {
	var g [3]T
	v, err := linearCore([][]T{x, y, w}, z, p[:], outside, g[:], true)
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{v, g[0], g[1], g[2]}, nil
}

// NearestND returns the value at the knot nearest to p on N axes (1 to 8). On
// each axis the nearest knot is taken; at the middle of two knots the lower
// one. OutsideEdge and OutsideExtend both give the edge knot. The errors are
// those of LinearND.
func NearestND[T Float](axes [][]T, z, p []T, outside Outside) (T, error) {
	if _, err := checkAxes(axes, z); err != nil {
		return 0, err
	}
	if err := checkP(axes, p); err != nil {
		return 0, err
	}
	off := 0
	for k, x := range axes {
		t, _, err := place(x, p[k], outside)
		if err != nil {
			return 0, err
		}
		i := FindInterval(x, t)
		pick := i + 1
		if t-x[i] <= x[i+1]-t {
			pick = i
		}
		off = off*len(x) + pick
	}
	return z[off], nil
}

// TricubicSlopesLen returns 7*nx*ny*nw, the length of the slopes slice of TricubicSlopes.
func TricubicSlopesLen(nx, ny, nw int) int { return 7 * nx * ny * nw }

// along writes the not-a-knot slopes along one axis of src into dst.
func along[T Float](x []T, stride int, src, dst, work []T) error {
	m := len(x)
	line, scratch, d := work[:m], work[m:2*m], work[2*m:3*m]
	for o := range len(src) / m {
		start := (o/stride)*(stride*m) + o%stride
		for i := range m {
			line[i] = src[start+i*stride]
		}
		if err := CubicSplineSlopes(x, line, NotAKnot[T](), scratch, d); err != nil {
			return &OutOfRangeError{"slopes"}
		}
		for i := range m {
			dst[start+i*stride] = d[i]
		}
	}
	return nil
}

// TricubicSlopes fills slopes with the 7 blocks zx, zy, zxy, zw, zxw, zyw, zxyw
// of n=nx*ny*nw values each (TricubicSlopesLen), the tensor form of
// BicubicSlopes with not-a-knot splines. work needs 3*max(nx,ny,nw) values.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError named axes[k];
// LengthMismatchError for z and slopes; BufferTooShortError named work;
// OutOfRangeError named slopes.
func TricubicSlopes[T Float](x, y, w, z, work, slopes []T) error {
	axes := [][]T{x, y, w}
	n, err := checkAxes(axes, z)
	if err != nil {
		return err
	}
	if len(slopes) != 7*n {
		return &LengthMismatchError{"slopes", 7 * n, len(slopes)}
	}
	m := max(len(x), len(y), len(w))
	if len(work) < 3*m {
		return &BufferTooShortError{"work", 3 * m, len(work)}
	}
	strides := [3]int{len(y) * len(w), len(w), 1}
	// Block mask-1 is made from the block with the lowest bit of mask removed,
	// by the slope along the axis of that bit (bit 0 x, bit 1 y, bit 2 w).
	for mask := 1; mask < 8; mask++ {
		bit := 0
		for mask>>bit&1 == 0 {
			bit++
		}
		from := mask & (mask - 1)
		src := z
		if from != 0 {
			src = slopes[(from-1)*n : from*n]
		}
		if err := along(axes[bit], strides[bit], src, slopes[(mask-1)*n:mask*n], work); err != nil {
			return err
		}
	}
	for _, q := range slopes {
		if !isFinite(q) {
			return &OutOfRangeError{"slopes"}
		}
	}
	return nil
}

// Tricubic returns [value, d/dx, d/dy, d/dw] on a 3-D grid. In the cell of p it
// does cubic Hermite interpolation along x on the four cell edges, then y, then
// w, with z and the slopes of TricubicSlopes (7n values for the same x, y, w, z).
// A function that is cubic in each variable is returned within rounding when
// each axis has 4 or more knots. Under OutsideEdge the gradient component of a
// moved axis is 0. Errors: those of TricubicSlopes for the axes and z;
// LengthMismatchError for slopes; InvalidInputError named p; OutsideGridError
// under OutsideError; OutOfRangeError named value.
func Tricubic[T Float](x, y, w, z, slopes []T, p [3]T, outside Outside) ([4]T, error) {
	axes := [][]T{x, y, w}
	n, err := checkAxes(axes, z)
	if err != nil {
		return [4]T{}, err
	}
	if err := CheckValues("slopes", slopes, 7*n); err != nil {
		return [4]T{}, err
	}
	if err := checkP(axes, p[:]); err != nil {
		return [4]T{}, err
	}
	var t [3]T
	var moved [3]bool
	var cell [3]int
	for k := range 3 {
		v, e, err := place(axes[k], p[k], outside)
		if err != nil {
			return [4]T{}, err
		}
		t[k], moved[k], cell[k] = v, e, FindInterval(axes[k], v)
	}
	i, j, k := cell[0], cell[1], cell[2]
	ny, nw := len(y), len(w)
	xs := [2]T{x[i], x[i+1]}
	ys := [2]T{y[j], y[j+1]}
	ws := [2]T{w[k], w[k+1]}
	at := func(ix, iy, iw int) int { return ((i+ix)*ny+(j+iy))*nw + (k + iw) }
	hv := func(s, a, b [2]T, q T) [2]T {
		r := hermiteLocal(s, a, b, q)
		return [2]T{r[0], r[1]}
	}
	var fw [2][6]T
	for iw := range 2 {
		var ex [2][4][2]T
		for iy := range 2 {
			a, b := at(0, iy, iw), at(1, iy, iw)
			// value field and its x slope: z/zx, zy/zxy, zw/zxw, zyw/zxyw.
			vblk := [4]int{-1, 1, 3, 5}
			dblk := [4]int{0, 2, 4, 6}
			for q := range 4 {
				va, vb := z[a], z[b]
				if vblk[q] >= 0 {
					va, vb = slopes[vblk[q]*n+a], slopes[vblk[q]*n+b]
				}
				da, db := slopes[dblk[q]*n+a], slopes[dblk[q]*n+b]
				ex[iy][q] = hv(xs, [2]T{va, vb}, [2]T{da, db}, t[0])
			}
		}
		r0 := hv(ys, [2]T{ex[0][0][0], ex[1][0][0]}, [2]T{ex[0][1][0], ex[1][1][0]}, t[1])
		r1 := hv(ys, [2]T{ex[0][0][1], ex[1][0][1]}, [2]T{ex[0][1][1], ex[1][1][1]}, t[1])
		r2 := hv(ys, [2]T{ex[0][2][0], ex[1][2][0]}, [2]T{ex[0][3][0], ex[1][3][0]}, t[1])
		r3 := hv(ys, [2]T{ex[0][2][1], ex[1][2][1]}, [2]T{ex[0][3][1], ex[1][3][1]}, t[1])
		fw[iw] = [6]T{r0[0], r0[1], r1[0], r2[0], r2[1], r3[0]}
	}
	f0, fy0, fx0, g0, _, gx0 := fw[0][0], fw[0][1], fw[0][2], fw[0][3], fw[0][4], fw[0][5]
	f1, fy1, fx1, g1, _, gx1 := fw[1][0], fw[1][1], fw[1][2], fw[1][3], fw[1][4], fw[1][5]
	gy0, gy1 := fw[0][4], fw[1][4]
	vw := hv(ws, [2]T{f0, f1}, [2]T{g0, g1}, t[2])
	dx := hv(ws, [2]T{fx0, fx1}, [2]T{gx0, gx1}, t[2])
	dy := hv(ws, [2]T{fy0, fy1}, [2]T{gy0, gy1}, t[2])
	out := [4]T{vw[0], dx[0], dy[0], vw[1]}
	for q := range 3 {
		if moved[q] {
			out[q+1] = 0
		}
	}
	for _, q := range out {
		if !isFinite(q) {
			return [4]T{}, &OutOfRangeError{"value"}
		}
	}
	return out, nil
}
