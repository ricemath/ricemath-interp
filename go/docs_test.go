package interp

import (
	"io/fs"
	"os"
	"strings"
	"testing"
)

func splitLines(data []byte) []string {
	return strings.Split(strings.ReplaceAll(string(data), "\r\n", "\n"), "\n")
}

// fenced returns the lines of each fenced block of the given language.
func fenced(lines []string, lang string) [][]string {
	blocks := make([][]string, 0, len(lines)/2)
	var cur []string
	in := false
	for _, l := range lines {
		switch {
		case !in && strings.TrimSpace(l) == "```"+lang:
			in, cur = true, make([]string, 0, len(lines))
		case in && strings.TrimSpace(l) == "```":
			in = false
			blocks = append(blocks, cur)
		case in:
			cur = append(cur, strings.TrimSpace(l))
		}
	}
	return blocks
}

func markedCode(src []string) [][]string {
	marked := make([][]string, 0, 2)
	var cur []string
	inCode := false
	for _, l := range src {
		s := strings.TrimSpace(l)
		switch {
		case s == "// docs:start":
			inCode, cur = true, make([]string, 0, len(src))
		case s == "// docs:end":
			inCode = false
			marked = append(marked, cur)
		case inCode:
			cur = append(cur, s)
		}
	}
	return marked
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	data := repoFile(t, "docs/go.md")
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	doc, src := splitLines(data), splitLines(source)
	marked := markedCode(src)
	if len(marked) != 2 {
		t.Fatalf("want 2 marked code parts, got %d", len(marked))
	}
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
	checkDocumentOutput(t, doc, markedOutput(src))
}

func checkDocumentOutput(t *testing.T, doc, output []string) {
	t.Helper()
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
	var out []string
	body := make([]string, 0, len(src))
	all := make([][]string, 0, len(src)/2)
	for _, l := range src {
		if strings.HasPrefix(l, "func ") {
			all = append(all, body)
			body = make([]string, 0, len(src))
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
	data, err := fs.ReadFile(repoDir(t, "docs"), "go.md")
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

func readmeLines(t *testing.T, name string) []string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return splitLines(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	lines := readmeLines(t, "README.md")
	want := []string{
		"# interp, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	next := 0
	for _, l := range lines {
		if next < len(want) && l == want[next] {
			next++
		}
	}
	if next < len(want) {
		t.Fatalf("go/README.md lacks section %q (or it is out of order)", want[next])
	}
}

func TestReadmeHoldsTheExample(t *testing.T) {
	lines := readmeLines(t, "README.md")
	code, out := readmeExamples(readmeLines(t, "example_test.go"))
	if len(code) != 2 {
		t.Fatalf("example_test.go has %d readme examples, want 2", len(code))
	}
	goBlocks := fenced(lines, "go")
	texts := fenced(lines, "text")
	if len(goBlocks) < 2 {
		t.Fatal("go/README.md has fewer than 2 go blocks")
	}
	for n := 0; n < 2; n++ {
		var body []string
		inMain := false
		for _, l := range goBlocks[n] {
			if inMain {
				body = append(body, l)
			}
			if l == "func main() {" {
				inMain = true
			}
		}
		if len(body) > 0 && body[len(body)-1] == "}" {
			body = body[:len(body)-1]
		}
		if got, want := strings.Join(body, "\n"), strings.Join(code[n], "\n"); got != want {
			t.Fatalf("go/README.md go block %d differs from the example:\n%s\nwant:\n%s", n+1, got, want)
		}
		found := false
		for _, tb := range texts {
			found = found || strings.Join(tb, "\n") == strings.Join(out[n], "\n")
		}
		if !found {
			t.Fatalf("go/README.md has no text block equal to the output %q of example %d", out[n], n+1)
		}
	}
}

// readmeExamples returns the code between readme:start and readme:end, and the Output
// lines, of each example function that holds a readme:start line.
func readmeExamples(src []string) (code, out [][]string) {
	var cur, o []string
	state := 0 // 1 in code, 2 after code, 3 in output
	flush := func() {
		if cur != nil {
			code, out = append(code, cur), append(out, o)
		}
		cur, o, state = nil, nil, 0
	}
	for _, l := range src {
		s := strings.TrimSpace(l)
		switch {
		case strings.HasPrefix(l, "func "):
			flush()
		case s == "// readme:start":
			state, cur = 1, make([]string, 0, 16)
		case s == "// readme:end":
			state = 2
		case s == "// Output:" && cur != nil:
			state = 3
		case state == 1:
			cur = append(cur, s) // fenced() also trims each line
		case state == 3 && strings.HasPrefix(s, "// "):
			o = append(o, strings.TrimPrefix(s, "// "))
		}
	}
	flush()
	return code, out
}

func docLinks(t *testing.T, name string) []string {
	t.Helper()
	var out []string
	fence := false
	for _, l := range readmeLines(t, name) {
		if strings.HasPrefix(l, "```") {
			fence = !fence
		}
		if fence {
			continue
		}
		parts := strings.Split(l, "`")
		for i := 1; i < len(parts); i += 2 {
			parts[i] = "" // text in a code span is not a link
		}
		for rest := strings.Join(parts, ""); ; {
			i := strings.Index(rest, "](")
			if i < 0 {
				break
			}
			rest = rest[i+2:]
			j := strings.Index(rest, ")")
			if j < 0 {
				break
			}
			out = append(out, rest[:j])
		}
	}
	return out
}

func TestDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, link := range docLinks(t, name) {
			if strings.HasPrefix(link, "https://") {
				continue
			}
			if strings.Contains(link, "://") || strings.HasPrefix(link, "/") || strings.HasPrefix(link, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, link)
				continue
			}
			if strings.HasPrefix(link, "#") {
				continue
			}
			if _, err := os.Stat(strings.SplitN(link, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	var top string
	for _, l := range readmeLines(t, "CHANGELOG.md") {
		if strings.HasPrefix(l, "## [") && !strings.HasPrefix(l, "## [Unreleased") {
			top = strings.TrimPrefix(l, "## [")
			if i := strings.Index(top, "]"); i >= 0 {
				top = top[:i]
			}
			break
		}
	}
	if top != Version {
		t.Fatalf("top version of CHANGELOG.md is %q, Version is %q", top, Version)
	}
	data, err := os.ReadFile("CHANGELOG.md")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "go/v"+Version) {
		t.Fatalf("CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	bad := []string{"replace ricemath.com/interp", "github.com/ricemath/ricemath-interp-rust/go"}
	for _, name := range []string{"README.md", "INSTALL.md", "CHANGELOG.md", "CONTRIBUTING.md", "doc.go", "go.mod"} {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Fatal(err)
		}
		for _, b := range bad {
			if strings.Contains(string(data), b) {
				t.Errorf("%s contains %q", name, b)
			}
		}
	}
}
