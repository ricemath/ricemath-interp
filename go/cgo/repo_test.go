//go:build cgo && ricemath_capi

package interpcgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoFile reads a file by its path from the repository root (the parent folder of the folder with go.mod).
func repoFile(t testing.TB, rel string) []byte {
	t.Helper()
	dir, err := filepath.Abs(".")
	for err == nil {
		if _, statErr := os.Stat(filepath.Join(dir, "go.mod")); statErr == nil {
			data, readErr := os.ReadFile(filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel)))
			if readErr == nil {
				return data
			}
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			break
		}
		dir = parent
	}
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
	return nil
}
