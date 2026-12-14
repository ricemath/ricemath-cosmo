package cosmo

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// runProgram builds and runs one main program in a temporary module that uses this checkout.
func runProgram(t *testing.T, src string) string {
	t.Helper()
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module readmecheck\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-cosmo-rust/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-cosmo-rust/go => " + root + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": src} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// TestReadmeExamplesRun runs each example of go/README.md and compares its output with the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	doc := string(data)

	// The two complete programs of the quick start.
	progs := regexp.MustCompile("(?s)```go\n(package main.*?)\n```\n\n```text\n(.*?)\n```").FindAllStringSubmatch(doc, -1)
	if len(progs) != 2 {
		t.Fatalf("want 2 quick start programs, have %d", len(progs))
	}
	for i, p := range progs {
		if got := strings.TrimRight(runProgram(t, p[1]+"\n"), "\n"); got != p[2] {
			t.Errorf("quick start program %d prints %q, page shows %q", i+1, got, p[2])
		}
	}

	// The example of each function section, in one program that shares the model c of the page.
	pairs := regexp.MustCompile("(?s)- \\*\\*Example:\\*\\*\n\n```go\n(.*?)\n```\n\n```text\n(.*?)\n```").FindAllStringSubmatch(doc, -1)
	if want := strings.Count(doc, "- **Example:**"); len(pairs) != want {
		t.Fatalf("%d example headings but %d complete go and text pairs", want, len(pairs))
	}
	var b strings.Builder
	b.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tcosmo \"github.com/ricemath/ricemath-cosmo-rust/go\"\n)\n\n")
	b.WriteString("var _ = errors.Is\n\n")
	for i, p := range pairs {
		fmt.Fprintf(&b, "func example%d() {\n\tfmt.Println(\"=== %d\")\n\tc, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())\n\t_ = c\n", i, i)
		b.WriteString(p[1] + "\n}\n\n")
	}
	b.WriteString("func main() {\n")
	for i := range pairs {
		fmt.Fprintf(&b, "\texample%d()\n", i)
	}
	b.WriteString("}\n")
	out := runProgram(t, b.String())
	parts := strings.Split(out, "=== ")[1:]
	if len(parts) != len(pairs) {
		t.Fatalf("ran %d examples, want %d", len(parts), len(pairs))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		if got = strings.TrimRight(got, "\n"); got != pairs[i][2] {
			t.Errorf("example %d prints %q, page shows %q\ncode:\n%s", i, got, pairs[i][2], pairs[i][1])
		}
	}
}
