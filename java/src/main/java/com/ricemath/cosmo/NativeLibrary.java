package com.ricemath.cosmo;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

// Restricted FFM calls are confined here; runtime requires --enable-native-access=ALL-UNNAMED.
@SuppressWarnings("restricted")
final class NativeLibrary {
    private static final Linker LINKER = Linker.nativeLinker();
    // The library and handles live for the process; only call data uses a confined arena.
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private NativeLibrary() { }

    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_cosmo_capi");
        String property = System.getProperty("ricemath.cosmo.lib");
        String environment = System.getenv("RICEMATH_COSMO_LIB");
        var failures = new ArrayList<Throwable>();
        for (String candidate : new String[] {property, environment}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        }
        String platform = platform(System.getProperty("os.name"), System.getProperty("os.arch"));
        String resource = "/native/" + platform + "/" + file;
        try (var input = NativeLibrary.class.getResourceAsStream(resource)) {
            if (input != null) {
                Path folder = Files.createTempDirectory("ricemath-cosmo-");
                Path extracted = folder.resolve(file);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    try { Files.deleteIfExists(extracted); Files.deleteIfExists(folder); }
                    catch (IOException ignored) { /* loaded file may stay locked on Windows */ }
                }));
                Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        try {
            System.loadLibrary("ricemath_cosmo_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError ex) { failures.add(ex); }
        var error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + " (the jar holds no " + resource + ")"
            + "; set -Dricemath.cosmo.lib=/path/to/" + file
            + " or RICEMATH_COSMO_LIB, supply a packed native library, or set java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    /** Names the platform folder of the jar, such as linux-x86_64; fails for an unknown platform. */
    static String platform(String osName, String arch) {
        String name = osName.toLowerCase(java.util.Locale.ROOT);
        String os = name.startsWith("linux") ? "linux" : name.startsWith("mac") || name.startsWith("darwin") ? "macos"
            : name.startsWith("windows") ? "windows" : null;
        String cpu = switch (arch.toLowerCase(java.util.Locale.ROOT)) {
            case "amd64", "x86_64" -> "x86_64";
            case "aarch64", "arm64" -> "aarch64";
            default -> null;
        };
        if (os == null || cpu == null) {
            throw new UnsatisfiedLinkError("Platform " + osName + "-" + arch + " is not held by the jar"
                + " (it holds native/<linux|macos|windows>-<x86_64|aarch64>); set -Dricemath.cosmo.lib=/path/to/library");
        }
        return os + "-" + cpu;
    }

    private static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_cosmo_" + key).orElseThrow(() -> new UnsatisfiedLinkError(key)), descriptor));
    }

    private static Object invoke(MethodHandle method, Object... arguments) {
        try { return method.invokeWithArguments(arguments); }
        catch (RuntimeException | Error ex) { throw ex; }
        catch (Throwable ex) { throw new AssertionError("Native invocation failed", ex); }
    }

    static int integer(String name, int value) {
        return (int) invoke(handle(name, FunctionDescriptor.of(JAVA_INT, JAVA_INT)), value);
    }

    static String text(String name, Object... arguments) {
        MemoryLayout[] layouts = arguments.length == 0 ? new MemoryLayout[0] : new MemoryLayout[] {JAVA_INT};
        MemorySegment pointer = (MemorySegment) invoke(handle(name, FunctionDescriptor.of(ADDRESS, layouts)), arguments);
        return pointer.reinterpret(4096).getString(0);
    }

    static Number plain(String name, boolean single, Number... values) {
        var scalar = single ? JAVA_FLOAT : JAVA_DOUBLE;
        var layouts = new MemoryLayout[values.length + 2];
        for (int i = 0; i < values.length; i++) layouts[i] = scalar;
        layouts[values.length] = ADDRESS;
        layouts[values.length + 1] = ADDRESS;
        MethodHandle method = handle(name, FunctionDescriptor.of(JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment output = arena.allocate(scalar.byteSize(), single ? 4 : 8);
            MemorySegment detail = arena.allocate(208, 8);
            var arguments = new Object[layouts.length];
            System.arraycopy(values, 0, arguments, 0, values.length);
            arguments[values.length] = output;
            arguments[values.length + 1] = detail;
            int code = (int) invoke(method, arguments);
            if (code != 0) throw new CosmoException(code, detail);
            return single ? output.get(JAVA_FLOAT, 0) : output.get(JAVA_DOUBLE, 0);
        }
    }

    static Number keyed(String name, boolean single, String key, Number... values) {
        java.util.Objects.requireNonNull(key, "key");
        var scalar = single ? JAVA_FLOAT : JAVA_DOUBLE;
        var layouts = new MemoryLayout[values.length + 3];
        layouts[0] = ADDRESS;
        for (int i = 0; i < values.length; i++) layouts[i + 1] = scalar;
        layouts[values.length + 1] = ADDRESS;
        layouts[values.length + 2] = ADDRESS;
        MethodHandle method = handle(name, FunctionDescriptor.of(JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment output = arena.allocate(scalar.byteSize(), single ? 4 : 8);
            MemorySegment detail = arena.allocate(208, 8);
            var arguments = new Object[layouts.length];
            arguments[0] = arena.allocateFrom(key);
            System.arraycopy(values, 0, arguments, 1, values.length);
            arguments[values.length + 1] = output;
            arguments[values.length + 2] = detail;
            int code = (int) invoke(method, arguments);
            if (code != 0) throw new CosmoException(code, detail);
            return single ? output.get(JAVA_FLOAT, 0) : output.get(JAVA_DOUBLE, 0);
        }
    }

    static int setCount() {
        return (int) (long) invoke(handle("set_count", FunctionDescriptor.of(JAVA_LONG)));
    }

    static String setKey(int index) {
        MethodHandle method = handle("set_key", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buffer = arena.allocate(128, 1);
            int code = (int) invoke(method, (long) index, buffer, 128L);
            if (code != 0) throw new CosmoException(code, arena.allocate(208, 8));
            return buffer.getString(0);
        }
    }

    static double[] setValues(String key) {
        java.util.Objects.requireNonNull(key, "key");
        MethodHandle method = handle("set_values_of", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment output = arena.allocate(200, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) invoke(method, arena.allocateFrom(key), output, detail);
            if (code != 0) throw new CosmoException(code, detail);
            return output.toArray(JAVA_DOUBLE);
        }
    }

    static Params setParams(String key, boolean useRadiation) {
        java.util.Objects.requireNonNull(key, "key");
        MethodHandle method = handle("set_params", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment output = arena.allocate(64, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) invoke(method, arena.allocateFrom(key), useRadiation ? 1 : 0, output, detail);
            if (code != 0) throw new CosmoException(code, detail);
            return new Params(output.get(JAVA_DOUBLE, 0), output.get(JAVA_DOUBLE, 8), output.get(JAVA_DOUBLE, 16),
                output.get(JAVA_DOUBLE, 24), output.get(JAVA_DOUBLE, 32), output.get(JAVA_DOUBLE, 40),
                output.get(JAVA_DOUBLE, 48), output.get(JAVA_INT, 56), output.get(JAVA_INT, 60));
        }
    }

    private static final System.Logger LOG = System.getLogger("com.ricemath.cosmo");

    /** Calls a C function ending in _propagate; params is null for a function with no model.
     * The arrays are checked here, because the C function reads exactly n numbers from each. */
    static Uncertain propagate(String name, Params params, int count, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(value, "value");
        java.util.Objects.requireNonNull(stdDev, "stdDev");
        if (value.length != count || stdDev.length != count) {
            throw new IllegalArgumentException(name + " takes " + count + " values and " + count + " standard deviations");
        }
        if (corr != null && corr.length != count * count) {
            throw new IllegalArgumentException(name + " takes a correlation matrix of " + count * count + " numbers, row-major");
        }
        var layouts = new MemoryLayout[params == null ? 8 : 9];
        int at = 0;
        if (params != null) layouts[at++] = ADDRESS;
        for (int i = 0; i < 7; i++) layouts[at++] = ADDRESS;
        layouts[at] = ADDRESS;
        MethodHandle method = handle(name + "_propagate", FunctionDescriptor.of(JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            var arguments = new Object[layouts.length];
            at = 0;
            if (params != null) {
                MemorySegment input = arena.allocate(64, 8);
                double[] numbers = {params.h0(), params.om0(), params.ode0(), params.tCmb0(), params.nEff(), params.w0(), params.wa()};
                for (int i = 0; i < 7; i++) input.set(JAVA_DOUBLE, i * 8L, numbers[i]);
                input.set(JAVA_INT, 56, params.kind());
                input.set(JAVA_INT, 60, params.darkEnergy());
                arguments[at++] = input;
            }
            arguments[at++] = arena.allocateFrom(JAVA_DOUBLE, value);
            arguments[at++] = arena.allocateFrom(JAVA_DOUBLE, stdDev);
            arguments[at++] = corr == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, corr);
            MemorySegment outValue = arena.allocate(8, 8);
            MemorySegment outStd = arena.allocate(8, 8);
            MemorySegment outNote = arena.allocate(4, 4);
            MemorySegment outGrad = arena.allocate(8L * Math.max(count, 1), 8);
            MemorySegment detail = arena.allocate(208, 8);
            arguments[at++] = outValue;
            arguments[at++] = outStd;
            arguments[at++] = outNote;
            arguments[at++] = outGrad;
            arguments[at] = detail;
            int code = (int) invoke(method, arguments);
            if (code != 0) throw new CosmoException(code, detail);
            int note = outNote.get(JAVA_INT, 0);
            String text = note == 0 ? "" : text("note_text", note);
            if ((note & 255) == 2) return Uncertain.unavailable(name, text);
            double[] gradient = outGrad.toArray(JAVA_DOUBLE);
            if (gradient.length > count) gradient = java.util.Arrays.copyOf(gradient, count);
            var warnings = new ArrayList<String>();
            if ((note & 255) == 1) {
                int input = (note >>> 8) - 1;
                String warning = input >= 0 ? text + " (input " + input + ")" : text;
                warnings.add(warning);
                LOG.log(System.Logger.Level.WARNING, name + ": " + warning);
            }
            return Uncertain.available(outValue.get(JAVA_DOUBLE, 0), outStd.get(JAVA_DOUBLE, 0), gradient, warnings);
        }
    }

    static Number number(String name, Object params, boolean single, boolean model, Number... values) {
        return (Number) compute(name, params, single, model, values);
    }

    static Object compute(String name, Object params, boolean single, boolean model, Number... values) {
        java.util.Objects.requireNonNull(params, "params");
        var scalar = single ? JAVA_FLOAT : JAVA_DOUBLE;
        var layouts = new MemoryLayout[values.length + 3];
        layouts[0] = ADDRESS;
        for (int i = 0; i < values.length; i++) layouts[i + 1] = scalar;
        layouts[layouts.length - 2] = ADDRESS;
        layouts[layouts.length - 1] = ADDRESS;
        MethodHandle method = handle(name, FunctionDescriptor.of(JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment input = arena.allocate(single ? 36 : 64, single ? 4 : 8);
            double[] numbers;
            int kind;
            int energy;
            if (params instanceof Params p) {
                numbers = new double[] {p.h0(), p.om0(), p.ode0(), p.tCmb0(), p.nEff(), p.w0(), p.wa()};
                kind = p.kind(); energy = p.darkEnergy();
            } else if (params instanceof ParamsF32 p) {
                numbers = new double[] {p.h0(), p.om0(), p.ode0(), p.tCmb0(), p.nEff(), p.w0(), p.wa()};
                kind = p.kind(); energy = p.darkEnergy();
            } else { throw new IllegalArgumentException("Unknown parameter record"); }
            for (int i = 0; i < 7; i++) {
                if (single) input.set(JAVA_FLOAT, i * 4L, (float) numbers[i]);
                else input.set(JAVA_DOUBLE, i * 8L, numbers[i]);
            }
            input.set(JAVA_INT, single ? 28 : 56, kind);
            input.set(JAVA_INT, single ? 32 : 60, energy);
            MemorySegment output = arena.allocate(model ? (single ? 32 : 64) : scalar.byteSize(), single ? 4 : 8);
            MemorySegment detail = arena.allocate(208, 8);
            var arguments = new Object[layouts.length];
            arguments[0] = input;
            System.arraycopy(values, 0, arguments, 1, values.length);
            arguments[arguments.length - 2] = output;
            arguments[arguments.length - 1] = detail;
            int code = (int) invoke(method, arguments);
            if (code != 0) throw new CosmoException(code, detail);
            if (!model) {
                if (single) return output.get(JAVA_FLOAT, 0);
                return output.get(JAVA_DOUBLE, 0);
            }
            if (single) return new ModelValuesF32(output.get(JAVA_FLOAT, 0), output.get(JAVA_FLOAT, 4),
                output.get(JAVA_FLOAT, 8), output.get(JAVA_FLOAT, 12), output.get(JAVA_FLOAT, 16),
                output.get(JAVA_FLOAT, 20), output.get(JAVA_FLOAT, 24), output.get(JAVA_INT, 28) != 0);
            return new ModelValues(output.get(JAVA_DOUBLE, 0), output.get(JAVA_DOUBLE, 8),
                output.get(JAVA_DOUBLE, 16), output.get(JAVA_DOUBLE, 24), output.get(JAVA_DOUBLE, 32),
                output.get(JAVA_DOUBLE, 40), output.get(JAVA_DOUBLE, 48), output.get(JAVA_INT, 56) != 0);
        }
    }
}
