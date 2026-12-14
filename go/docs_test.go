package cosmo

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

func docText(t *testing.T) string {
	t.Helper()
	data := repoFile(t, "docs/go.md")
	return string(data)
}

func exampleText(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// markedParts returns the text between each docs:start and docs:end line, without indentation.
func markedParts(src string) []string {
	found := regexp.MustCompile(`(?s)([ \t]*)// docs:start\n(.*?)\n[ \t]*// docs:end`).FindAllStringSubmatch(src, -1)
	parts := make([]string, 0, len(found))
	for _, m := range found {
		lines := strings.Split(m[2], "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, m[1])
		}
		parts = append(parts, strings.Join(lines, "\n"))
	}
	return parts
}

// markedOutputs returns the Output lines of the examples that hold a docs:start line.
func markedOutputs(src string) []string {
	var want []string
	for _, fn := range strings.Split(src, "\nfunc ")[1:] {
		if !strings.Contains(fn, "// docs:start") {
			continue
		}
		_, after, _ := strings.Cut(fn, "// Output:\n")
		for _, line := range strings.Split(after, "\n") {
			if !strings.HasPrefix(line, "\t//") {
				break
			}
			want = append(want, strings.TrimPrefix(strings.TrimPrefix(line, "\t//"), " "))
		}
	}
	return want
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, src := docText(t), exampleText(t)
	parts := markedParts(src)
	if len(parts) != 2 {
		t.Fatalf("want 2 marked code parts, have %d", len(parts))
	}
	blocks := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindAllStringSubmatch(doc, -1)
	for i, part := range parts {
		found := false
		for _, b := range blocks {
			found = found || strings.Contains(b[1], part)
		}
		if !found {
			t.Errorf("code part %d of example_test.go is not in a go block of docs/go.md", i+1)
		}
	}
	m := regexp.MustCompile("(?s)" + regexp.QuoteMeta(outputMarker) + "\n\n```text\n(.*?)\n```").FindStringSubmatch(doc)
	if m == nil {
		t.Fatal("docs/go.md has no text block after the output marker line")
	}
	have, want := strings.Split(m[1], "\n"), markedOutputs(src)
	for i := 0; i < len(want) || i < len(have); i++ {
		switch {
		case i >= len(have):
			t.Errorf("output line %d missing in docs/go.md: %q", i+1, want[i])
		case i >= len(want):
			t.Errorf("output line %d is extra in docs/go.md: %q", i+1, have[i])
		case want[i] != have[i]:
			t.Errorf("output line %d differs: docs/go.md has %q, example has %q", i+1, have[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docText(t)
	for _, entry := range goFunctions {
		rust, ok := entry[0].(string)
		if !ok {
			t.Fatalf("goFunctions entry %v does not start with a string", entry)
		}
		var name string
		for _, word := range strings.Split(rust, "_") {
			name += strings.ToUpper(word[:1]) + word[1:]
		}
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s (Rust %s)", name, rust)
		}
	}
}

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(name) //nolint:gosec // G304: the name is a file of this module, chosen by the test
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// firstExampleOutput returns the Output lines of the first example that holds a docs:start line.
func firstExampleOutput(src string) []string {
	for _, fn := range strings.Split(src, "\nfunc ")[1:] {
		if strings.Contains(fn, "// docs:start") {
			return markedOutputs("\nfunc " + fn)
		}
	}
	return nil
}

// Given go/README.md, when the docs test runs, then its sections are the sections of the page, in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	doc := readGoFile(t, "README.md")
	want := []string{
		"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy",
		"Release notes", "Help", "Technical notes",
	}
	have := make([]string, 0, len(want))
	for _, m := range regexp.MustCompile(`(?m)^## (.+)$`).FindAllStringSubmatch(doc, -1) {
		have = append(have, m[1])
	}
	if strings.Join(have, "|") != strings.Join(want, "|") {
		t.Fatalf("README.md sections %q, want %q", have, want)
	}
}

// Given go/README.md, when the docs test runs, then its example and output are the first marked example of example_test.go.
func TestReadmeHoldsTheFirstExample(t *testing.T) {
	doc, src := readGoFile(t, "README.md"), exampleText(t)
	parts := markedParts(src)
	want := firstExampleOutput(src)
	if len(parts) == 0 || len(want) == 0 {
		t.Fatal("example_test.go has no marked example")
	}
	found := false
	for _, b := range regexp.MustCompile("(?s)```go\n(.*?)\n```").FindAllStringSubmatch(doc, -1) {
		found = found || strings.Contains(b[1], parts[0])
	}
	if !found {
		t.Error("the first marked part of example_test.go is not in a go block of README.md")
	}
	matched := false
	for _, m := range regexp.MustCompile("(?s)```text\n(.*?)\n```").FindAllStringSubmatch(doc, -1) {
		lines := strings.Split(m[1], "\n")
		if lines[0] != want[0] {
			continue
		}
		matched = true
		for i := 0; i < len(want) || i < len(lines); i++ {
			switch {
			case i >= len(lines):
				t.Errorf("output line %d missing in README.md: %q", i+1, want[i])
			case i >= len(want):
				t.Errorf("output line %d is extra in README.md: %q", i+1, lines[i])
			case want[i] != lines[i]:
				t.Errorf("output line %d differs: README.md has %q, example has %q", i+1, lines[i], want[i])
			}
		}
	}
	if !matched {
		t.Errorf("README.md has no text block that starts with %q", want[0])
	}
}

// Given go/README.md, INSTALL.md and CONTRIBUTING.md, when the docs test runs, then each link is a file of go/ or starts with https://.
func TestDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readGoFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") || strings.Contains(target, "@@") {
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(file); err != nil {
				t.Errorf("%s: link %q is not a file of go/ and does not start with https://", name, target)
			}
		}
	}
}

// Given go/CHANGELOG.md, when the docs test runs, then its top version is Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	doc := readGoFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if m == nil || m[1] != Version {
		t.Fatalf("top version of CHANGELOG.md is %v, Version is %q", m, Version)
	}
	if !strings.Contains(doc, "go/v"+Version) {
		t.Errorf("CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

// Given the text files of go/, when the docs test runs, then none has a replace line for the module or the old path.
func TestNoReplaceLine(t *testing.T) {
	replace := regexp.MustCompile(`replace\s+ricemath\.com/cosmo`)
	old := "github.com/ricemath/ricemath-cosmo-rust/go"
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() && (d.Name() == "testdata" || d.Name() == ".git") {
			return filepath.SkipDir
		}
		if d.IsDir() || strings.HasSuffix(path, ".go") {
			return nil
		}
		data, err := os.ReadFile(path) //nolint:gosec // G304: the path comes from a walk of this module
		if err != nil {
			return err
		}
		if replace.Match(data) || strings.Contains(string(data), old) {
			t.Errorf("%s has a replace line or the old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
