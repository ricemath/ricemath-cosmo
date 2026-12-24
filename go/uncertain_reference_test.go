package cosmo

import (
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

// TestEveryReferenceRowIsReplayed reads tests/data/uncertain_reference.tsv directly (no copy) and
// replays every data row through the group fixtures: the cosmology functions through the
// density, distance and time maps, and the redshift fits through the spectrum test.
// A row that no group knows fails, so a new function in the table cannot be skipped.
func TestEveryReferenceRowIsReplayed(t *testing.T) {
	text := repotest.File(t, "tests/data/uncertain_reference.tsv")
	groups := []map[string]densityFn{densityFns(), distanceFns(), timeFns()}
	names := map[string]bool{}
	rows := 0
	for _, row := range strings.Split(string(text), "\n") {
		cells := strings.Split(row, "\t")
		if strings.HasPrefix(row, "#") || len(cells) < 4 {
			continue
		}
		rows++
		names[cells[2]] = true
		name := cells[2]
		if strings.HasSuffix(name, "_hs96") || strings.HasSuffix(name, "_eh98") {
			continue // replayed by TestSpectrumReplaysReferenceRows
		}
		if n, ok := referenceNames[name]; ok {
			name = n
		}
		found := false
		for _, g := range groups {
			if f, ok := g[name]; ok {
				found = true
				replayDensityRow(t, cells, f)
			}
		}
		if !found {
			t.Errorf("reference function %q has no Go replay", cells[2])
		}
	}
	if rows < 70 || len(names) < 27 {
		t.Fatalf("replayed %d rows of %d functions", rows, len(names))
	}
}
