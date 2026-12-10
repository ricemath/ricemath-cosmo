package cosmo

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

func docText(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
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
