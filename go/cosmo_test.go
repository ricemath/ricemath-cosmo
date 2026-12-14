package cosmo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cosmo-rust/go/internal/fixture"
)

const fixtures = "../tests/fixtures/"

func read(t *testing.T, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read(fixtures + name)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func TestVersion(t *testing.T) {
	text, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version = "([^"]+)"`).FindSubmatch(text)
	if len(m) < 2 || string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m)
	}
}

func TestConstants(t *testing.T) {
	got := map[string]float64{
		"SPEED_OF_LIGHT_M_S": SpeedOfLightMS, "SPEED_OF_LIGHT_KM_S": SpeedOfLightKMS,
		"GRAVITATIONAL_CONSTANT": GravitationalConstant, "ASTRONOMICAL_UNIT_M": AstronomicalUnitM,
		"PARSEC_M": ParsecM, "MEGAPARSEC_M": MegaparsecM,
		"JULIAN_YEAR_S": JulianYearS, "GIGAYEAR_S": GigayearS,
		"BOLTZMANN_CONSTANT": BoltzmannConstant, "PLANCK_CONSTANT": PlanckConstant,
		"STEFAN_BOLTZMANN_CONSTANT": StefanBoltzmannConstant, "HUBBLE_TIME_GYR_KM_S_MPC": HubbleTimeGyrKMSMpc,
		"CRITICAL_DENSITY_KG_M3_PER_H2": CriticalDensityKGM3PerH2, "PHOTON_DENSITY_H2_PER_K4": PhotonDensityH2PerK4,
		"NEUTRINO_DENSITY_PER_PHOTON_DENSITY": NeutrinoDensityPerPhotonDensity, "ARCMINUTE_RAD": ArcminuteRad,
	}
	table := read(t, "constants.tsv")
	name, value := table.Col("name"), table.Col("value")
	if len(table.Rows) != 16 || len(got) != 16 || name < 0 || value < 0 {
		t.Fatalf("%d rows, %d constants, columns %v", len(table.Rows), len(got), table.Columns)
	}
	for _, row := range table.Rows {
		want, ok, err := fixture.Float(row[value])
		c, known := got[row[name]]
		if err != nil || !ok || !known || math.Float64bits(c) != math.Float64bits(want) {
			t.Errorf("%s: got %v, want %s (%v)", row[name], c, row[value], err)
		}
		delete(got, row[name])
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	cases := []struct {
		err  error
		own  int
		text string
	}{
		{&InvalidInputError{Name: "h0", Reason: "must be finite"}, 0, "invalid input h0: must be finite"},
		{&NoValueError{Reason: "r"}, 1, "no value: r"},
		{&NoConvergenceError{Reason: "r"}, 2, "no convergence: r"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("context: %w", c.err)
		for i, s := range sentinels {
			if errors.Is(wrapped, s) != (i == c.own) {
				t.Errorf("errors.Is(%v, %v) is wrong", c.err, s)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
}

func TestErrorsAs(t *testing.T) {
	var invalid *InvalidInputError
	err := fmt.Errorf("context: %w", &InvalidInputError{Name: "z", Reason: "x"})
	if !errors.As(err, &invalid) || invalid.Name != "z" || invalid.Reason != "x" {
		t.Errorf("InvalidInputError: %v", invalid)
	}
	var noValue *NoValueError
	err = fmt.Errorf("context: %w", &NoValueError{Reason: "v"})
	if !errors.As(err, &noValue) || noValue.Reason != "v" || errors.As(err, &invalid) {
		t.Errorf("NoValueError: %v", noValue)
	}
	var noConvergence *NoConvergenceError
	err = fmt.Errorf("context: %w", &NoConvergenceError{Reason: "c"})
	if !errors.As(err, &noConvergence) || noConvergence.Reason != "c" {
		t.Errorf("NoConvergenceError: %v", noConvergence)
	}
}

func TestFixtureReader(t *testing.T) {
	values := "function model z z2 o scale k x mono"
	cases := []struct {
		file    string
		rows    int
		columns string
	}{
		{"values.tsv", 8400, values},
		{"values_f32.tsv", 8390, values},
		{"models.tsv", 44, "id kind h0 om0 ode0 t_cmb0 n_eff de w0 wa ogamma0 onu0 ode0_o ok0_o k twin twin_band error"},
		{"inverse.tsv", 287, "function model value z scale k"},
	}
	for _, c := range cases {
		table := read(t, c.file)
		if len(table.Rows) != c.rows {
			t.Errorf("%s: %d rows, want %d", c.file, len(table.Rows), c.rows)
		}
		for _, column := range strings.Fields(c.columns) {
			i := table.Col(column)
			if i < 0 || !slices.Equal(table.Columns[i:i+1], []string{column}) {
				t.Errorf("%s: no column %s", c.file, column)
			}
		}
		if table.Col("absent") != -1 {
			t.Errorf("%s: an absent column has an index", c.file)
		}
	}
}

func TestFixtureReaderRefusesBadFiles(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.tsv")
	for _, text := range []string{"# h\na\tb\n1\t2\n3\n", "a\tb\n1\t2\t3\n", "a\tb\n\n1\t2\n", "# only\n", ""} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Errorf("%q was accepted", text)
		}
	}
	if _, err := fixture.Read(path + ".absent"); err == nil {
		t.Error("an absent file was accepted")
	}
}

func TestFixtureFloat(t *testing.T) {
	cases := map[string]float64{"1.5": 1.5, "inf": math.Inf(1), "-inf": math.Inf(-1), "nan": math.NaN()}
	for field, want := range cases {
		v, ok, err := fixture.Float(field)
		if err != nil || !ok || (v != want && !(math.IsNaN(v) && math.IsNaN(want))) {
			t.Errorf("Float(%q) = %v, %v, %v", field, v, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Errorf(`Float("-") = %v, %v`, ok, err)
	}
	if _, ok, err := fixture.Float("x"); ok || err == nil {
		t.Errorf(`Float("x") = %v, %v`, ok, err)
	}
}

// Given the module, when its declaration is read, then it uses the public import path.
func TestModulePath(t *testing.T) {
	text, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(text), "module ricemath.com/cosmo\n") {
		t.Fatalf("unexpected module declaration: %s", text)
	}
}
