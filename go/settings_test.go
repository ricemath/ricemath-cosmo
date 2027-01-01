package cosmo

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"testing"
)

// rustDefaultFingerprint is Settings::DEFAULT.fingerprint() of the Rust crate, printed by the
// Rust test run (src/settings.rs, `Settings::fingerprint`).
const rustDefaultFingerprint = uint64(16982217922858535653)

func cfgKind(t *testing.T, err error) *ConfigError {
	t.Helper()
	var ce *ConfigError
	if !errors.As(err, &ce) || ce == nil {
		t.Fatalf("want *ConfigError, got %T %v", err, err)
	}
	return ce
}

func failYAML(t *testing.T, text string) *ConfigError {
	t.Helper()
	s := DefaultSettings()
	_, err := s.ApplyYAML(text)
	ce := cfgKind(t, err)
	if s != DefaultSettings() {
		t.Fatal("a failed apply changes nothing")
	}
	return ce
}

func TestSettingsDefaultFingerprintEqualsRust(t *testing.T) {
	d := DefaultSettings()
	if got := d.Fingerprint(); got != rustDefaultFingerprint {
		t.Fatalf("fingerprint %d, Rust %d\n%s", got, rustDefaultFingerprint, d.YAML())
	}
	if err := d.Validate(); err != nil {
		t.Fatal(err)
	}
	for _, doc := range SettingsInfo() {
		if doc.HasDefault {
			if v, err := d.Get(doc.Key); err != nil || v != doc.Default {
				t.Fatalf("%s: %v %v", doc.Key, v, err)
			}
		}
		if doc.Citation == "" || doc.Locator == "" {
			t.Fatalf("%s lacks a citation", doc.Key)
		}
	}
}

func TestSettingsAcceptedForms(t *testing.T) {
	text := "---\n# c\ncosmo:   # x\n  parameters: planck2018_ttteee_lowe_lensing_bao\r\n  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    b: -0.1\nagn:\n  radiative_efficiency: 0.1\n\tx\n"
	s := DefaultSettings()
	n, err := s.ApplyYAML(text)
	if err != nil || n != 7 {
		t.Fatal(n, err)
	}
	get := func(k string) float64 {
		v, err := s.Get(k)
		if err != nil {
			t.Fatal(k, err)
		}
		return v
	}
	if s.Parameters.H0.Value != 70 || get("parameters.h0_sd") != 1.2 || s.Parameters.Om0.Value != 0.3111 ||
		s.IncludeRadiation || s.HaloReference != HaloReferenceMean || get("concentration_relation.b") != -0.1 ||
		get("concentration_relation.b_sd") != 0 {
		t.Fatalf("%+v", s)
	}
	o := DefaultSettings()
	if _, err := o.ApplyYAML("cosmo:\n  parameters.h0_sd: 1.2\n  parameters.h0: 70\n  parameters: planck2018_ttteee_lowe_lensing_bao\n"); err != nil {
		t.Fatal(err)
	}
	if v, gerr := o.Get("parameters.h0_sd"); gerr != nil || o.Parameters.H0.Value != 70 || v != 1.2 {
		t.Fatal("line order matters")
	}
	for _, txt := range []string{"a: 1\n", ""} {
		d := DefaultSettings()
		if n, err := d.ApplyYAML(txt); n != 0 || err != nil {
			t.Fatal(txt, n, err)
		}
	}
}

func TestSettingsErrorsWithLineAndRange(t *testing.T) {
	check := func(text string, kind ConfigErrorKind, line uint32, word string) {
		t.Helper()
		e := failYAML(t, text)
		if e.Kind != kind || e.Line != line || text[e.Start:e.End] != word {
			t.Fatalf("%q: %+v %q", text, e, text[e.Start:e.End])
		}
	}
	check("cosmo:\n  halo_overdensti: 5\n", ConfigUnknownKey, 2, "halo_overdensti")
	check("cosmo:\n  halo_overdensity: 1e\n", ConfigBadNumber, 2, "1e")
	check("cosmo:\n  parameters.h0: 70\n  parameters.h0_sd: -1\n", ConfigNegativeStdDev, 3, "-1")
	check("cosmo:\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    a:\n      x: 1\n", ConfigTooDeep, 5, "x")
	if e := failYAML(t, "cosmo:\n  halo_overdensti: 5\n"); e.Error() != "line 2: unknown key" {
		t.Fatal(e.Error())
	}
	for _, v := range []string{"inf", "nan", "infinity", "1e999"} {
		if e := failYAML(t, "cosmo:\n  w0: "+v+"\n"); e.Kind != ConfigBadNumber {
			t.Fatal(v, e)
		}
	}
}

