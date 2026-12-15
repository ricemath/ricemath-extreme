package extreme

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"

	"ricemath.com/extreme/internal/fixture"
)

// repoRoot finds the parent folder of the folder that holds go.mod, upward from the test folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoMissing fails (RICEMATH_REPO_TESTS=1) or skips the test when rel is absent.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// repoDir returns the folder rel, a path from the repository root, as a file system.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	dir := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(dir); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(dir)
}

func TestFixtureCopiesEqualRepositoryFixtures(t *testing.T) {
	src := repoDir(t, "tests/fixtures")
	entries, err := os.ReadDir("testdata/fixtures")
	if err != nil || len(entries) == 0 {
		t.Fatalf("testdata/fixtures: %v", err)
	}
	for _, e := range entries {
		want, err := fs.ReadFile(src, e.Name())
		if err != nil {
			t.Fatalf("tests/fixtures/%s: %v", e.Name(), err)
		}
		got, err := os.ReadFile(filepath.Join("testdata", "fixtures", e.Name()))
		if err != nil || !bytes.Equal(got, want) {
			t.Fatalf("testdata/fixtures/%s differs from tests/fixtures/%s (%v)", e.Name(), e.Name(), err)
		}
	}
}

// repoTable reads a fixture table from the repository.
func repoTable(t *testing.T, rel string) (*fixture.Table, error) {
	t.Helper()
	return fixture.Parse(bytes.NewReader(repoFile(t, rel)))
}
