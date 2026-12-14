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

// readmeSections are exact section patterns for go/README.md in order.
var readmeSections = []string{"# extreme, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	text, last := "\n"+readText(t, "README.md"), -1
	for _, s := range readmeSections {
		match := regexp.MustCompile("\n" + s + "\n").FindStringIndex(text)
		require(t, len(match) == 2, "section missing:", s)
		at := match[0]
		require(t, at > last, "section missing or out of order:", s)
		last = at
	}
	require(t, strings.Contains(text, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/extreme.svg)](https://pkg.go.dev/ricemath.com/extreme)"), "badge missing")
}

func TestDocsReadmeHoldsTheExample(t *testing.T) {
	readme, source := readText(t, "README.md"), readText(t, "example_test.go")
	goBlock := regexp.MustCompile("```go\n(package main[^`]*)```").FindStringSubmatch(readme)
	require(t, goBlock != nil, "go block missing")
	var body []string
	inImport := false
	for _, l := range strings.Split(strings.TrimRight(goBlock[1], "\n"), "\n") {
		switch {
		case inImport:
			inImport = !strings.HasPrefix(l, ")")
		case strings.HasPrefix(l, "import ("):
			inImport = true
		case l == "package main", l == "func main() {", l == "}", l == "":
			// The package clause, the import block and the func main wrapper are not compared.
		default:
			body = append(body, strings.TrimPrefix(l, "\t"))
		}
	}
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)// docs:end`).FindStringSubmatch(source)
	require(t, marked != nil, "marked part missing")
	wantLines := strings.Split(strings.TrimRight(marked[1], "\n\t"), "\n")
	want := make([]string, 0, len(wantLines))
	for _, l := range wantLines {
		want = append(want, strings.TrimPrefix(l, "\t"))
	}
	require(t, strings.Join(body, "\n") == strings.Join(want, "\n"), "README example differs from example_test.go")

	_, ex, _ := strings.Cut(source, "func ExampleGevPdf()")
	ex, _, _ = strings.Cut(ex, "\n}\n")
	_, out, _ := strings.Cut(ex, "// Output:\n")
	outLines := strings.Split(strings.TrimRight(out, "\n"), "\n")
	wantOut := make([]string, 0, len(outLines))
	for _, l := range outLines {
		wantOut = append(wantOut, strings.TrimPrefix(strings.TrimSpace(l), "// "))
	}
	text := regexp.MustCompile("```text\n([^`]*)```").FindStringSubmatch(readme)
	require(t, text != nil, "text block missing")
	got := strings.Split(strings.TrimRight(text[1], "\n"), "\n")
	for i, line := range wantOut {
		require(t, i < len(got) && got[i] == line, "output line", i+1, "of go/README.md differs:", line)
	}
	require(t, len(got) == len(wantOut), "output line count", len(got), len(wantOut))
}

func TestDocsLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readText(t, name), -1) {
			if strings.HasPrefix(m[1], "https://") || strings.HasPrefix(m[1], "#") {
				continue
			}
			_, e := os.Stat(filepath.Clean(m[1]))
			require(t, !strings.Contains(m[1], "://") && e == nil, name, "has a bad link:", m[1])
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	text := readText(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	require(t, len(m) == 2 && m[1] == Version, "top version of CHANGELOG.md is not", Version)
	require(t, strings.Contains(text, "go/v<version>"), "tag form missing")
}

func TestDocsNoReplaceLine(t *testing.T) {
	entries, e := os.ReadDir(".")
	require(t, e == nil, e)
	oldPath := "github.com/ricemath/" + "ricemath-extreme-rust/go"
	replace := regexp.MustCompile(`replace\s+ricemath\.com/extreme`)
	for _, f := range entries {
		n := f.Name()
		if f.IsDir() || strings.HasSuffix(n, "_test.go") {
			continue
		}
		text := readText(t, n)
		require(t, !strings.Contains(text, oldPath) && !replace.MatchString(text), n, "names a replace line or the old path")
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
