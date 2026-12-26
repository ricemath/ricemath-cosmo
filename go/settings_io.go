package cosmo

import "os"

func readTextFile(path string) (string, error) {
	b, err := os.ReadFile(path)
	return string(b), err
}

func environ() []string { return os.Environ() }
