package com.ricemath.cosmo;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Compares the structure and recombination functions with the reference files of tests/data. */
public final class StructureTest {
    private StructureTest() { }
    static List<String[]> rows(String file) throws Exception {
        return Files.readAllLines(Path.of("tests/data/" + file)).stream()
            .filter(s -> !s.startsWith("#") && !s.isBlank() && !s.startsWith("function\t"))
            .map(s -> s.split("\t", -1)).toList();
    }
    static double num(String s) { return Double.parseDouble(s); }
    static void near(double got, double oracle, double bound, String row) {
        ReplayTest.require(Math.abs(got - oracle) <= bound, row + " got " + got);
    }
    public static void main(String[] args) throws Exception {
        int count = 0;
        for (String[] r : rows("power_spectrum.tsv")) {
            Params p = Params.flat(num(r[3]) * 100, num(r[1]));
            double ob = num(r[2]), tc = num(r[4]), ns = num(r[5]), a1 = num(r[6]), a2 = num(r[7]);
            double got = switch (r[0]) {
                case "power" -> Cosmo.powerSpectrumEh98(p, a1, a2, ns, 2.5e4, ob, tc);
                case "sigma8" -> Cosmo.sigma8FromAmplitude(p, ns, a1, ob, tc);
                default -> Cosmo.amplitudeFromSigma8(p, ns, a1, ob, tc);
            };
            near(got, num(r[8]), num(r[9]) * Math.abs(num(r[8])), String.join(" ", r));
            count++;
        }
        for (String[] r : rows("transfer_eh98.tsv")) {
            double[] v = {num(r[5]), num(r[1]), num(r[2]), num(r[3]), num(r[4])};
            double got = r[0].equals("transfer_eh98") ? Cosmo.transferEh98(v[0], v[1], v[2], v[3], v[4])
                : Cosmo.transferEh98Nowiggle(v[0], v[1], v[2], v[3], v[4]);
            near(got, num(r[6]), num(r[7]) * (Math.abs(num(r[6])) + 1e-3), String.join(" ", r));
            count++;
        }
        for (String[] r : rows("recombination.tsv")) {
            if (!r[1].equals("f64")) continue;
            double got = r[0].equals("recombination_redshift_hs96") ? Cosmo.recombinationRedshiftHs96(num(r[2]), num(r[3]))
                : Cosmo.dragRedshiftEh98(num(r[2]), num(r[3]));
            near(got, num(r[4]), num(r[6]) * Math.ulp(1.0) * Math.abs(num(r[4])), String.join(" ", r));
            count++;
        }
        String page = Files.readString(Path.of("java/README.md"));
        Params model = Params.flat(70, 0.3);
        double[] shown = {Cosmo.powerSpectrumEh98(model, 0.1, 0.0, 0.96, 25000.0, 0.05, 2.725),
            Cosmo.sigma8FromAmplitude(model, 0.96, 25000.0, 0.05, 2.725),
            Cosmo.amplitudeFromSigma8(model, 0.96, 0.8, 0.05, 2.725),
            Cosmo.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725), Cosmo.transferEh98Nowiggle(0.1, 0.3, 0.05, 0.7, 2.725),
            Cosmo.recombinationRedshiftHs96(0.0224, 0.14), Cosmo.dragRedshiftEh98(0.0224, 0.14)};
        for (double value : shown) ReplayTest.require(page.contains("gives `" + value + "`"), "Page output differs: " + value);
        float single = Cosmo.dragRedshiftEh98(0.0224f, 0.14f);
        ReplayTest.require(single > 1000f && single < 1100f, "f32 drag redshift " + single);
        try {
            Cosmo.recombinationRedshiftHs96(0.5, 0.1);
            throw new AssertionError("Invalid baryon density accepted");
        } catch (CosmoException ex) {
            ReplayTest.require(ex.kind == CosmoException.Kind.INVALID_INPUT && ex.field.equals("baryon_h2"), ex.toString());
        }
        try {
            Cosmo.powerSpectrumEh98(Params.flat(70, 0.3), -1, 0, 0.96, 2.5e4, 0.05, 2.725);
            throw new AssertionError("Negative wave number accepted");
        } catch (CosmoException ex) {
            ReplayTest.require(ex.kind == CosmoException.Kind.INVALID_INPUT, ex.toString());
        }
        System.out.println("StructureTest: " + count + " reference rows and invalid inputs passed");
    }
}
