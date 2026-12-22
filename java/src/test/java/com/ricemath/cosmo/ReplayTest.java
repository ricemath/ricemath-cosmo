package com.ricemath.cosmo;

import java.lang.reflect.InvocationTargetException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays all oracle models, forward values and inverse values in both precisions. */
public final class ReplayTest {
    private ReplayTest() { }
    static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    static double real(String value) {
        return switch (value) {
            case "-" -> 0;
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }
    static List<String[]> rows(String file) throws Exception {
        return Files.readAllLines(Path.of("tests/fixtures/" + file)).stream()
            .filter(s -> !s.startsWith("#") && !s.isBlank()).skip(1)
            .map(s -> s.split("\t", -1)).toList();
    }
    static Object call(String name, Object model, boolean single, double... values) throws Exception {
        Class<?>[] types = new Class<?>[values.length + 1];
        Object[] arguments = new Object[types.length];
        types[0] = single ? ParamsF32.class : Params.class;
        arguments[0] = model;
        for (int i = 0; i < values.length; i++) {
            types[i + 1] = single ? float.class : double.class;
            if (single) arguments[i + 1] = (float) values[i];
            else arguments[i + 1] = values[i];
        }
        try { return Cosmo.class.getMethod(CoverageTest.camel(name), types).invoke(null, arguments); }
        catch (InvocationTargetException ex) {
            if (ex.getCause() instanceof CosmoException failure) throw failure;
            throw ex;
        }
    }
    static void close(double value, double oracle, double bound, String context) {
        require(Double.isFinite(value) && Math.abs(value - oracle) <= bound,
            context + ": " + value + " vs " + oracle + " bound " + bound);
    }
    static Map<String, Object> models(boolean single) throws Exception {
        var models = new HashMap<String, Object>();
        double eps = Math.scalb(1.0, single ? -23 : -52);
        for (String[] r : rows(single ? "models_f32.tsv" : "models.tsv")) {
            int kind = r[1].equals("flat") ? 0 : 1;
            int de = switch (r[7]) { case "lambda" -> 0; case "w" -> 1; default -> 2; };
            Object p;
            if (single) p = new ParamsF32((float) real(r[2]), (float) real(r[3]), (float) real(r[4]),
                (float) real(r[5]), (float) real(r[6]), (float) real(r[8]), (float) real(r[9]), kind, de);
            else p = new Params(real(r[2]), real(r[3]), real(r[4]), real(r[5]), real(r[6]), real(r[8]), real(r[9]), kind, de);
            try {
                Object result = call("model", p, single);
                require(r[17].equals("-"), "Bad model accepted: " + r[0]);
                double[] v;
                if (result instanceof ModelValues m) {
                    v = new double[] {m.ogamma0(), m.onu0(), m.ode0(), m.ok0()};
                    require(m.flat() == (kind == 0) && m.h0() == real(r[2]) && m.om0() == real(r[3]), r[0]);
                } else {
                    var m = (ModelValuesF32) result;
                    v = new double[] {m.ogamma0(), m.onu0(), m.ode0(), m.ok0()};
                    require(m.flat() == (kind == 0) && m.h0() == (float) real(r[2]) && m.om0() == (float) real(r[3]), r[0]);
                }
                for (int i = 0; i < 4; i++) {
                    double scale = i < 2 ? real(r[10 + i]) : 1 + real(r[3]) + v[0] + v[1] + (i == 3 ? v[2] : 0);
                    close(v[i], real(r[10 + i]), real(r[14]) * eps * scale, r[0]);
                }
                models.put(r[0], p);
            } catch (CosmoException ex) {
                require(!r[17].equals("-") && ex.kind == CosmoException.Kind.INVALID_INPUT
                    && ex.field.equals(r[17]) && !ex.reason.isBlank(), r[0] + " " + ex);
            }
        }
        return models;
    }
    static int replay(boolean single) throws Exception {
        String suffix = single ? "_f32" : "";
        double eps = Math.scalb(1.0, single ? -23 : -52);
        var models = models(single);
        int count = 0;
        for (String file : new String[] {"values", "inverse"}) {
            boolean inverse = file.equals("inverse");
            for (String[] r : rows(file + suffix + ".tsv")) {
                String oracle = r[inverse ? 3 : 4];
                double scale = real(r[inverse ? 5 : 6]);
                double bound = real(r[inverse ? 6 : 7]) * eps * scale;
                double[] inputs = inverse || !r[2].equals("-") ? new double[] {real(r[2])} : new double[0];
                if (!inverse && !r[3].equals("-")) inputs = new double[] {real(r[2]), real(r[3])};
                try {
                    double value = ((Number) call(r[0], models.get(r[1]), single, inputs)).doubleValue();
                    require(!oracle.equals("-"), "Expected NoValue: " + r[0] + " " + r[1]);
                    close(value, real(oracle), bound, file + suffix + " " + r[0] + " " + r[1]);
                    if (!inverse && !r[8].equals("-")) {
                        close(value, real(r[8]), bound + Math.abs(real(r[8]) - real(oracle)), "scipy " + r[0]);
                    }
                } catch (CosmoException ex) {
                    require(oracle.equals("-") && ex.kind == CosmoException.Kind.NO_VALUE,
                        "Unexpected error " + r[0] + " " + r[1] + " " + ex);
                }
                count++;
            }
        }
        return count;
    }
    public static void main(String[] args) throws Exception {
        int count = replay(false) + replay(true);
        System.out.println("ReplayTest: " + count + " forward/inverse rows, all models and both precisions passed");
    }
}
