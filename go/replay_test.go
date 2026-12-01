package cosmo

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cosmo-rust/go/internal/fixture"
)

type report struct {
	rows, errorRows, xRows, monoSteps, twinRows int
	worst                                       float64 // Largest route O error in units of eps*scale.
}

type replayState struct {
	report
	failures []string
	last     map[string][2]float64
}

func (s *replayState) fail(at, format string, args ...any) {
	s.failures = append(s.failures, at+": "+fmt.Sprintf(format, args...))
}

// checkRow uses float64 comparisons and rejects NaN through !(error <= bound).
// O: |y-o| <= k*eps*scale; X: |y-x| <= k*eps*scale + |x-o|.
// A missing oracle requires ErrNoValue; scale zero requires exactly zero.
func (s *replayState) checkRow(at string, y float64, err error, field func(string) string, number func(string) float64, eps float64) (float64, bool) {
	s.rows++
	if field("o") == "-" {
		s.errorRows++
		if !errors.Is(err, ErrNoValue) {
			s.fail(at, "expected NoValue, got %v, %v", y, err)
		}
		return 0, false
	}
	o := number("o")
	if err != nil {
		s.fail(at, "expected %g, got error %v", o, err)
		return 0, false
	}
	unit := eps * number("scale")
	bound := number("k") * unit
	if unit > 0 {
		s.worst = math.Max(s.worst, math.Abs(y-o)/unit)
	}
	if !(math.Abs(y-o) <= bound) {
		s.fail(at, "route O: got %g, oracle %g, bound %g", y, o, bound)
	}
	if number("scale") == 0 && y != 0 {
		s.fail(at, "route O: scale zero requires exactly zero, got %g", y)
	}
	if field("x") != "-" {
		s.xRows++
		x := number("x")
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			s.fail(at, "route X: got %g, scipy %g", y, x)
		}
	}
	return bound, true
}

// mono permits a backwards step of twice the larger adjacent k*eps*scale.
func (s *replayState) mono(at, id, direction string, y, bound float64) {
	if direction == "-" {
		return
	}
	if previous, ok := s.last[id]; ok {
		s.monoSteps++
		step := y - previous[0]
		if direction == "down" {
			step = -step
		}
		if !(-step <= 2*math.Max(bound, previous[1])) {
			s.fail(at, "route P: not %s: %g then %g", direction, previous[0], y)
		}
	}
	s.last[id] = [2]float64{y, bound}
}

// twin uses |y-yt| <= twin_band*scale + 2*k*eps*scale when the twin has a value.
func (s *replayState) twin(at string, y, yt float64, err error, bandScale, bound float64) {
	if err != nil {
		return
	}
	s.twinRows++
	if !(math.Abs(y-yt) <= bandScale+2*bound) {
		s.fail(at, "route P: got %g, twin gives %g", y, yt)
	}
}

func replayMessage(failures []string) string {
	if len(failures) == 0 {
		return ""
	}
	return "failed rows:\n" + strings.Join(failures, "\n")
}

func finishReplay(t *testing.T, r report, failures []string) report {
	t.Helper()
	if message := replayMessage(failures); message != "" {
		t.Errorf("%s", message)
	}
	return r
}

func replayTable[T Float](t *testing.T, base string) *fixture.Table {
	t.Helper()
	return read(t, base+map[bool]string{true: "_f32"}[is32[T]()]+".tsv")
}

func replayTwins[T Float](t *testing.T) (*fixture.Table, map[string][]string) {
	t.Helper()
	table := replayTable[T](t, "models")
	rows := make(map[string][]string, len(table.Rows))
	for _, row := range table.Rows {
		rows[row[table.Col("id")]] = row
	}
	return table, rows
}

func replayRedshifts[T Float](t *testing.T, arity int, field func(string) string, n func(string) float64) (T, T) {
	t.Helper()
	if (field("z") != "-") != (arity > 0) || (field("z2") != "-") != (arity == 2) {
		t.Fatalf("wrong replay arity %d", arity)
	}
	var z1, z2 T
	if arity > 0 {
		z1 = T(n("z"))
	}
	if arity == 2 {
		z2 = T(n("z2"))
	}
	return z1, z2
}

type replayFunction[T Float] func(string, *Cosmology[T], T, T) (T, error)

