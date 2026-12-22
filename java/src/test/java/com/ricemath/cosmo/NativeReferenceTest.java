package com.ricemath.cosmo;

import java.nio.file.Files;
import java.nio.file.Path;

/** Compares functions without oracle tables to direct C calls, bit for bit. */
public final class NativeReferenceTest {
    private NativeReferenceTest() { }
    public static void main(String[] args) throws Exception {
        int count = 0;
        for (String row : Files.readAllLines(Path.of("target/java/reference.tsv"))) {
            String[] fields = row.split("\t");
            boolean single = fields[1].equals("f32");
            boolean radiation = fields[0].endsWith("horizon");
            Object model;
            if (single) model = radiation ? new ParamsF32(67.5f, 0.31f, 0, 2.725f, 3.046f, -1, 0, 0, 0)
                : ParamsF32.flat(70, 0.3f);
            else model = radiation ? new Params(67.5, 0.31, 0, 2.725, 3.046, -1, 0, 0, 0)
                : Params.flat(70, 0.3);
            double[] input = switch (fields[0]) {
                case "sound_horizon" -> new double[] {0.05, 1100};
                case "particle_horizon" -> new double[] {1100};
                case "comoving_volume_between" -> new double[] {0.5, 2};
                default -> new double[] {1};
            };
            double value = ((Number) ReplayTest.call(fields[0], model, single, input)).doubleValue();
            ReplayTest.require(Double.doubleToLongBits(value) == Double.doubleToLongBits(Double.parseDouble(fields[2])),
                "C and Java bits differ: " + row + " Java=" + value);
            count++;
        }
        ReplayTest.require(count == 10, "Incomplete direct C reference");
        System.out.println("NativeReferenceTest: all 10 extended results match C bits");
    }
}