func TestSettingsErrorKinds(t *testing.T) {
	cases := []struct {
		text string
		kind ConfigErrorKind
	}{
		{"cosmo:\n  parameters.om0: 1.5\n", ConfigOutOfRange},
		{"cosmo:\n  parameters.h0: 0\n", ConfigOutOfRange},
		{"cosmo:\n  include_radiation: 2\n", ConfigOutOfRange},
		{"cosmo:\n  parameters: nope\n", ConfigUnknownSet},
		{"cosmo:\n  w0: 1\n  w0: 2\n", ConfigDuplicateKey},
		{"cosmo:\n  - a\n", ConfigNotSupported},
		{"cosmo:\n  w0: [1]\n", ConfigNotSupported},
		{"cosmo:\n  w0: &a 1\n", ConfigNotSupported},
		{"cosmo:\n  w0: {a: 1}\n", ConfigNotSupported},
		{"cosmo:\n\tw0: 1\n", ConfigBadSyntax},
		{"cosmo:\n  w0 1\n", ConfigBadSyntax},
		{"cosmo:\n  w0: 'a\n", ConfigBadSyntax},
		{"---\n---\ncosmo:\n", ConfigBadSyntax},
		{"cosmo:\ncosmo:\n", ConfigDuplicateSection},
	}
	for _, c := range cases {
		if e := failYAML(t, c.text); e.Kind != c.kind {
			t.Errorf("%q: %v want %v", c.text, e.Kind, c.kind)
		}
	}
}

func TestSettingsRoundTripAndFingerprint(t *testing.T) {
	d := DefaultSettings()
	if back, err := SettingsFromYAML(d.YAML()); err != nil || back != d {
		t.Fatal(err)
	}
	s := d
	s.Parameters.H0.Value = 70.123456789
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(s.Set("parameters.h0_sd", 1.5))
	must(s.Set("w0", -0.9))
	must(s.Set("w0_sd", 0.1))
	must(s.Set("wa", 0.2))
	must(s.Set("parameters.t_cmb0_sd", 0.001))
	s.IncludeRadiation = false
	s.HaloReference = HaloReferenceVirialBn98
	s.HaloOverdensity = 500
	must(s.SetNamed("concentration_relation", "duffy2008_200c_full_z0_2"))
	must(s.Set("concentration_relation.a_sd", 0.5))
	must(s.Set("multiplicity_function.c_cut", 1.5))
	text := s.YAML()
	back, err := SettingsFromYAML(text)
	if err != nil || back != s {
		t.Fatalf("%v\n%s", err, text)
	}
	if s.Fingerprint() == d.Fingerprint() || back.Fingerprint() != s.Fingerprint() {
		t.Fatal("fingerprint")
	}
	u := s
	must(u.Set("multiplicity_function.c_cut", 1.6))
	if u.Fingerprint() == s.Fingerprint() {
		t.Fatal("fingerprint ignores a change")
	}
}

