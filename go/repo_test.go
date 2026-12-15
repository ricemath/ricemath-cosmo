package cosmo

import (
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	return repotest.File(t, rel)
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return repotest.Dir(t, rel)
}

// Given missing repository paths, when the helpers run, then optional checks skip and required checks fail.
func TestRepoMissingPaths(t *testing.T) {
	if kind := os.Getenv("RICEMATH_TEST_REPO_CHILD"); kind != "" {
		if kind == "file" {
			repoFile(t, "absent-repository-check/file")
		} else {
			repoDir(t, "absent-repository-check/folder")
		}
		t.Fatal("missing path was accepted")
	}
	for _, kind := range []string{"file", "folder"} {
		for _, required := range []string{"", "1"} {
			cmd := exec.Command("go", "test", "-run=^TestRepoMissingPaths$", "-v", ".")
			cmd.Env = append(os.Environ(), "RICEMATH_TEST_REPO_CHILD="+kind, "RICEMATH_REPO_TESTS="+required)
			out, err := cmd.CombinedOutput()
			if !strings.Contains(string(out), "absent-repository-check/"+kind) {
				t.Fatalf("missing path in diagnostic: %s", out)
			}
			if required == "1" {
				if err == nil || !strings.Contains(string(out), "--- FAIL:") {
					t.Fatalf("required check did not fail: %v\n%s", err, out)
				}
			} else if err != nil || !strings.Contains(string(out), "not in a clone of the repository") || !strings.Contains(string(out), "--- SKIP:") {
				t.Fatalf("optional check did not skip: %v\n%s", err, out)
			}
		}
	}
}

// Given equal or different fixture copies, when the gate comparison runs, then only different copies fail and name both paths.
func TestGateFixtureCopies(t *testing.T) {
	gate := string(repoFile(t, "tools/gate.sh"))
	_, check, found := strings.Cut(gate, "for copy in go/testdata/fixtures/*; do\n")
	if !found {
		t.Fatal("gate fixture comparison not found")
	}
	check, _, found = strings.Cut(check, "\ndone")
	if !found {
		t.Fatal("gate fixture comparison has no end")
	}
	dir := t.TempDir()
	for _, folder := range []string{"go/testdata/fixtures", "tests/fixtures"} {
		if err := os.MkdirAll(filepath.Join(dir, folder), 0o700); err != nil {
			t.Fatal(err)
		}
	}
	original := "tests/fixtures/constants.tsv"
	copyPath := "go/testdata/fixtures/constants.tsv"
	data := repoFile(t, original)
	if err := os.WriteFile(filepath.Join(dir, original), data, 0o600); err != nil {
		t.Fatal(err)
	}
	for _, equal := range []bool{false, true} {
		copyData := data
		if !equal {
			copyData = repoFile(t, "tests/fixtures/models.tsv")
		}
		if err := os.WriteFile(filepath.Join(dir, copyPath), copyData, 0o600); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("bash")
		cmd.Stdin = strings.NewReader("fail() { echo \"$*\"; exit 1; }; for copy in go/testdata/fixtures/*; do\n" + check + "\ndone")
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		if equal && err != nil {
			t.Fatalf("equal copies failed: %v\n%s", err, out)
		}
		if !equal && (err == nil || !strings.Contains(string(out), original) || !strings.Contains(string(out), copyPath)) {
			t.Fatalf("different copies did not fail with both names: %v\n%s", err, out)
		}
	}
}
