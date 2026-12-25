package interp

import "math"

const (
	aaaMaxDegree = 60
	aaaMaxSweeps = 40
)

// AaaWorkLen returns the length of the work slice that AaaFit needs for n samples and at most
// maxDegree support points: n + n*D + 2*D*D + D with D = maxDegree.
func AaaWorkLen(n, maxDegree int) int {
	return n + n*maxDegree + 2*maxDegree*maxDegree + maxDegree
}

func aaaDot[T Float](a []T, ia int, b []T, ib, n int) T {
	var s T
	for t := 0; t < n; t++ {
		s = mulAdd(a[ia+t], b[ib+t], s)
	}
	return s
}

// aaaTriangular factors the n x m column-major matrix a (leading dimension ld) into the m x m
// upper triangular u (column-major).
func aaaTriangular[T Float](a []T, ld, n, m int, u []T) {
	kmax := n
	if m < kmax {
		kmax = m
	}
	for k := 0; k < kmax; k++ {
		col := k * ld
		n2 := n - k
		norm := sqrt(aaaDot(a, col+k, a, col+k, n2))
		if norm == 0 {
			continue
		}
		head := a[col+k]
		alpha := norm
		if head > 0 {
			alpha = -norm
		}
		a[col+k] = head - alpha
		vv := aaaDot(a, col+k, a, col+k, n2)
		if vv == 0 {
			a[col+k] = alpha
			continue
		}
		for c := k + 1; c < m; c++ {
			cc := c * ld
			s := 2 * aaaDot(a, col+k, a, cc+k, n2) / vv
			for i := k; i < n; i++ {
				a[cc+i] -= s * a[col+i]
			}
		}
		a[col+k] = alpha
		for i := k + 1; i < n; i++ {
			a[col+i] = 0
		}
	}
	for j := 0; j < m; j++ {
		for i := 0; i < m; i++ {
			var x T
			if i <= j && i < n {
				x = a[i+j*ld]
			}
			u[i+j*m] = x
		}
	}
}

func aaaRotate[T Float](u, v []T, cp, cq, m int, c, s T) {
	for i := 0; i < m; i++ {
		a, b := u[cp+i], u[cq+i]
		u[cp+i], u[cq+i] = c*a-s*b, s*a+c*b
		a, b = v[cp+i], v[cq+i]
		v[cp+i], v[cq+i] = c*a-s*b, s*a+c*b
	}
}

// aaaSmallestVector runs one-sided Jacobi rotations on the columns of u (v starts at the
// identity) and returns the index of the column of smallest norm.
func aaaSmallestVector[T Float](u, v []T, m int) int {
	for i := 0; i < m*m; i++ {
		if i%(m+1) == 0 {
			v[i] = 1
		} else {
			v[i] = 0
		}
	}
	eps := epsilon[T]()
	for sweep := 0; sweep < aaaMaxSweeps; sweep++ {
		rotated := false
		for p := 0; p < m; p++ {
			for q := p + 1; q < m; q++ {
				cp, cq := p*m, q*m
				alpha := aaaDot(u, cp, u, cp, m)
				beta := aaaDot(u, cq, u, cq, m)
				gamma := aaaDot(u, cp, u, cq, m)
				if gamma == 0 || abs(gamma) <= eps*sqrt(alpha)*sqrt(beta) {
					continue
				}
				rotated = true
				zeta := (beta - alpha) / (2 * gamma)
				t := 1 / (abs(zeta) + sqrt(1+zeta*zeta))
				if zeta < 0 {
					t = -t
				}
				c := 1 / sqrt(1+t*t)
				aaaRotate(u, v, cp, cq, m, c, c*t)
			}
		}
		if !rotated {
			break
		}
	}
	best := 0
	bestNorm := fromF64[T](math.MaxFloat32)
	if !is32[T]() {
		bestNorm = fromF64[T](math.MaxFloat64)
	}
	for j := 0; j < m; j++ {
		nj := aaaDot(u, j*m, u, j*m, m)
		if nj < bestNorm {
			bestNorm = nj
			best = j
		}
	}
	return best
}

func aaaIsSupport(idx []int, m, i int) bool {
	for _, s := range idx[:m] {
		if s == i {
			return true
		}
	}
	return false
}

func aaaBuildA[T Float](z, f []T, idx []int, m int, a []T) int {
	n := len(z)
	rows := 0
	for i := 0; i < n; i++ {
		if aaaIsSupport(idx, m, i) {
			continue
		}
		for j, sj := range idx[:m] {
			a[rows+j*n] = (f[i] - f[sj]) / (z[i] - z[sj])
		}
		rows++
	}
	return rows
}

func aaaUpdateR[T Float](z, f []T, idx []int, w, r []T) (T, error) {
	m := len(w)
	var errMax T
	for i := range z {
		if aaaIsSupport(idx, m, i) {
			r[i] = f[i]
			continue
		}
		var num, den T
		for j, sj := range idx[:m] {
			c := w[j] / (z[i] - z[sj])
			num += c * f[sj]
			den += c
		}
		value := num / den
		if !isFinite(value) {
			return 0, &OutOfRangeError{"value"}
		}
		r[i] = value
		if e := abs(f[i] - value); e > errMax {
			errMax = e
		}
	}
	return errMax, nil
}

