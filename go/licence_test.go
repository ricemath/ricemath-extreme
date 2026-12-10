package extreme

import (
	"bytes"
	"os"
	"testing"
)

func licenceNames() []string {
	return []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}
}

func TestLicenceFilesExistInModuleFolder(t *testing.T) {
	for _, name := range licenceNames() {
		data, err := os.ReadFile(name)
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
		data, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, data) {
			t.Errorf("%s differs from the repository root file", name)
		}
	}
}
