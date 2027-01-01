package interp

import (
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// notInGo lists the C functions that Go does not have, each with its reason.
var notInGo = map[string]string{
	"error_kind":      "Go gives each error as a typed error value; there is no error code to name",
	"error_kind_name": "Go gives each error as a typed error value; there is no error code to name",
	"status_name":     "Go gives each error as a typed error value; there is no status code to name",
	"version":         "the Go module version is the module tag",
}

var (
	cNameRe = regexp.MustCompile(`rm_interp_([a-z0-9_]+)\(`)
	goFunc  = regexp.MustCompile(`(?m)^func (?:\([a-z]+ ([A-Za-z0-9]+)(?:\[[^\]]*\])?\) )?([A-Z][A-Za-z0-9]*)`)
)

// goNames returns the lower-case names of the functions and of the methods
// (type name then method name) of the source texts.
func goNames(sources []string) map[string]bool {
	names := map[string]bool{}
	for _, s := range sources {
		for _, m := range goFunc.FindAllStringSubmatch(s, -1) {
			names[strings.ToLower(m[1]+m[2])] = true
		}
	}
	return names
}

// missingFromGo returns the C names of the header that no function of the sources has.
func missingFromGo(header string, sources []string) []string {
	names := goNames(sources)
	var missing []string
	seen := map[string]bool{}
	for _, m := range cNameRe.FindAllStringSubmatch(header, -1) {
		c := m[1]
		if strings.HasSuffix(c, "_f32") || seen[c] {
			continue
		}
        // The number forms of this language come with their own task.
        base := strings.TrimSuffix(strings.TrimSuffix(c, "_ratio"), "_i64")
        if base != c && names[strings.ReplaceAll(base, "_", "")] {
            continue
        }
		seen[c] = true
		if _, ok := notInGo[c]; ok {
			continue
		}
		flat := strings.ReplaceAll(c, "_", "")
		alias := strings.Replace(flat, "cubic", "piecewisecubic", 1)
		if !names[flat] && (!strings.HasPrefix(flat, "cubic") || !names[alias]) {
			missing = append(missing, c)
		}
	}
	return missing
}

func goSources(t *testing.T) []string {
	t.Helper()
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	var out []string
	for _, e := range entries {
		if n := e.Name(); strings.HasSuffix(n, ".go") && !strings.HasSuffix(n, "_test.go") {
			data, err := os.ReadFile(filepath.Clean(n))
			if err != nil {
				t.Fatal(err)
			}
			out = append(out, string(data))
		}
	}
	return out
}

// Given the C header, when the Go sources are read, then each C function has a Go function.
func TestGoHasEveryCFunction(t *testing.T) {
	header := repoFile(t, "capi/include/ricemath_interp.h")
	if header == nil {
		return
	}
	if missing := missingFromGo(string(header), goSources(t)); len(missing) > 0 {
		t.Errorf("not in go/: %s", strings.Join(missing, ", "))
	}
}

// Given a copy of the sources without one new function, when the check runs, then it names it.
func TestGoCoverageNamesAMissingFunction(t *testing.T) {
	header := "int rm_interp_linear_values_sorted(void);\nint rm_interp_cubic_values_sorted(void);\nint rm_interp_pchip_slopes(void);\n"
	src := make([]string, 1, 2)
	src[0] = "func LinearValuesSorted[T Float](c Linear[T]) error {}\nfunc PchipSlopes[T Float]() {}\n"
	equal(t, missingFromGo(header, src), []string{"cubic_values_sorted"})
	src = append(src, "func CubicValuesSorted[T Float]() error {}\n")
	equal(t, missingFromGo(header, src), []string(nil))
	equal(t, slices.Sorted(func(yield func(string) bool) {
		for k := range notInGo {
			if !yield(k) {
				return
			}
		}
	}), []string{"error_kind", "error_kind_name", "status_name", "version"})
}