func aaaCheckFit[T Float](z, f []T, tolerance T, maxDegree, outLen, workLen int) error {
	n := len(z)
	if len(f) != n {
		return &LengthMismatchError{"f", n, len(f)}
	}
	if n < 2 {
		return &TooFewPointsError{"z", n, 2}
	}
	for i, v := range z {
		if !isFinite(v) {
			return &NotFiniteError{"z", i}
		}
	}
	for i, v := range f {
		if !isFinite(v) {
			return &NotFiniteError{"f", i}
		}
	}
	if !isFinite(tolerance) || tolerance < 0 {
		return &InvalidInputError{"tolerance", "must be finite and 0 or more"}
	}
	if maxDegree <= 0 || maxDegree > aaaMaxDegree {
		return &InvalidInputError{"max_degree", "must be 1 to 60"}
	}
	if outLen < 3*maxDegree {
		return &BufferTooShortError{"out", 3 * maxDegree, outLen}
	}
	if need := AaaWorkLen(n, maxDegree); workLen < need {
		return &BufferTooShortError{"work", need, workLen}
	}
	for i, x := range z {
		for _, p := range z[:i] {
			if p == x {
				return &InvalidInputError{"z", "sample points must be all different"}
			}
		}
	}
	return nil
}

// aaaStore writes support points, values and weights into out.
func aaaStore[T Float](z, f []T, idx []int, w, out []T) {
	m := len(idx)
	for j, sj := range idx {
		out[j] = z[sj]
		out[m+j] = f[sj]
		out[2*m+j] = w[j]
	}
}

// aaaStats returns max|f| and the mean of f.
func aaaStats[T Float](f []T) (fmax, mean T) {
	var count T
	for _, x := range f {
		if abs(x) > fmax {
			fmax = abs(x)
		}
		mean += x
		count++
	}
	return fmax, mean / count
}

// AaaFit fits a rational approximation (AAA method) to the samples (z[i], f[i]) and returns the
// number m of support points. z are finite, all different, at least 2; f are finite with the
// same length; tolerance is finite and 0 or more (the fit stops when the largest error is at
// or below tolerance*max|f|); maxDegree is 1 to 60 (a value of len(z) or more is cut to
// len(z)-1). out needs 3*maxDegree entries; out[:m] are the support points, out[m:2m] their
// values and out[2m:3m] the weights. work needs AaaWorkLen(len(z), maxDegree) entries.
// Errors: LengthMismatchError (f), TooFewPointsError (z), NotFiniteError (z, f),
// InvalidInputError (equal points, tolerance, maxDegree), BufferTooShortError (out, work),
// OutOfRangeError (a fitted value is not finite).
func AaaFit[T Float](z, f []T, tolerance T, maxDegree int, out, work []T) (int, error) {
	if err := aaaCheckFit(z, f, tolerance, maxDegree, len(out), len(work)); err != nil {
		return 0, err
	}
	n := len(z)
	dmax := maxDegree
	if n-1 < dmax {
		dmax = n - 1
	}
	r := work[:n]
	rest := work[n:]
	a := rest[:n*maxDegree]
	rest = rest[n*maxDegree:]
	dd := maxDegree * maxDegree
	u := rest[:dd]
	v := rest[dd : 2*dd]
	wAll := rest[2*dd : 2*dd+maxDegree]

	fmax, mean := aaaStats(f)
	for i := range r {
		r[i] = mean
	}
	threshold := tolerance * fmax

	var idx [aaaMaxDegree]int
	m := 0
	for {
		pick, worst := 0, -T(1)
		for i := range f {
			if e := abs(f[i] - r[i]); e > worst {
				worst = e
				pick = i
			}
		}
		idx[m] = pick
		m++
		rows := aaaBuildA(z, f, idx[:], m, a)
		aaaTriangular(a, n, rows, m, u)
		best := aaaSmallestVector(u, v, m)
		w := wAll[:m]
		for j := range w {
			w[j] = v[best*m+j]
		}
		e, err := aaaUpdateR(z, f, idx[:], w, r)
		if err != nil {
			return 0, err
		}
		if e <= threshold || m >= dmax {
			break
		}
	}
	aaaStore(z, f, idx[:m], wAll, out)
	return m, nil
}

// AaaEval evaluates the barycentric form at x. out is the result of AaaFit cut to 3*m
// entries. At a support point the stored value is returned.
// Errors: InvalidInputError (out empty or its length not a multiple of 3), NotFiniteError (x),
// OutOfRangeError (x is at a pole).
func AaaEval[T Float](out []T, x T) (T, error) {
	if len(out) == 0 || len(out)%3 != 0 {
		return 0, &InvalidInputError{"out", "length must be 3 * m with m at least 1"}
	}
	if !isFinite(x) {
		return 0, &NotFiniteError{"x", 0}
	}
	m := len(out) / 3
	zs, fs, ws := out[:m], out[m:2*m], out[2*m:]
	var num, den T
	for j := 0; j < m; j++ {
		if x == zs[j] {
			return fs[j], nil
		}
		c := ws[j] / (x - zs[j])
		num += c * fs[j]
		den += c
	}
	value := num / den
	if !isFinite(value) {
		return 0, &OutOfRangeError{"value"}
	}
	return value, nil
}
