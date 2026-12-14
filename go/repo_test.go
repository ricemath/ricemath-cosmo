package cosmo

import (
	"io/fs"
	"os"
	"os/exec"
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
			cmd := exec.Command(os.Args[0], "-test.run=^TestRepoMissingPaths$", "-test.v")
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
