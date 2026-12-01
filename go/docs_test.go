package cosmo

import (
	"os"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

func readLines(t *testing.T, path string) []string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return strings.Split(string(data), "\n")
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readLines(t, "../docs/go.md")
	src := readLines(t, "example_test.go")

	// the text of each marked code part, and the output lines of its example
	var parts, want []string
	var part, outs []string
	in, out, marked := false, false, false
	for _, line := range src {
		s := strings.TrimSpace(line)
		switch {
		case s == "// docs:start":
			in, marked = true, true
			part = nil
		case s == "// docs:end":
			in = false
			parts = append(parts, strings.Join(part, "\n"))
		case in:
			part = append(part, strings.TrimLeft(line, "\t "))
		case strings.HasPrefix(s, "// Output:"):
			out = true
			outs = nil
		case out && strings.HasPrefix(s, "//"):
			outs = append(outs, strings.TrimPrefix(strings.TrimPrefix(s, "//"), " "))
		case strings.HasPrefix(s, "}"):
			if out && marked {
				want = append(want, outs...)
			}
			out, marked = false, false
		}
	}
	if len(parts) != 2 {
		t.Fatalf("want 2 marked code parts, have %d", len(parts))
	}

	// the go blocks of the document
	var blocks []string
	var block []string
	var text []string
	state, seenMarker := "", false
	for _, line := range doc {
		switch {
		case state == "" && line == "```go":
			state, block = "go", nil
		case state == "" && line == "```text" && seenMarker:
			state, text = "text", nil
		case state != "" && line == "```":
			if state == "go" {
				blocks = append(blocks, strings.Join(block, "\n"))
			}
			state = ""
		case state == "go":
			block = append(block, line)
		case state == "text":
			text = append(text, line)
		case line == outputMarker:
			seenMarker = true
		}
	}
	for i, p := range parts {
		found := false
		for _, b := range blocks {
			if strings.Contains(b, p) {
				found = true
			}
		}
		if !found {
			t.Errorf("code part %d of example_test.go is not in a go block of docs/go.md", i+1)
		}
	}
	if !seenMarker {
		t.Fatal("docs/go.md lacks the output marker line")
	}
	for i := 0; i < len(want) || i < len(text); i++ {
		switch {
		case i >= len(text):
			t.Errorf("output line %d missing in docs/go.md: %q", i+1, want[i])
		case i >= len(want):
			t.Errorf("output line %d is extra in docs/go.md: %q", i+1, text[i])
		case want[i] != text[i]:
			t.Errorf("output line %d differs: docs/go.md has %q, example has %q", i+1, text[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	doc := string(data)
	for _, entry := range goFunctions {
		rust := entry[0].(string)
		var name string
		for _, word := range strings.Split(rust, "_") {
			name += strings.ToUpper(word[:1]) + word[1:]
		}
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s (Rust %s)", name, rust)
		}
	}
}
