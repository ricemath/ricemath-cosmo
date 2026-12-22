package com.ricemath.cosmo;

import java.util.ArrayList;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;

/** Error recovery, argument order, precision and four-thread isolation. */
public final class BehaviorTest {
    private BehaviorTest() { }
    static void errors() {
        try {
            Cosmo.comovingDistance(Params.flat(70, 0.3), -1.0);
            throw new AssertionError("Expected rejected redshift");
        } catch (CosmoException ex) {
            ReplayTest.require(ex.kind == CosmoException.Kind.INVALID_INPUT && ex.field.equals("z")
                && ex.argumentPosition == 1 && !ex.reason.isBlank() && ex.getMessage().contains("INVALID_INPUT")
                && ex.code != 0, "Lost error detail");
        }
        try {
            Cosmo.model(Params.flat(0, 0.3));
            throw new AssertionError("Expected rejected h0");
        } catch (CosmoException ex) {
            ReplayTest.require(ex.field.equals("h0") && ex.argumentPosition == 0, "Lost constructor field");
        }
        ReplayTest.require(Cosmo.eFunction(Params.flat(70, 0.3), 0.0) == 1, "Error poisoned later call");
    }
    static void extended() {
        var p = Params.flat(70, 0.3);
        var f = ParamsF32.flat(70, 0.3f);
        ReplayTest.require(Cosmo.growthFactor(p, 0.0) == 1 && Cosmo.growthFactor(f, 0f) == 1,
            "Growth normalization");
        ReplayTest.require(Cosmo.growthRate(p, 1.0) > 0 && Cosmo.growthRate(f, 1f) > 0, "Growth rate");
        ReplayTest.close(Cosmo.comovingVolumeBetween(p, 0.0, 1.0), Cosmo.comovingVolume(p, 1.0),
            1e-4, "volume between");
        ReplayTest.close(Cosmo.comovingVolumeBetween(f, 0f, 1f), Cosmo.comovingVolume(f, 1f),
            1e5, "float volume between");
        var radiation = new Params(67.5, 0.31, 0, 2.725, 3.046, -1, 0, 0, 0);
        var radiationF = new ParamsF32(67.5f, 0.31f, 0, 2.725f, 3.046f, -1, 0, 0, 0);
        ReplayTest.require(Cosmo.particleHorizon(radiation, 1100.0) > 0
            && Cosmo.particleHorizon(radiationF, 1100f) > 0, "Particle horizon");
        ReplayTest.require(Cosmo.soundHorizon(radiation, 0.05, 1100.0) > 0
            && Cosmo.soundHorizon(radiationF, 0.05f, 1100f) > 0, "Sound horizon argument order");
        ReplayTest.require(Cosmo.errorKind(513) == CosmoException.Kind.INVALID_INPUT
            && Cosmo.errorKindName(513).equals("invalid_input")
            && Cosmo.statusName(0).equals("ok") && !Cosmo.version().isBlank(), "Metadata");
    }
    public static void main(String[] args) throws Exception {
        errors();
        extended();
        double expected = Cosmo.luminosityDistance(Params.flat(70, 0.3), 1.0);
        try (var threads = Executors.newFixedThreadPool(4)) {
            var jobs = new ArrayList<Callable<Void>>();
            for (int t = 0; t < 4; t++) {
                jobs.add(() -> {
                    for (int i = 0; i < 100; i++) {
                        errors();
                        ReplayTest.require(Double.doubleToLongBits(Cosmo.luminosityDistance(Params.flat(70, 0.3), 1.0))
                            == Double.doubleToLongBits(expected), "Thread result changed");
                    }
                    return null;
                });
            }
            for (var result : threads.invokeAll(jobs)) result.get();
        }
        System.out.println("BehaviorTest: errors, recovery, extended functions and 4 threads passed");
    }
}
