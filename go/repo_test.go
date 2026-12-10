package interp

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot finds the repository root: the parent folder of the folder that holds go.mod.
func repoRoot(start string) string {
	dir, err := filepath.Abs(start)
	if err != nil {
		return ""
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

func repoMissing(t testing.TB, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t testing.TB, rel string) []byte {
	t.Helper()
	root := repoRoot(".")
	if root == "" {
		repoMissing(t, rel)
		return nil
	}
	data, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
		return nil
	}
	return data
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t testing.TB, rel string) fs.FS {
	t.Helper()
	root := repoRoot(".")
	if root != "" {
		path := filepath.Join(root, filepath.FromSlash(rel))
		if info, err := os.Stat(path); err == nil && info.IsDir() {
			return os.DirFS(path)
		}
	}
	repoMissing(t, rel)
	return nil
}