func TestSettingsSameChangeByAttributeYAMLEnv(t *testing.T) {
	dist := func(s *Settings) float64 {
		v, err := ComovingDistanceWith(s, 1.0)
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	d := DefaultSettings()
	base := dist(&d)
	a := DefaultSettings()
	a.Parameters.H0.Value = 70
	y := DefaultSettings()
	if _, err := y.ApplyYAML("cosmo:\n  parameters.h0: 70\n"); err != nil {
		t.Fatal(err)
	}
	e := DefaultSettings()
	if n, err := e.ApplyEnvText("# c\nOTHER=1\nexport RICEMATH_COSMO_PARAMETERS__H0=\"70\"\n"); n != 1 || err != nil {
		t.Fatal(n, err)
	}
	v := DefaultSettings()
	if ok, err := v.ApplyEnvVar("RICEMATH_COSMO_PARAMETERS__H0", " 70 "); !ok || err != nil {
		t.Fatal(ok, err)
	}
	if ok, err := v.ApplyEnvVar("PATH", "x"); ok || err != nil {
		t.Fatal(ok, err)
	}
	r := dist(&a)
	if r == base {
		t.Fatal("a changed setting must change the distance")
	}
	for _, o := range []*Settings{&y, &e, &v} {
		if math.Float64bits(dist(o)) != math.Float64bits(r) {
			t.Fatal("attribute, yml and env give different bits")
		}
	}
	if sd, gerr := e.Get("parameters.h0_sd"); gerr != nil || sd != 0 {
		t.Fatal("a set value is exact")
	}
}

func TestSettingsEnvErrors(t *testing.T) {
	s := DefaultSettings()
	text := "A=1\nRICEMATH_COSMO_NOPE=1\n"
	_, err := s.ApplyEnvText(text)
	e := cfgKind(t, err)
	if e.Kind != ConfigUnknownKey || e.Line != 2 || text[e.Start:e.End] != "NOPE" || s != DefaultSettings() {
		t.Fatalf("%+v", e)
	}
	for _, c := range []struct {
		text string
		kind ConfigErrorKind
	}{
		{"RICEMATH_COSMO_W0=1\nRICEMATH_COSMO_W0=2\n", ConfigDuplicateKey},
		{"RICEMATH_COSMO_PARAMETERS__H0=-1\n", ConfigOutOfRange},
		{"RICEMATH_COSMO_W0\n", ConfigBadSyntax},
	} {
		_, err := s.ApplyEnvText(c.text)
		if cfgKind(t, err).Kind != c.kind {
			t.Errorf("%q", c.text)
		}
	}
	if _, err := s.ApplyEnvVar("RICEMATH_COSMO_X", "1"); cfgKind(t, err).Kind != ConfigUnknownKey {
		t.Fatal("env var")
	}
}

func TestSettingsFunctionsMatchPlainCalls(t *testing.T) {
	s := DefaultSettings()
	s.IncludeRadiation = false
	if err := s.Set("parameters.h0", 70); err != nil {
		t.Fatal(err)
	}
	if err := s.Set("parameters.om0", 0.3); err != nil {
		t.Fatal(err)
	}
	c, err := SettingsCosmology(&s)
	requireNoError(t, err)
	w, err := ComovingDistanceWith(&s, 0.5)
	requireNoError(t, err)
	p, err := ComovingDistance(&c, 0.5)
	requireNoError(t, err)
	if math.Float64bits(w) != math.Float64bits(p) {
		t.Fatal("comoving distance")
	}
	r, err := HaloRadiusKpcWith(&s, 0.3, 1e13)
	pr, perr := HaloRadiusKpc(&c, 0.3, 1e13, 200)
	requireNoError(t, perr)
	if err != nil || math.Float64bits(r) != math.Float64bits(pr) {
		t.Fatal("halo radius", err)
	}
	s.HaloReference = HaloReferenceMean
	if m, herr := HaloRadiusKpcWith(&s, 0.3, 1e13); herr != nil || !(m > r) {
		t.Fatal("mean reference")
	}
	s.HaloReference = HaloReferenceVirialBn98
	if _, err := HaloMassMsunWith(&s, 0.3, r); err != nil {
		t.Fatal(err)
	}
	if _, err := HaloConcentrationWith(&s, 1e13, 0); err == nil {
		t.Fatal("concentration needs the same definition")
	}
	s.HaloReference = HaloReferenceCritical
	if v, err := HaloConcentrationWith(&s, 1e13, 0); err != nil || !(v > 1) {
		t.Fatal(v, err)
	}
	if v, err := HaloMultiplicityWith(&s, 1, 0); err != nil || !(v > 0) {
		t.Fatal(v, err)
	}
	for i, f := range []func(*Settings, float64) (float64, error){
		LuminosityDistanceWith, AngularDiameterDistanceWith, DistanceModulusWith,
		LookbackTimeWith, AgeWith, ProperKpcPerArcsecWith,
	} {
		if v, err := f(&s, 1); err != nil || math.IsNaN(v) || math.IsInf(v, 0) {
			t.Fatal(i, v, err)
		}
	}
	if v, err := LuminosityErgSWith(&s, 1, 1e-13); err != nil || !(v > 0) {
		t.Fatal(v, err)
	}
}

func TestSettingsDarkEnergyAndRadiation(t *testing.T) {
	s := DefaultSettings()
	c, err := SettingsCosmology(&s)
	if err != nil {
		t.Fatal(err)
	}
	if c.DarkEnergy().Kind != DarkEnergyLambda {
		t.Fatal("lambda")
	}
	s.W0 = Measured[float64]{Value: -0.9}
	if c, err = SettingsCosmology(&s); err != nil || c.DarkEnergy().Kind != DarkEnergyConstantW {
		t.Fatal("constant w")
	}
	s.Wa = Measured[float64]{Value: 0.1}
	if c, err = SettingsCosmology(&s); err != nil || c.DarkEnergy().Kind != DarkEnergyW0Wa {
		t.Fatal("w0wa")
	}
	w := DefaultSettings()
	if err := w.SetNamed("parameters", "wmap9_ecmb_bao_h0"); err != nil {
		t.Fatal(err)
	}
	if _, err := SettingsCosmology(&w); err == nil {
		t.Fatal("no radiation values")
	}
	w.IncludeRadiation = false
	if _, err := SettingsCosmology(&w); err != nil {
		t.Fatal(err)
	}
	if cfgKind(t, w.SetNamed("parameters", "x")).Kind != ConfigUnknownSet || cfgKind(t, w.Set("nope", 1)).Kind != ConfigUnknownKey {
		t.Fatal("kinds")
	}
	d := DefaultSettings()
	if _, err := SettingsMeasuredCosmology(&d); err != nil {
		t.Fatal(err)
	}
}

func TestSettingsFromFileAndEnv(t *testing.T) {
	path := filepath.Join(t.TempDir(), "c.yml")
	if err := os.WriteFile(path, []byte("cosmo:\n  halo_overdensity: 500\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	s, err := SettingsFromFile(path)
	if err != nil || s.HaloOverdensity != 500 {
		t.Fatal(s.HaloOverdensity, err)
	}
	if _, err = SettingsFromFile(path + ".none"); err == nil {
		t.Fatal("a missing file is an error")
	}
	t.Setenv("RICEMATH_COSMO_HALO_OVERDENSITY", "300")
	e, err := SettingsFromEnv()
	if err != nil || e.HaloOverdensity != 300 {
		t.Fatal(e.HaloOverdensity, err)
	}
	t.Setenv("RICEMATH_COSMO_NOPE", "1")
	if _, err := SettingsFromEnv(); err == nil {
		t.Fatal("bad variable")
	}
}

// requireNoError stops the test when err is set.
func requireNoError(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

// Given a numeric key, when value and uncertainty are set together, then both change or neither does.
func TestSettingsSetWithSDIsAtomic(t *testing.T) {
	s := DefaultSettings()
	value, sd := s.Parameters.H0.Value, setNumberSD(s.Parameters.H0)
	if err := s.SetWithSD("parameters.h0", value, sd); err != nil {
		t.Fatal(err)
	}
	if got, err := s.Get("parameters.h0_sd"); err != nil || got != sd || s.Parameters.H0.Value != value {
		t.Fatal("value and uncertainty", got, err)
	}
	cases := []struct {
		key       string
		value, sd float64
		kind      ConfigErrorKind
	}{
		{"parameters.h0", value + 1, -1, ConfigNegativeStdDev},
		{"parameters.h0", value + 1, math.NaN(), ConfigBadNumber},
		{"parameters.h0", value + 1, math.Inf(1), ConfigBadNumber},
		{"parameters.h0", 0, sd, ConfigOutOfRange},
		{"parameters.h0", math.NaN(), sd, ConfigBadNumber},
		{"halo_overdensity", 500, sd, ConfigUnknownKey},
		{"parameters.h0_sd", sd, sd, ConfigUnknownKey},
		{"nope", value, sd, ConfigUnknownKey},
		{"parameters", value, sd, ConfigNotSupported},
	}
	for _, tc := range cases {
		before := s
		if err := s.SetWithSD(tc.key, tc.value, tc.sd); cfgKind(t, err).Kind != tc.kind {
			t.Errorf("%s: got %v, want %v", tc.key, err, tc.kind)
		}
		if s != before {
			t.Fatalf("%s: failed update changed settings", tc.key)
		}
	}
	if err := s.SetWithSD("parameters.h0", value+1, 0); err != nil {
		t.Fatal(err)
	}
	if got, err := s.Get("parameters.h0_sd"); err != nil || got != 0 || s.Parameters.H0.Value != value+1 {
		t.Fatal("exact value", got, err)
	}
}

// Given the halo reference rows, when settings receive their measured inputs, then radii meet each row's bound.
func TestSettingsSetWithSDReplaysHaloFixtures(t *testing.T) {
	table := dataTable(t, "halo.tsv")
	count := 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "halo_radius_kpc" || row[table.Col("type")] != "f64" {
			continue
		}
		g := func(name string) float64 { return num(t, row[table.Col(name)]) }
		s := DefaultSettings()
		s.IncludeRadiation = false
		if err := s.SetWithSD("parameters.h0", g("a1"), 0); err != nil {
			t.Fatal(err)
		}
		if err := s.SetWithSD("parameters.om0", g("a2"), 0); err != nil {
			t.Fatal(err)
		}
		if err := s.Set("halo_overdensity", g("a5")); err != nil {
			t.Fatal(err)
		}
		y, err := HaloRadiusKpcWith(&s, g("a3"), g("a4"))
		if bound := g("k") * epsOf[float64]() * math.Abs(g("value")); err != nil || math.Abs(y-g("value")) > bound {
			t.Errorf("%v: got %v, %v", row, y, err)
		}
		count++
	}
	if count == 0 {
		t.Fatal("no halo radius rows replayed")
	}
}
