package com.ricemath.cosmo;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/halo.tsv through the halo methods, and checks the parameter sets and one invalid input. */
public final class HaloTest {
    private HaloTest() { }
    private static void rejects(Runnable call, String message) {
        try {
            call.run();
        } catch (CosmoException expected) {
            return;
        }
        throw new AssertionError(message);
    }
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/halo.tsv"))) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] f = line.split("\t");
            if (f[0].equals("tinker_alpha")) continue;
            boolean single = f[1].equals("f32");
            Class<?> scalar = single ? float.class : double.class;
            double[] a = new double[5];
            for (int i = 0; i < 5; i++) a[i] = ReplayTest.real(f[3 + i]);
            Method found = null;
            for (Method method : Cosmo.class.getMethods()) {
                if (!method.getName().equals(camel(f[0]))) continue;
                Class<?>[] types = method.getParameterTypes();
                if (types.length == 0 || types[0] == Measured.class || types[types.length - 1] == Settings.class) continue;
                boolean match = types[0] == (single ? ParamsF32.class : Params.class)
                    || (types[0] == String.class ? types[1] == scalar : types[0] == scalar);
                if (match && method.getReturnType() == scalar) found = method;
            }
            ReplayTest.require(found != null, "No method for " + f[0]);
            Class<?>[] types = found.getParameterTypes();
            Object[] values = new Object[types.length];
            int next = 0;
            for (int i = 0; i < types.length; i++) {
                if (types[i] == String.class) values[i] = f[2];
                else if (types[i] == Params.class) { values[i] = Params.flat(a[0], a[1]); next = 2; }
                else if (types[i] == ParamsF32.class) { values[i] = ParamsF32.flat((float) a[0], (float) a[1]); next = 2; }
                else values[i] = single ? (Object) (float) a[next++] : (Object) a[next++];
            }
            double got;
            try {
                got = ((Number) found.invoke(null, values)).doubleValue();
            } catch (InvocationTargetException ex) {
                throw new AssertionError(line, ex.getCause());
            }
            double oracle = Double.parseDouble(f[8]);
            double bound = Double.parseDouble(f[9]) * (single ? Math.ulp(1.0f) : Math.ulp(1.0)) * Math.abs(oracle);
            ReplayTest.require(Math.abs(got - oracle) <= bound, f[0] + " " + f[1] + ": " + got + " against " + oracle);
            rows++;
        }
        ReplayTest.require(rows > 150, "Replayed only " + rows + " rows");
        var model = Params.flat(70.0, 0.3);
        rejects(() -> Cosmo.haloRadiusKpc(model, 0.0, -1.0, 200.0), "Negative mass");
        rejects(() -> Cosmo.nfwConvertConcentration(-5.0, 200.0, 500.0), "Negative concentration");
        rejects(() -> Cosmo.haloConcentration("no_such_key", 1e12, 0.0), "Unknown key");
        rejects(() -> Cosmo.setValuesOf("no_such_key"), "Unknown set");
        rejects(() -> Cosmo.setKey(Cosmo.setCount()), "Index out of range");
        ReplayTest.require(Cosmo.luminosityErgS(model, 0.1, 1e-12) > 0 && Cosmo.fluxErgSCm2(model, 0.1, 1e43) > 0
            && Cosmo.bandLuminosityErgS(model, 0.1, 1e-12, 1.8) > 0, "Luminosity and flux");
        ReplayTest.require(Cosmo.properKpcPerArcsec(model, 1.0) > 8.0 && Cosmo.lookbackTimeBetween(model, 0.5, 1.0) > 0
            && Cosmo.surveyComovingVolume(model, 0.5, 1.0, 100.0) > 0, "Observer functions");
        ReplayTest.require(Cosmo.setCount() >= 3, "Sets");
        for (int i = 0; i < Cosmo.setCount(); i++) {
            String key = Cosmo.setKey(i);
            double[] values = Cosmo.setValuesOf(key);
            Params p = Cosmo.setParams(key, true);
            ReplayTest.require(values.length == 25 && p.h0() == values[0] && p.om0() == values[3], key);
            double age = Cosmo.age(p, 0.0);
            ReplayTest.require(age > 12.0 && age < 15.0, key + " age");
        }
        System.out.println("HaloTest: " + rows + " rows, sets and invalid inputs");
    }
    private static String camel(String name) { return CoverageTest.camel(name); }
}
