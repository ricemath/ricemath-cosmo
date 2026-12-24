package com.ricemath.cosmo;

import java.util.List;

/** Proves tests/features/cosmo_java_types.feature. */
public final class UncertainTypesTest {
    private UncertainTypesTest() { }
    public static void main(String[] args) {
        long t0 = System.nanoTime();
        // Scenario: Construct a measured input
        Measured m = new Measured(1.5, 0.25);
        ReplayTest.require(m.value() == 1.5 && m.stdDev() == 0.25, "construct");
        // Scenario: Construct an exact input
        Measured e = Measured.exact(-3.0);
        ReplayTest.require(e.value() == -3.0 && e.stdDev() == 0.0, "exact");
        // Scenario: Reject invalid standard deviations
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (CosmoException ex) {
                ReplayTest.require(ex.kind == CosmoException.Kind.BAD_STD_DEV && ex.field.equals("std_dev"), ex.toString());
            }
        }
        // Scenario: Inspect an available result
        double[] g = {1.0, 2.0};
        Uncertain u = Uncertain.available(3.0, 0.5, g, List.of("near_limit: z"));
        g[0] = 9.0;
        ReplayTest.require(u.isAvailable() && u.value() == 3.0 && u.stdDev() == 0.5
            && u.gradient()[0] == 1.0 && u.gradient().length == 2
            && u.warnings().equals(List.of("near_limit: z")) && u.toString().contains("near_limit: z"), u.toString());
        ReplayTest.require(!Uncertain.available(1, 0, new double[0], List.of()).toString().contains("warning"), "no warning text");
        // Scenario: Read an unavailable output
        Uncertain n = Uncertain.unavailable("distance", "jump at z");
        ReplayTest.require(!n.isAvailable(), "available");
        try {
            n.value();
            throw new AssertionError("read unavailable");
        } catch (CosmoException ex) {
            ReplayTest.require(ex.kind == CosmoException.Kind.UNAVAILABLE && ex.field.equals("distance")
                && ex.reason.equals("jump at z"), ex.toString());
        }
        // Scenario: Verify shared type guardrails
        ReplayTest.require(System.nanoTime() - t0 < 60_000_000_000L, "slow");
        System.out.println("UncertainTypesTest ok");
    }
}
