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
		"# interp, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
		"## Accuracy", "## Release notes", "## Help", "## Technical notes",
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
	src := readmeLines(t, "example_test.go")
	marked := markedCode(src)
	if len(marked) == 0 {
		t.Fatal("example_test.go has no marked part")
	}
	goBlocks := fenced(lines, "go")
	if len(goBlocks) == 0 {
		t.Fatal("go/README.md has no go block")
	}
	body := make([]string, 0, len(goBlocks[0]))
	inMain := false
	for _, l := range goBlocks[0] {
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
	if got, want := strings.Join(body, "\n"), strings.Join(marked[0], "\n"); got != want {
		t.Fatalf("go/README.md go block differs from the first marked example:\n%s\nwant:\n%s", got, want)
	}
	texts := fenced(lines, "text")
	if len(texts) < 2 {
		t.Fatal("go/README.md has no output text block")
	}
	got, want := texts[1], firstOutput(src)
	for i := 0; i < len(want) || i < len(got); i++ {
		switch {
		case i >= len(got):
			t.Fatalf("go/README.md output lacks line %d: %q", i+1, want[i])
		case i >= len(want):
			t.Fatalf("go/README.md output has extra line %d: %q", i+1, got[i])
		case got[i] != want[i]:
			t.Fatalf("go/README.md output line %d is %q, the example prints %q", i+1, got[i], want[i])
		}
	}
}

// firstOutput returns the Output lines of the first example that holds a docs:start line.
func firstOutput(src []string) []string {
	var out []string
	started, in := false, false
	for _, l := range src {
		s := strings.TrimSpace(l)
		switch {
		case strings.HasPrefix(l, "func "):
			if started {
				return out
			}
			in = false
		case s == "// docs:start":
			started = true
		case started && s == "// Output:":
			in = true
		case started && in && strings.HasPrefix(s, "// "):
			out = append(out, strings.TrimPrefix(s, "// "))
		}
	}
	return out
}

func docLinks(t *testing.T, name string) []string {
	t.Helper()
	var out []string
	for _, l := range readmeLines(t, name) {
		// Text in backticks is code, not a link.
		parts := strings.Split(l, "`")
		for i := 1; i < len(parts); i += 2 {
			parts[i] = ""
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
			if strings.HasPrefix(link, "https://") || strings.HasPrefix(link, "#") {
				continue
			}
			if strings.Contains(link, "://") || strings.HasPrefix(link, "/") || strings.HasPrefix(link, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, link)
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
