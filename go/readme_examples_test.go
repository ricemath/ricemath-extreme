package extreme

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

// exampleBlock is a go block of go/README.md and the text block after it.
type exampleBlock struct{ code, want string }

// readmeExamples returns the go blocks, with the text block that follows each.
func readmeExamples(t *testing.T) []exampleBlock {
	t.Helper()
	pattern := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```")
	var blocks []exampleBlock
	for _, m := range pattern.FindAllStringSubmatch(readText(t, "README.md"), -1) {
		blocks = append(blocks, exampleBlock{m[1], m[2]})
	}
	return blocks
}

// runGo runs `go run .` in a new module that uses this package, and returns its output.
func runGo(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	here, e := filepath.Abs(".")
	require(t, e == nil, e)
	files := map[string]string{
		"main.go": source,
		"go.mod":  "module example\n\ngo 1.24\n\nrequire ricemath.com/extreme v0.0.0\n\nreplace ricemath.com/extreme => " + here + "\n",
	}
	for name, text := range files {
		require(t, os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600) == nil, name)
	}
	goTool, e := exec.LookPath("go")
	if e != nil {
		goTool = filepath.Join(runtime.GOROOT(), "bin", "go")
	}
	cmd := exec.Command(goTool, "run", ".") // #nosec G204 -- the tool is the Go tool of this test run
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off")
	out, e := cmd.CombinedOutput()
	require(t, e == nil, "go run failed:", string(out))
	return string(out)
}

// TestReadmeExamples runs each example block of go/README.md and compares its output with the text block after it.
func TestReadmeExamples(t *testing.T) {
	var snippets, programs []exampleBlock
	for _, b := range readmeExamples(t) {
		if strings.HasPrefix(b.code, "package main") {
			programs = append(programs, b)
		} else {
			snippets = append(snippets, b)
		}
	}
	require(t, len(programs) == 2, "quick start programs", len(programs))
	require(t, len(snippets) == 51, "function examples", len(snippets))
	for i, p := range programs {
		got := runGo(t, p.code)
		require(t, got == p.want, "quick start program", i+1, "prints", got, "but README.md shows", p.want)
	}
	var src, calls strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\textreme \"ricemath.com/extreme\"\n)\n\n")
	for i, s := range snippets {
		fmt.Fprintf(&src, "func ex%d() {\n%s}\n\n", i, indent(s.code))
		fmt.Fprintf(&calls, "\tfmt.Println(\"@@%d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("func main() {\n" + calls.String() + "}\n")
	got := strings.Split(runGo(t, src.String()), "@@")
	require(t, len(got) == len(snippets)+1, "output parts", len(got))
	for i, s := range snippets {
		want := fmt.Sprintf("%d\n%s", i, s.want)
		require(t, got[i+1] == want, "example", i+1, "of go/README.md prints", got[i+1], "but the page shows", want)
	}
}

// indent puts a tab before each line of a code block.
func indent(code string) string {
	var b strings.Builder
	for _, l := range strings.Split(strings.TrimRight(code, "\n"), "\n") {
		b.WriteString("\t" + l + "\n")
	}
	return b.String()
}

// TestReadmeHasASectionForEachFunction checks that each public function has its own section with all parts.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	text := readText(t, "README.md")
	names := regexp.MustCompile(`(?m)^func ([A-Z][A-Za-z]+)\[`).FindAllStringSubmatch(allSource(t), -1)
	require(t, len(names) == 51, len(names))
	parts := []string{"- **In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"}
	for _, n := range names {
		_, rest, found := strings.Cut(text, "\n### `"+n[1]+"`\n")
		require(t, found, "README.md has no section for", n[1])
		rest, _, _ = strings.Cut(rest, "\n### ")
		for _, p := range parts {
			require(t, strings.Contains(rest, p), "section", n[1], "has no", p)
		}
	}
}
