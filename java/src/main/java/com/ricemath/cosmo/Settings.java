package com.ricemath.cosmo;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

/** The settings record of the C library: values, {@code ricemath.yml} and {@code .env} text and the environment.
 * Java reads the file and the environment; the C parser reads the text. The order of the sources, last wins:
 * defaults, the file named by {@code RICEMATH_CONFIG}, the variables {@code RICEMATH_COSMO_*}, the program
 * ({@link #set}), the settings argument of a function. No folder is searched.
 * A config error is a {@link CosmoException} with {@link CosmoException#line()} and {@link CosmoException#key()}.
 * An object of this class is not safe for concurrent changes.
 */
public final class Settings {
    private static final String ENV_PREFIX = "RICEMATH_COSMO_";
    private static final List<String> SELECTS =
        List.of("parameters", "halo_reference", "concentration_relation", "multiplicity_function");
    private static final long INFO_BYTES = 640;
    private static volatile List<String> keyCache;

    private final MemorySegment block;
    private final Map<String, String> source = new TreeMap<>();

    /** The documentation and the value of one key.
     * @param key the name of the key
     * @param value a number, or the name of a set for a choice
     * @param stdDev the standard deviation, or NaN when the key has none
     * @param unit the unit text
     * @param citation the source of the default
     * @param locator the place in the source
     * @param origin where the value came from: default, program, env, or file:path
     */
    public record Description(String key, Object value, double stdDev, String unit, String citation,
                              String locator, String origin) { }

    private Settings() {
        long size = size("size");
        long align = size("align");
        block = Arena.ofAuto().allocate(size, align);
        try (Arena arena = Arena.ofConfined()) {
            run(arena, "default", null, new MemoryLayout[0]);
        }
    }

    private static long size(String what) {
        var handle = NativeLibrary.handle("settings_" + what,
            java.lang.foreign.FunctionDescriptor.of(JAVA_LONG));
        return (long) NativeLibrary.invoke(handle);
    }

    /** Makes the default settings, each value with its cited source.
     * @return new settings
     */
    public static Settings defaults() {
        return new Settings();
    }

    /** Copies the settings.
     * @return an independent copy with the same values and sources
     */
    public Settings copy() {
        Settings copy = new Settings();
        copy.block.copyFrom(block);
        copy.source.putAll(source);
        return copy;
    }

    /** Reads one {@code .yml} file, or a {@code .env} file when the name ends with {@code .env}.
     * @param path the file
     * @return new settings: defaults, then the file
     * @throws CosmoException if the text is not accepted
     * @throws UncheckedIOException if the file cannot be read
     */
    public static Settings fromFile(Path path) {
        Settings settings = new Settings();
        settings.read(path);
        return settings;
    }

    /** Reads the defaults, the file named by {@code RICEMATH_CONFIG}, then the variables {@code RICEMATH_COSMO_*} of the process.
     * @return new settings
     * @throws CosmoException if a file or a variable is not accepted
     */
    public static Settings fromEnvironment() {
        return fromEnvironment(System.getenv());
    }

    /** Reads the defaults, the file named by {@code RICEMATH_CONFIG}, then the variables {@code RICEMATH_COSMO_*} of a map.
     * @param environment the variables
     * @return new settings
     * @throws CosmoException if a file or a variable is not accepted
     */
    public static Settings fromEnvironment(Map<String, String> environment) {
        Settings settings = new Settings();
        String path = environment.get("RICEMATH_CONFIG");
        if (path != null && !path.isEmpty()) settings.read(Path.of(path));
        for (var entry : new TreeMap<>(environment).entrySet()) {
            String name = entry.getKey();
            if (name.startsWith(ENV_PREFIX) && !name.equals("RICEMATH_COSMO_LIB")) {
                settings.applyEnvVar(name, entry.getValue(), "env");
            }
        }
        return settings;
    }

    private void read(Path path) {
        String text;
        try { text = Files.readString(path, StandardCharsets.UTF_8); }
        catch (IOException ex) { throw new UncheckedIOException(ex); }
        String name = path.getFileName().toString();
        String label = "file:" + path;
        if (name.endsWith(".env") || name.startsWith(".env")) applyEnvText(text, label);
        else applyYaml(text, label);
    }

    MemorySegment block() {
        return block;
    }

    private void run(Arena arena, String name, String text, MemoryLayout[] middle, Object... arguments) {
        var layouts = new MemoryLayout[middle.length + 2];
        layouts[0] = ADDRESS;
        System.arraycopy(middle, 0, layouts, 1, middle.length);
        layouts[layouts.length - 1] = ADDRESS;
        var handle = NativeLibrary.handle("settings_" + name,
            java.lang.foreign.FunctionDescriptor.of(JAVA_INT, layouts));
        MemorySegment detail = arena.allocate(208, 8);
        var all = new Object[layouts.length];
        all[0] = block;
        System.arraycopy(arguments, 0, all, 1, arguments.length);
        all[all.length - 1] = detail;
        int code = (int) NativeLibrary.invoke(handle, all);
        if (code != 0) throw new CosmoException(code, detail, text);
    }

