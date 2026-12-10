package extreme

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	text, e := os.ReadFile(filepath.Clean(path))
	require(t, e == nil, e)
	return string(text)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, source := string(repoFile(t, "docs/go.md")), readText(t, "example_test.go")
	blocks := regexp.MustCompile("(?s)```go\n(.*?)```").FindAllStringSubmatch(doc, -1)
	code := ""
	for _, b := range blocks {
		code += b[1] + "\n"
	}
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)// docs:end`).FindAllStringSubmatch(source, -1)
	require(t, len(marked) == 2, "marked parts", len(marked))
	for _, m := range marked {
		var lines []string
		for _, l := range strings.Split(strings.TrimRight(m[1], "\n"), "\n") {
			lines = append(lines, strings.TrimPrefix(l, "\t"))
		}
		require(t, strings.Contains(code, strings.Join(lines, "\n")), "the go blocks of docs/go.md do not hold:", strings.Join(lines, "\n"))
	}
	// The Output blocks of the marked examples: ExampleGevPdf and Example_errors.
	want := []string{}
	for _, name := range []string{"ExampleGevPdf", "Example_errors"} {
		_, body, _ := strings.Cut(source, "func "+name+"()")
		body, _, _ = strings.Cut(body, "\n}\n")
		_, out, _ := strings.Cut(body, "// Output:\n")
		for _, l := range strings.Split(strings.TrimRight(out, "\n"), "\n") {
			want = append(want, strings.TrimPrefix(strings.TrimSpace(l), "// "))
		}
	}
	_, after, found := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	require(t, found, "marker line missing")
	_, text, _ := strings.Cut(after, "```text\n")
	text, _, _ = strings.Cut(text, "```")
	got := strings.Split(strings.TrimRight(text, "\n"), "\n")
	for i, line := range want {
		require(t, i < len(got) && got[i] == line, "output line", i+1, "of docs/go.md differs:", line)
	}
	require(t, len(got) == len(want), "output line count", len(got), len(want))
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	names := regexp.MustCompile(`(?m)^func ([A-Z][A-Za-z]+)\[`).FindAllStringSubmatch(allSource(t), -1)
	require(t, len(names) == 51, len(names))
	for _, n := range names {
		require(t, strings.Contains(doc, "`"+n[1]+"`"), "docs/go.md does not name", n[1])
	}
}

// allSource joins the non-test Go files of the package.
func allSource(t *testing.T) string {
	entries, e := os.ReadDir(".")
	require(t, e == nil, e)
	var all strings.Builder
	for _, f := range entries {
		if n := f.Name(); strings.HasSuffix(n, ".go") && !strings.HasSuffix(n, "_test.go") {
			all.WriteString(readText(t, n))
		}
	}
	return all.String()
}
