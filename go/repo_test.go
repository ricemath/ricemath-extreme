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

// repoTable reads a fixture table from the repository.
func repoTable(t *testing.T, rel string) (*fixture.Table, error) {
	t.Helper()
	return fixture.Parse(bytes.NewReader(repoFile(t, rel)))
}
