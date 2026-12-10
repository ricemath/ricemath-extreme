package extreme

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

func licenceNames() []string {
	return []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}
}

func TestLicenceFilesExistInModuleFolder(t *testing.T) {
	for _, name := range licenceNames() {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s is empty", name)
		}
	}
}

func TestLicenceCopiesEqualRepositoryFiles(t *testing.T) {
	for _, name := range licenceNames() {
		root := repoFile(t, name)
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, data) {
			t.Errorf("%s differs from the repository root file", name)
		}
	}
}
