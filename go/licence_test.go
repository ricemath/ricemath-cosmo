package cosmo

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// Given the module folder, when each licence file is read, then it exists and is not empty.
func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if len(data) == 0 {
				t.Errorf("%s: file is empty", name)
			}
		})
	}
}

// Given a clone, when the licence copies are compared, then each equals its root file.
// Outside a clone, the repository helper skips each comparison.
func TestLicenceCopiesEqualRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			data, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(data, root) {
				t.Errorf("go/%s differs from root %s", name, name)
			}
		})
	}
}