    private static List<String> keys() {
        List<String> found = keyCache;
        if (found == null) {
            found = new ArrayList<>();
            Settings probe = new Settings();
            long count = size("info_count");
            for (long i = 0; i < count; i++) found.add(probe.info(i)[0]);
            keyCache = found;
        }
        return found;
    }

    private String[] info(long index) {
        var handle = NativeLibrary.handle("settings_info", java.lang.foreign.FunctionDescriptor.of(
            JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment record = arena.allocate(INFO_BYTES, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) NativeLibrary.invoke(handle, index, record, detail);
            if (code != 0) throw new CosmoException(code, detail);
            return new String[] {record.getString(36), record.getString(84), record.getString(180),
                record.getString(340), Double.toString(record.get(JAVA_DOUBLE, 8))};
        }
    }

    private double tryGet(String key) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            run(arena, "get", null, new MemoryLayout[] {ADDRESS, ADDRESS}, arena.allocateFrom(key), out);
            return out.get(JAVA_DOUBLE, 0);
        } catch (CosmoException ex) {
            return Double.NaN;
        }
    }

    private Map<String, Object> selects() {
        String text = yaml();
        Map<String, Object> found = new LinkedHashMap<>();
        Matcher m = Pattern.compile("^ {2}halo_reference: (\\S+)", Pattern.MULTILINE).matcher(text);
        if (m.find()) found.put("halo_reference", m.group(1));
        for (String block : List.of("parameters", "concentration_relation", "multiplicity_function")) {
            m = Pattern.compile("^ {2}" + block + ":[^\\n]*\\n {4}set: (\\S+)", Pattern.MULTILINE).matcher(text);
            if (m.find()) found.put(block, m.group(1));
        }
        return found;
    }

    private Map<String, Object> snapshot() {
        Map<String, Object> snap = new LinkedHashMap<>(selects());
        for (String key : keys()) {
            if (SELECTS.contains(key)) continue;
            for (String suffix : new String[] {"", "_sd"}) {
                double value = tryGet(key + suffix);
                if (!Double.isNaN(value)) snap.put(key + suffix, value);
            }
        }
        return snap;
    }

    private void mark(Map<String, Object> before, String label) {
        for (var entry : snapshot().entrySet()) {
            if (!entry.getValue().equals(before.get(entry.getKey()))) source.put(entry.getKey(), label);
        }
    }

    /** Reads the value of one key.
     * @param key a key such as {@code parameters.h0} or {@code w0}; add {@code _sd} for the standard deviation
     * @return the value
     * @throws CosmoException if the key is not known, or names a choice (use {@link #getNamed})
     */
    public double get(String key) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            run(arena, "get", null, new MemoryLayout[] {ADDRESS, ADDRESS}, arena.allocateFrom(key), out);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Reads the name of the set or the choice of one key.
     * @param key one of {@code parameters}, {@code halo_reference}, {@code concentration_relation}, {@code multiplicity_function}
     * @return the name
     * @throws CosmoException if the key is not a choice
     */
    public String getNamed(String key) {
        Object value = selects().get(key);
        if (value == null) throw new IllegalArgumentException("not a choice: " + key);
        return (String) value;
    }

    /** Sets the value of a key.
     * @param key the key
     * @param value the new value
     * @throws CosmoException if the key is not known or the value is not accepted
     */
    public void set(String key, double value) {
        var before = snapshot();
        try (Arena arena = Arena.ofConfined()) {
            run(arena, "set", null, new MemoryLayout[] {ADDRESS, JAVA_DOUBLE}, arena.allocateFrom(key), value);
        }
        mark(before, "program");
    }

    /** Sets the value of a key and its standard deviation.
     * @param key the key
     * @param value the new value
     * @param stdDev the standard deviation
     * @throws CosmoException if the key is not known or a value is not accepted
     */
    public void set(String key, double value, double stdDev) {
        var before = snapshot();
        try (Arena arena = Arena.ofConfined()) {
            run(arena, "set_with_sd", null, new MemoryLayout[] {ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE},
                arena.allocateFrom(key), value, stdDev);
        }
        mark(before, "program");
    }

    /** Sets a set or a choice by its name.
     * @param key the key, for example {@code parameters}
     * @param name the name of the set
     * @throws CosmoException if the key or the name is not known
     */
    public void setNamed(String key, String name) {
        var before = snapshot();
        try (Arena arena = Arena.ofConfined()) {
            run(arena, "set_named", null, new MemoryLayout[] {ADDRESS, ADDRESS},
                arena.allocateFrom(key), arena.allocateFrom(name));
        }
        mark(before, "program");
    }

    private int apply(String function, String text, String label) {
        var before = snapshot();
        int applied;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment count = arena.allocate(8, 8);
            run(arena, function, text, new MemoryLayout[] {ADDRESS, ADDRESS}, arena.allocateFrom(text), count);
            applied = (int) count.get(JAVA_LONG, 0);
        }
        mark(before, label);
        return applied;
    }

    /** Applies the text of a {@code .yml} file. A text with an error changes nothing.
     * @param text the text
     * @return the number of lines applied
     * @throws CosmoException with the line and the key when the text is not accepted
     */
    public int applyYaml(String text) {
        return apply("apply_yaml", text, "program");
    }

    /** Applies the text of a {@code .yml} file and names the source of the values.
     * @param text the text
     * @param label the source shown by {@link #describe}
     * @return the number of lines applied
     * @throws CosmoException with the line and the key when the text is not accepted
     */
    public int applyYaml(String text, String label) {
        return apply("apply_yaml", text, label);
    }

    /** Applies the text of a {@code .env} file. Lines without the prefix {@code RICEMATH_COSMO_} are not used.
     * @param text the text
     * @return the number of lines applied
     * @throws CosmoException with the line and the key when the text is not accepted
     */
    public int applyEnvText(String text) {
        return apply("apply_env_text", text, "program");
    }

    /** Applies the text of a {@code .env} file and names the source of the values.
     * @param text the text
     * @param label the source shown by {@link #describe}
     * @return the number of lines applied
     * @throws CosmoException with the line and the key when the text is not accepted
     */
    public int applyEnvText(String text, String label) {
        return apply("apply_env_text", text, label);
    }

    /** Applies one variable.
     * @param name the variable name
     * @param value the text of the value
     * @return false when the name has not the prefix {@code RICEMATH_COSMO_}
     * @throws CosmoException if the name or the value is not accepted
     */
    public boolean applyEnvVar(String name, String value) {
        return applyEnvVar(name, value, "env");
    }

    private boolean applyEnvVar(String name, String value, String label) {
        var before = snapshot();
        boolean used;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment flag = arena.allocate(4, 4);
            run(arena, "apply_env_var", null, new MemoryLayout[] {ADDRESS, ADDRESS, ADDRESS},
                arena.allocateFrom(name), arena.allocateFrom(value), flag);
            used = flag.get(JAVA_INT, 0) != 0;
        }
        mark(before, label);
        return used;
    }

    /** Writes the settings as {@code .yml} text that {@link #applyYaml} reads back.
     * @return the text
     */
    public String yaml() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buffer = arena.allocate(16384, 1);
            MemorySegment needed = arena.allocate(8, 8);
            run(arena, "yaml", null, new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS}, buffer, 16384L, needed);
            return buffer.getString(0);
        }
    }

    /** Gives the 64-bit fingerprint of the settings.
     * @return the fingerprint as the bits of a long
     */
    public long fingerprint() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            run(arena, "fingerprint", null, new MemoryLayout[] {ADDRESS}, out);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Builds the model parameters of the flat model of the settings.
     * @return the parameters, for use with the model functions of {@link Cosmo}
     * @throws CosmoException if the settings are not accepted
     */
    public Params cosmology() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(64, 8);
            run(arena, "cosmology", null, new MemoryLayout[] {ADDRESS}, out);
            return new Params(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16),
                out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40),
                out.get(JAVA_DOUBLE, 48), out.get(JAVA_INT, 56), out.get(JAVA_INT, 60));
        }
    }

    /** Checks that each number is inside the range of its key.
     * @throws CosmoException if a number is outside its range
     */
    public void validate() {
        try (Arena arena = Arena.ofConfined()) {
            run(arena, "validate", null, new MemoryLayout[0]);
        }
    }

    /** Gives, for each key, the value, the standard deviation, the unit, the citation, the locator and the source.
     * @return the descriptions in key order
     */
    public Map<String, Description> describe() {
        Map<String, Description> out = new LinkedHashMap<>();
        var choices = selects();
        List<String> all = keys();
        for (int i = 0; i < all.size(); i++) {
            String key = all.get(i);
            if (key.endsWith("_sd")) continue;
            String[] info = info(i);
            boolean choice = SELECTS.contains(key);
            Object value = choice ? choices.get(key) : (Object) tryGet(key);
            double sd = choice ? Double.NaN : tryGet(key + "_sd");
            String origin = source.getOrDefault(key, source.getOrDefault(key + "_sd", "default"));
            out.put(key, new Description(key, value, sd, info[1], info[2], info[3], origin));
        }
        return out;
    }

    /** Calls the function with this settings object; used by the settings forms of {@link Cosmo}.
     * @param name the function name in the C library, without the prefix
     * @param values the numbers
     * @return the result
     */
    double call(String name, double... values) {
        var layouts = new MemoryLayout[values.length + 1];
        for (int i = 0; i < values.length; i++) layouts[i] = JAVA_DOUBLE;
        layouts[values.length] = ADDRESS;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            var arguments = new Object[values.length + 1];
            for (int i = 0; i < values.length; i++) arguments[i] = values[i];
            arguments[values.length] = out;
            run(arena, name, null, layouts, arguments);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    @Override
    public String toString() {
        return "Settings(fingerprint=" + Long.toHexString(fingerprint()) + ")";
    }
}
