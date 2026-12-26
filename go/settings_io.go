package cosmo

import (
	"os"
	"path/filepath"
)

func readTextFile(path string) (string, error) {
	b, err := os.ReadFile(filepath.Clean(path))
	return string(b), err
}

func environ() []string { return os.Environ() }
