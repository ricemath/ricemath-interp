package interp

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// exampleBlock is a go block of go/README.md and the text block that follows it.
type exampleBlock struct {
	code, want string
	line       int
}

// readmeExamples returns each go block that is directly followed by a text block.
func readmeExamples(t *testing.T) []exampleBlock {
	t.Helper()
	type block struct {
		lang, body    string
		start, finish int
	}
	var blocks []block
	var cur []string
	lang, start := "", 0
	for i, l := range readmeLines(t, "README.md") {
		switch {
		case lang == "" && strings.HasPrefix(l, "```") && len(l) > 3:
			lang, start, cur = l[3:], i, nil
		case lang != "" && l == "```":
			blocks = append(blocks, block{lang, strings.Join(cur, "\n"), start, i})
			lang = ""
		case lang != "":
			cur = append(cur, l)
		}
	}
	var out []exampleBlock
	for i := 0; i+1 < len(blocks); i++ {
		if blocks[i].lang == "go" && blocks[i+1].lang == "text" && blocks[i+1].start-blocks[i].finish <= 2 {
			out = append(out, exampleBlock{blocks[i].body, blocks[i+1].body, blocks[i].start + 1})
		}
	}
	return out
}

// runGoProgram runs one main package in a temporary folder inside go/ and returns its output.
func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "_docrun")
	if err != nil {
		t.Fatal(err)
	}
	defer os.RemoveAll(dir)
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+dir).CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return strings.TrimRight(string(out), "\n")
}

func TestReadmeExamplesPrintTheShownOutput(t *testing.T) {
	examples := readmeExamples(t)
	if len(examples) < 20 {
		t.Fatalf("go/README.md has %d examples, want one for each function and the quick start", len(examples))
	}
	var snippets []exampleBlock
	for _, e := range examples {
		if strings.HasPrefix(e.code, "package main") {
			if got := runGoProgram(t, e.code+"\n"); got != e.want {
				t.Errorf("README line %d: the program prints\n%s\nthe page shows\n%s", e.line, got, e.want)
			}
			continue
		}
		snippets = append(snippets, e)
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tinterp \"ricemath.com/interp\"\n)\n\nvar _ = errors.Is\n\n")
	for i, e := range snippets {
		fmt.Fprintf(&src, "func ex%d() {\n%s\n}\n\n", i, e.code)
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&src, "\tex%d()\n\tfmt.Println(\"=====\")\n", i)
	}
	src.WriteString("}\n")
	got := strings.Split(runGoProgram(t, src.String()), "\n=====")
	for i, e := range snippets {
		if strings.TrimLeft(got[i], "\n") != e.want {
			t.Errorf("README line %d: the example prints\n%s\nthe page shows\n%s", e.line, got[i], e.want)
		}
	}
}

func TestReadmeEveryFunctionHasASection(t *testing.T) {
	text := strings.Join(readmeLines(t, "README.md"), "\n")
	for _, name := range []string{
		"CheckGrid", "CheckValues", "FindInterval", "NewLinear", "Linear.Eval", "Linear.Value",
		"Linear.Derivative", "Linear.Integral", "NewPiecewiseCubic", "PiecewiseCubic.Eval",
		"PiecewiseCubic.Value", "PiecewiseCubic.Derivative", "PiecewiseCubic.SecondDerivative",
		"PiecewiseCubic.Integral", "CubicSplineSlopes", "PeriodicSplineSlopes", "PchipSlopes",
		"AkimaSlopes", "MakimaSlopes", "Bilinear", "BicubicSlopes", "Bicubic",
	} {
		sec := "### `" + name + "`\n"
		i := strings.Index(text, sec)
		if i < 0 {
			t.Errorf("go/README.md has no section for %s", name)
			continue
		}
		rest := text[i+len(sec):]
		if j := strings.Index(rest, "\n### "); j >= 0 {
			rest = rest[:j]
		}
		for _, field := range []string{"In plain words:", "Call:", "Inputs:", "Result:", "Errors:", "Example:", "Method:"} {
			if !strings.Contains(rest, "**"+field+"**") {
				t.Errorf("section %s lacks %s", name, field)
			}
		}
	}
}
