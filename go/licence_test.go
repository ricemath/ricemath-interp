package interp

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesExist checks that each license file is in the module folder and is not empty.
func TestLicenceFilesExist(t *testing.T) {
	folder := os.DirFS(".")
	for _, name := range licenceNames {
		data, err := fs.ReadFile(folder, name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: the file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the file at the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	folder := os.DirFS(".")
	for _, name := range licenceNames {
		root := repoFile(t, name)
		if root == nil {
			return
		}
		copyData, err := fs.ReadFile(folder, name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
