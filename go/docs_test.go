package interp

import (
	"os"
	"strings"
	"testing"
)

func readLines(t *testing.T, path string) []string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return strings.Split(strings.ReplaceAll(string(data), "\r\n", "\n"), "\n")
}

// fenced returns the lines of each fenced block of the given language, and the lines of the
// text block that follows the line marker (if marker is not empty).
func fenced(lines []string, lang string) [][]string {
	var blocks [][]string
	var cur []string
	in := false
	for _, l := range lines {
		switch {
		case !in && strings.TrimSpace(l) == "```"+lang:
			in, cur = true, nil
		case in && strings.TrimSpace(l) == "```":
			in = false
			blocks = append(blocks, cur)
		case in:
			cur = append(cur, strings.TrimSpace(l))
		}
	}
	return blocks
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readLines(t, "../docs/go.md")
	src := readLines(t, "example_test.go")
	var marked [][]string
	var cur []string
	inCode := false
	for _, l := range src {
		s := strings.TrimSpace(l)
		switch {
		case s == "// docs:start":
			inCode, cur = true, nil
		case s == "// docs:end":
			inCode = false
			marked = append(marked, cur)
		case inCode:
			cur = append(cur, s)
		}
	}
	if len(marked) != 2 {
		t.Fatalf("want 2 marked code parts, got %d", len(marked))
	}
	output := markedOutput(src)
	goBlocks := fenced(doc, "go")
	for _, m := range marked {
		want := strings.Join(m, "\n")
		found := false
		for _, b := range goBlocks {
			found = found || strings.Contains(strings.Join(b, "\n"), want)
		}
		if !found {
			t.Errorf("docs/go.md has no go block with the marked code starting %q", m[0])
		}
	}
	idx := -1
	for i, l := range doc {
		if strings.TrimSpace(l) == "<!-- expected output of go/example_test.go -->" {
			idx = i
		}
	}
	if idx < 0 {
		t.Fatal("docs/go.md has no marker line for the expected output")
	}
	texts := fenced(doc[idx:], "text")
	if len(texts) == 0 {
		t.Fatal("docs/go.md has no text block after the marker line")
	}
	got := texts[0]
	for i := 0; i < len(output) || i < len(got); i++ {
		switch {
		case i >= len(got):
			t.Fatalf("docs/go.md output lacks line %d: %q", i+1, output[i])
		case i >= len(output):
			t.Fatalf("docs/go.md output has extra line %d: %q", i+1, got[i])
		case got[i] != output[i]:
			t.Fatalf("docs/go.md output line %d is %q, the example prints %q", i+1, got[i], output[i])
		}
	}
}

// markedOutput returns the Output lines of the examples that hold a docs:start line.
func markedOutput(src []string) []string {
	var out, body []string
	var all [][]string
	for _, l := range src {
		if strings.HasPrefix(l, "func ") {
			all = append(all, body)
			body = nil
		}
		body = append(body, l)
	}
	all = append(all, body)
	for _, b := range all {
		if !strings.Contains(strings.Join(b, "\n"), "// docs:start") {
			continue
		}
		in := false
		for _, l := range b {
			s := strings.TrimSpace(l)
			if s == "// Output:" {
				in = true
			} else if in && strings.HasPrefix(s, "// ") {
				out = append(out, strings.TrimPrefix(s, "// "))
			}
		}
	}
	return out
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{
		"CheckGrid", "CheckValues", "FindInterval", "AkimaSlopes", "MakimaSlopes", "PchipSlopes",
		"CubicSplineSlopes", "PeriodicSplineSlopes", "Bilinear", "BicubicSlopes", "Bicubic",
	} {
		if !strings.Contains(string(data), "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
