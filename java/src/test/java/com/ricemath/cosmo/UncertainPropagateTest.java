package com.ricemath.cosmo;

import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.Map;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Proves tests/features/cosmo_java_propagation.feature; each scenario is named in a comment. */
public final class UncertainPropagateTest {
    private UncertainPropagateTest() { }

    private static final Map<String, Double> SAMPLE = Map.ofEntries(
        Map.entry("z", 0.5), Map.entry("z1", 0.2), Map.entry("z2", 0.7), Map.entry("value", 1000.0),
        Map.entry("ob0", 0.045), Map.entry("k", 0.1), Map.entry("nS", 0.96), Map.entry("amplitude", 2.0e-9),
        Map.entry("sigma8", 0.8), Map.entry("omegaB", 0.045), Map.entry("omegaM", 0.3), Map.entry("h", 0.7),
        Map.entry("tCmb", 2.7255), Map.entry("baryonH2", 0.0224), Map.entry("matterH2", 0.14));

    private static void require(boolean ok, String text) {
        ReplayTest.require(ok, text);
    }

    private static Object call(Method method, Object[] arguments) throws Exception {
        try { return method.invoke(null, arguments); }
        catch (java.lang.reflect.InvocationTargetException ex) { return ex.getCause(); }
    }

    /** Scenario: Call every measured overload. */
    private static void everyOverload(Params params) throws Exception {
        int compared = 0;
        int overloads = 0;
        for (Method measured : Cosmo.class.getMethods()) {
            Class<?>[] types = measured.getParameterTypes();
            if (types.length == 0 || !java.util.Arrays.asList(types).contains(Measured.class)) continue;
            overloads++;
            var plainTypes = new Class<?>[types.length];
            var plainArguments = new Object[types.length];
            var measuredArguments = new Object[types.length];
            int index = 0;
            for (var parameter : measured.getParameters()) {
                if (types[index] == Params.class) {
                    plainTypes[index] = Params.class;
                    plainArguments[index] = params;
                    measuredArguments[index] = params;
                } else {
                    Double sample = SAMPLE.get(parameter.getName());
                    if (sample == null) sample = SAMPLE.get(parameter.getName().replaceFirst("^arg", ""));
                    require(sample != null || !parameter.isNamePresent(), "no sample for " + parameter.getName());
                    double x = sample == null ? 0.5 : sample;
                    plainTypes[index] = double.class;
                    plainArguments[index] = x;
                    measuredArguments[index] = Measured.exact(x);
                }
                index++;
            }
            Method plain = Cosmo.class.getMethod(measured.getName(), plainTypes);
            Object expected = call(plain, plainArguments);
            Object actual = call(measured, measuredArguments);
            if (expected instanceof Throwable plainError) {
                // The plain call fails for this sample: the measured call must fail with the same kind and field.
                require(actual instanceof CosmoException a && plainError instanceof CosmoException p
                    && a.kind == p.kind && a.field.equals(p.field), measured.getName() + ": " + actual);
                continue;
            }
            require(actual instanceof Uncertain, measured.getName() + ": " + actual);
            Uncertain u = (Uncertain) actual;
            require(u.isAvailable() && u.stdDev() == 0.0, measured.getName() + " exact std");
            require(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits((Double) expected),
                measured.getName() + " bits");
            compared++;
        }
        require(overloads >= 40 && compared >= 30, "overloads " + overloads + " compared " + compared);
    }