// collectReplay shares row validation; arity selects model-only, z, or (z1,z2).
// Failures are returned so guard tests can prove rejection without failing their parent.
func collectReplay[T Float](t *testing.T, function string, arity int, f replayFunction[T]) (report, []string) {
	t.Helper()
	table := replayTable[T](t, "values")
	models := fixtureModels[T](t)
	twins, twinRows := replayTwins[T](t)
	s := replayState{last: make(map[string][2]float64)}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("function") != function {
			continue
		}
		n := func(name string) float64 { return rowNumber(t, table, row, name) }
		id := field("model")
		c, exists := models[id]
		if !exists {
			t.Fatalf("unknown model %s", id)
		}
		z1, z2 := replayRedshifts[T](t, arity, field, n)
		at := fmt.Sprintf("%s %s z=%s z2=%s", function, id, field("z"), field("z2"))
		got, err := f(id, &c, z1, z2)
		y := float64(got)
		bound, ok := s.checkRow(at, y, err, field, n, float64(epsilon[T]()))
		if !ok || arity == 0 {
			continue
		}
		if arity == 1 {
			s.mono(at, id, field("mono"), y, bound)
		}
		tr := twinRows[id]
		twinID := tr[twins.Col("twin")]
		if twinID != "-" {
			tc, found := models[twinID]
			if !found {
				t.Fatalf("unknown twin %s", twinID)
			}
			yt, terr := f(twinID, &tc, z1, z2)
			band := rowNumber(t, twins, tr, "twin_band")
			s.twin(at, y, float64(yt), terr, band*n("scale"), bound)
		}
	}
	if s.rows == 0 {
		s.fail(function, "no rows")
	}
	checkReplayInputs(&s, function, arity, models, f)
	return s.report, s.failures
}

// checkReplayInputs checks all valid fixture models, including those with no value.
func checkReplayInputs[T Float](s *replayState, function string, arity int, models map[string]Cosmology[T], f replayFunction[T]) {
	for id, c := range models {
		if arity == 1 {
			for _, bad := range []float64{-0.001, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
				_, err := f(id, &c, T(bad), 0)
				checkReplayInput(s, fmt.Sprintf("%s %s z=%g", function, id, bad), "z", err)
			}
		}
		if arity == 2 {
			cases := []struct {
				z1, z2 float64
				name   string
			}{
				{-1, 1, "z1"}, {math.NaN(), 1, "z1"}, {1, math.NaN(), "z2"}, {1, math.Inf(1), "z2"}, {2, 1, "z2"},
			}
			for _, v := range cases {
				_, err := f(id, &c, T(v.z1), T(v.z2))
				checkReplayInput(s, fmt.Sprintf("%s %s (%g,%g)", function, id, v.z1, v.z2), v.name, err)
			}
		}
	}
}

func checkReplayInput(s *replayState, at, name string, err error) {
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		s.fail(at, "expected InvalidInput %s, got %v", name, err)
	}
}

// replayZ checks O, X, monotonicity, twins and invalid z, as tests/common/mod.rs.
func replayZ[T Float](t *testing.T, function string, f func(string, *Cosmology[T], T) (T, error)) report {
	t.Helper()
	r, failures := collectReplay(t, function, 1, func(id string, c *Cosmology[T], z, _ T) (T, error) { return f(id, c, z) })
	return finishReplay(t, r, failures)
}

// replayModelOnly checks O and X for rows whose z and z2 fields are absent.
func replayModelOnly[T Float](t *testing.T, function string, f func(string, *Cosmology[T]) T) report {
	t.Helper()
	r, failures := collectReplay(t, function, 0, func(id string, c *Cosmology[T], _, _ T) (T, error) { return f(id, c), nil })
	return finishReplay(t, r, failures)
}

// replayBetween checks O, X, twins, exact zero and the z1/z2 invalid-input cases.
func replayBetween[T Float](t *testing.T, function string, f func(string, *Cosmology[T], T, T) (T, error)) report {
	t.Helper()
	r, failures := collectReplay(t, function, 2, f)
	return finishReplay(t, r, failures)
}

// Compile-time contracts keep the shared helpers available to later function rows.
var (
	_ func(*testing.T, string, func(string, *Cosmology[float64]) float64) report                            = replayModelOnly[float64]
	_ func(*testing.T, string, func(string, *Cosmology[float64], float64, float64) (float64, error)) report = replayBetween[float64]
)
