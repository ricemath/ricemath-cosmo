package cosmo

import "os"

func readTextFile(path string) (string, error) {
	b, err := os.ReadFile(path) //nolint:gosec // reading the named settings file is the purpose
	return string(b), err
}

func environ() []string { return os.Environ() }