    /** Scenario: Propagate independent and correlated inputs. */
    private static void propagate(Params params) {
        double[] value = {params.h0(), params.om0(), params.ode0(), params.tCmb0(), params.nEff(), params.w0(), params.wa(), 0.5};
        double[] sd = {1.5, 0.01, 0, 0, 0, 0, 0, 0.02};
        Uncertain independent = Cosmo.comovingDistancePropagate(params, value, sd, null);
        double[] g = independent.gradient();
        double sum = 0;
        for (int i = 0; i < 8; i++) sum += g[i] * g[i] * sd[i] * sd[i];
        require(Math.abs(independent.stdDev() * independent.stdDev() - sum) <= 1e-12 * sum, "independent variance");
        double[] corr = new double[64];
        for (int i = 0; i < 8; i++) corr[i * 9] = 1.0;
        corr[0 * 8 + 7] = 0.5;
        corr[7 * 8 + 0] = 0.5;
        Uncertain correlated = Cosmo.comovingDistancePropagate(params, value, sd, corr);
        double expected = sum + 2 * g[0] * g[7] * sd[0] * sd[7] * 0.5;
        double actual = correlated.stdDev() * correlated.stdDev();
        require(Math.abs(actual - expected) <= 1e-12 * Math.abs(expected), "correlated variance");
        double[] identity = new double[64];
        for (int i = 0; i < 8; i++) identity[i * 9] = 1.0;
        require(Cosmo.comovingDistancePropagate(params, value, sd, identity).stdDev() == independent.stdDev(), "identity default");
        Uncertain onlyOne = Cosmo.comovingDistancePropagate(params, value, new double[] {0, 0, 0, 0, 0, 0, 0, 0.02}, null);
        require(Math.abs(onlyOne.stdDev() - Math.abs(g[7]) * 0.02) <= 1e-12 * onlyOne.stdDev(), "exact inputs add nothing");
        require(Cosmo.comovingDistancePropagate(params, value, new double[8], null).stdDev() == 0.0, "all exact");
        Uncertain overload = Cosmo.comovingDistance(params, new Measured(0.5, 0.02));
        require(overload.stdDev() == onlyOne.stdDev() && overload.gradient().length == 8, "overload matches Propagate");
        try {
            Cosmo.comovingDistancePropagate(params, new double[3], new double[3], null);
            throw new AssertionError("short array accepted");
        } catch (IllegalArgumentException expectedError) {
            require(true, "length check");
        }
    }

    /** Scenarios: Report an input near its limit, Propagate at a corner and Preserve complete gradients. */
    private static void nearLimit(Params params) {
        var records = new ArrayList<LogRecord>();
        var logger = java.util.logging.Logger.getLogger("com.ricemath.cosmo");
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() { }
            @Override public void close() { }
        };
        logger.addHandler(handler);
        logger.setUseParentHandlers(false);
        try {
            Uncertain u = Cosmo.distanceModulus(params, new Measured(0.001, 0.001));
            require(u.isAvailable() && u.warnings().size() == 1 && u.warnings().get(0).contains("near_limit")
                && u.warnings().get(0).contains("input 7") && u.toString().contains("near_limit"), u.toString());
            long warnings = records.stream().filter(r -> r.getLevel() == Level.WARNING).count();
            require(warnings == 1, "one WARNING, got " + warnings);
            Uncertain far = Cosmo.distanceModulus(params, new Measured(0.5, 0.001));
            require(far.warnings().isEmpty() && records.size() == 1, "no warning far from the limit");
            // The curvature seam of the volume and the sinc seam of the transfer function keep their full gradient.
            Uncertain seam = Cosmo.transferEh98(new Measured(1e-8, 1e-9), Measured.exact(0.3), Measured.exact(0.05),
                Measured.exact(0.7), Measured.exact(2.7255));
            require(seam.warnings().size() == 1 && seam.gradient().length == 5 && seam.stdDev() > 0, seam.toString());
        } finally {
            logger.removeHandler(handler);
            logger.setUseParentHandlers(true);
        }
    }

    /** Scenarios: Preserve C error details and Handle a discontinuous output. */
    private static void errors(Params params) {
        try {
            Cosmo.comovingDistance(params, new Measured(-1, 0.1));
            throw new AssertionError("negative z accepted");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.INVALID_INPUT && ex.field.equals("z") && ex.argumentPosition == 1
                && !ex.reason.isEmpty(), ex.toString());
        }
        double[] value = {70, 0.3, 0.7, 0, 0, -1, 0, 0.5};
        double[] sd = new double[8];
        double[] bad = new double[64];
        try {
            Cosmo.comovingDistancePropagate(params, value, sd, bad);
            throw new AssertionError("bad correlation accepted");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.BAD_CORRELATION && ex.field.equals("corr"), ex.toString());
        }
        sd[7] = Double.NaN;
        try {
            Cosmo.comovingDistancePropagate(params, value, sd, null);
            throw new AssertionError("NaN std accepted");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.BAD_STD_DEV && ex.field.equals("std_dev"), ex.toString());
        }
        try {
            Cosmo.sigma8FromAmplitude(params, Measured.exact(0.96), new Measured(0.0, 1e-9), Measured.exact(0.045),
                Measured.exact(2.7255));
            throw new AssertionError("no output left but no error");
        } catch (CosmoException ex) {
            require(ex.kind == CosmoException.Kind.UNAVAILABLE, ex.toString());
        }
    }

    public static void main(String[] args) throws Exception {
        long t0 = System.nanoTime();
        Params params = Params.flat(70, 0.3);
        everyOverload(params);
        propagate(params);
        nearLimit(params);
        errors(params);
        // Scenario: Verify propagation guardrails
        require(System.nanoTime() - t0 < 60_000_000_000L, "slow");
        System.out.println("UncertainPropagateTest ok");
    }
}
