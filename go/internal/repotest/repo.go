// Package repotest locates optional files used by repository comparison tests.
package repotest

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

func root(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod: module root not found")
		}
		dir = parent
	}
}

func check(t *testing.T, rel string, err error) {
	t.Helper()
	if err == nil {
		return
	}
	if errors.Is(err, fs.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	t.Fatalf("%s: %v", rel, err)
}

// File reads a repository file, or skips if it is absent outside a required clone.
func File(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(root(t), filepath.FromSlash(rel)))
	check(t, rel, err)
	return data
}

// Dir opens a repository folder, or skips if it is absent outside a required clone.
func Dir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(root(t), filepath.FromSlash(rel))
	info, err := os.Stat(path)
	check(t, rel, err)
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}
