package com.ricemath.cosmo;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Proves tests/features/cosmo_java_compatibility.feature; each scenario is named in a comment. */
public final class CompatibilityTest {
    private CompatibilityTest() { }

    private static void require(boolean ok, String text) {
        ReplayTest.require(ok, text);
    }

    private static String camel(String snake) {
        var out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
                continue;
            }
            out.append(up ? Character.toUpperCase(c) : c);
            up = false;
        }
        return out.toString();
    }

    /** Scenarios: Compile and run unchanged plain calls, and Preserve plain call behavior. The calls have no casts. */
    private static void plainCalls() {
        Params p = Params.flat(70.0, 0.3);
        ParamsF32 q = ParamsF32.flat(70.0f, 0.3f);
        double d = Cosmo.comovingDistance(p, 0.5);
        double dInt = Cosmo.comovingDistance(p, 1);
        float f = Cosmo.comovingDistance(q, 0.5f);
        double h = Cosmo.hubbleParameter(p, 0.5);
        float hf = Cosmo.hubbleParameter(q, 0.5f);
        double lt = Cosmo.lookbackTime(p, 0.5);
        float ltf = Cosmo.lookbackTime(q, 0.5f);
        require(d > 0 && dInt > d && f > 0 && h > 70 && hf > 70 && lt > 0 && ltf > 0, "plain values");
        try {
            Cosmo.comovingDistance(p, -1.0);
            throw new AssertionError("negative z accepted");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.INVALID_INPUT && ex.field.equals("z"), ex.toString());
        }
        int plain = 0;
        for (Method m : Cosmo.class.getMethods()) {
            boolean measured = java.util.Arrays.asList(m.getParameterTypes()).contains(Measured.class)
                || m.getName().endsWith("Propagate");
            if (measured || m.getDeclaringClass() != Cosmo.class) continue;
            require(m.getReturnType() != Uncertain.class, m.getName() + " return type");
            plain++;
        }
        require(plain > 40, "plain methods " + plain);
    }

    /** Scenario: Replay the uncertainty reference table. */
    private static int replay() throws Exception {
        int replayed = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] c = line.split("\t", -1);
            String name = camel(c[2]);
            if (c[2].endsWith("_hs96") || c[2].endsWith("_eh98")) continue; // other call shape
            double[] nums = new double[c.length - 3];
            for (int i = 0; i < nums.length; i++) nums[i] = Double.parseDouble(c[i + 3]);
            double[] v = java.util.Arrays.copyOfRange(nums, 0, 8);
            double[] s = java.util.Arrays.copyOfRange(nums, 8, 16);
            int darkEnergy = switch (c[1]) {
                case "lambda" -> 0;
                case "constant" -> 1;
                default -> 2;
            };
            int kind = c[0].equals("1") ? 0 : 1;
            Params params = new Params(v[0], v[1], v[2], v[3], v[4], v[5], v[6], kind, darkEnergy);
            Method propagate;
            try {
                propagate = Cosmo.class.getMethod(name + "Propagate", Params.class, double[].class, double[].class, double[].class);
            } catch (NoSuchMethodException none) {
                continue;
            }
            Uncertain u = (Uncertain) propagate.invoke(null, params, v, s, null);
            Method plain = Cosmo.class.getMethod(name, Params.class, double.class);
            double nominal = (Double) plain.invoke(null, params, v[7]);
            require(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits(nominal), name + " nominal bits");
            double[] g = u.gradient();
            for (int i = 0; i < 8; i++) {
                double want = nums[16 + i];
                require(Math.abs(g[i] - want) <= 1e-9 * Math.abs(want) + 1e-25, name + " gradient " + i + " " + g[i] + " " + want);
            }
            double want = nums[nums.length - 1];
            require(Math.abs(u.stdDev() - want) <= 1e-9 * Math.abs(want) + 1e-25, name + " stdDev " + u.stdDev() + " " + want);
            try {
                Method overload = Cosmo.class.getMethod(name, Params.class, Measured.class);
                double[] only = new double[8];
                only[7] = s[7];
                Uncertain a = (Uncertain) overload.invoke(null, params, new Measured(v[7], s[7]));
                Uncertain b = (Uncertain) propagate.invoke(null, params, v, only, null);
                require(a.value() == b.value() && a.stdDev() == b.stdDev(), name + " overload matches Propagate");
            } catch (NoSuchMethodException none) {
                replayed += 0; // no single-input overload for this function
            }
            replayed++;
        }
        return replayed;
    }

    /** Scenario: Verify boundary behavior through Java. */
    private static void boundary() {
        Params p = Params.flat(70.0, 0.3);
        try {
            Cosmo.comovingDistance(p, new Measured(-1.0, 0.1));
            throw new AssertionError("negative z accepted");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.INVALID_INPUT && ex.field.equals("z") && !ex.reason.isEmpty(), ex.toString());
        }
        Uncertain near = Cosmo.distanceModulus(p, new Measured(0.001, 0.001));
        require(near.isAvailable() && near.warnings().stream().anyMatch(w -> w.contains("near_limit")), near.toString());
        Uncertain far = Cosmo.distanceModulus(p, new Measured(0.5, 0.001));
        require(far.warnings().isEmpty(), "no warning far from the limit");
    }

    /** Scenario: Verify Java usage examples. */
    private static void readme() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        int plainAt = page.indexOf("## Complete example");
        int uncertainAt = page.indexOf("## Uncertainty");
        require(plainAt >= 0 && uncertainAt > plainAt, "plain example first, uncertainty section later");
        String first = page.substring(plainAt, uncertainAt);
        require(!first.contains("Measured") && !first.contains("Propagate"), "first example is plain");
        String later = page.substring(uncertainAt);
        require(later.contains("Cosmo.comovingDistance(model, 0.5)")
            && later.contains("Cosmo.comovingDistance(model, new Measured(0.5, 0.02))"), "both forms side by side");
        require(later.contains("Plain calls do not change."), "states plain calls do not change");
    }

    /** Runs every scenario.
     * @param args unused
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        long t0 = System.nanoTime();
        plainCalls();
        int replayed = replay();
        require(replayed >= 60, "replayed " + replayed);
        boundary();
        readme();
        require(System.nanoTime() - t0 < 60_000_000_000L, "slow");
        System.out.println("CompatibilityTest ok, replayed " + replayed);
    }
}
