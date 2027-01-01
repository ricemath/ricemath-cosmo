package com.ricemath.cosmo;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Given the settings record, checks the config cases, the order of the sources and the settings argument. */
public final class SettingsTest {
    private SettingsTest() { }
    private static final String YAML = "cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n"
        + "  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n";

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    private static void same(double a, double b, String what) {
        check(a == b, what + ": " + a + " != " + b);
    }

    public static void main(String[] args) throws Exception {
        Settings s = Settings.defaults();
        same(s.get("parameters.h0"), 67.36, "default h0");
        same(s.get("parameters.h0_sd"), 0.54, "default h0_sd");
        same(s.get("w0"), -1.0, "default w0");
        same(s.get("halo_overdensity"), 200.0, "default overdensity");
        check(s.getNamed("parameters").equals("planck2018_ttteee_lowe_lensing"), "default set");
        s.validate();
        check(s.describe().get("parameters.h0").origin().equals("default"), "source default");

        check(s.applyYaml(YAML) == 5, "five lines");
        same(s.get("parameters.h0"), 70.0, "h0");
        same(s.get("parameters.h0_sd"), 1.2, "h0_sd");
        same(s.get("parameters.om0"), 0.3111, "om0");
        check(s.getNamed("halo_reference").equals("mean"), "choice");
        check(s.describe().get("parameters.h0").origin().equals("program"), "source program");
        long before = s.fingerprint();
        String text = "cosmo:\n  halo_overdensti: 5\n";
        try {
            s.applyYaml(text);
            throw new AssertionError("no error");
        } catch (CosmoException e) {
            check(e.line() == 2 && e.key().equals("halo_overdensti"), "line and key: " + e.line() + " " + e.key());
            check(e.getMessage().contains("line=2"), "message has the line");
        }
        check(s.fingerprint() == before, "a failed apply changes nothing");
        Params q = s.cosmology();
        same(q.h0(), 70.0, "cosmology h0");
        same(q.om0(), 0.3111, "cosmology om0");
        Settings again = Settings.defaults();
        again.applyYaml(s.yaml());
        check(again.fingerprint() == s.fingerprint(), "written text reads back");
        check(Settings.defaults().applyYaml("a: 1\n") == 0 && Settings.defaults().applyYaml("") == 0, "no cosmo lines");

        Settings n = Settings.defaults();
        check(n.applyEnvText("RICEMATH_COSMO_W0=-0.9\nOTHER=1\n") == 1, "env text");
        same(n.get("w0"), -0.9, "w0");
        check(!n.applyEnvVar("HOME", "x"), "not a key variable");
        check(n.applyEnvVar("RICEMATH_COSMO_HALO_OVERDENSITY", "500"), "variable");
        same(n.get("halo_overdensity"), 500.0, "overdensity");
        n.setNamed("parameters", "planck2018_ttteee_lowe_lensing_bao");
        check(n.getNamed("parameters").equals("planck2018_ttteee_lowe_lensing_bao"), "set_named");
        check(n.copy().fingerprint() == n.fingerprint(), "copy");
        try {
            n.set("no_such_key", 1.0);
            throw new AssertionError("unknown key accepted");
        } catch (CosmoException expected) {
            check(expected.key().equals("no_such_key") || !expected.key().isEmpty(), "key named");
        }

        Path folder = Files.createTempDirectory("ricemath-settings");
        Path file = folder.resolve("ricemath.yml");
        Files.writeString(file, "cosmo:\n  w0: -0.9\n  wa: 0.1\n");
        Settings g = Settings.fromFile(file);
        same(g.get("w0"), -0.9, "from file");
        check(g.describe().get("w0").origin().equals("file:" + file), "source file");
        Settings none = Settings.fromEnvironment(Map.of());
        same(none.get("w0"), -1.0, "no source");
        Settings viaFile = Settings.fromEnvironment(Map.of("RICEMATH_CONFIG", file.toString()));
        same(viaFile.get("w0"), -0.9, "file w0");
        same(viaFile.get("wa"), 0.1, "file wa");
        Settings both = Settings.fromEnvironment(Map.of("RICEMATH_CONFIG", file.toString(), "RICEMATH_COSMO_W0", "-0.8"));
        same(both.get("w0"), -0.8, "variable after file");
        same(both.get("wa"), 0.1, "file kept");
        both.set("w0", -0.7);
        same(both.get("w0"), -0.7, "program after variable");
        try {
            Settings.fromEnvironment(Map.of("RICEMATH_CONFIG", folder.resolve("missing.yml").toString()));
            throw new AssertionError("missing file accepted");
        } catch (java.io.UncheckedIOException expected) {
            check(true, "missing file is an error");
        }

        Settings m = Settings.defaults();
        m.set("parameters.h0", 70.0);
        m.set("parameters.om0", 0.3);
        m.set("include_radiation", 0.0);
        Params model = new Params(70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0, 0);
        double flat = Cosmo.comovingDistance(model, 1.0);
        double viaSettings = Cosmo.comovingDistance(1.0, m);
        check(Math.abs(viaSettings - flat) <= 1e-9 * flat, "settings give the model result: " + viaSettings + " " + flat);
        Settings changed = Settings.defaults();
        changed.set("w0", -0.6);
        check(Cosmo.comovingDistance(1.0, changed) != Cosmo.comovingDistance(1.0, Settings.defaults()), "changed setting");
        try {
            Cosmo.comovingDistance(-1.0, m);
            throw new AssertionError("bad redshift accepted");
        } catch (CosmoException expected) {
            check(expected.kind == CosmoException.Kind.INVALID_INPUT, "invalid input");
        }
        System.out.println("SettingsTest ok");
    }
}
