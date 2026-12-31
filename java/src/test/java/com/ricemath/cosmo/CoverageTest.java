package com.ricemath.cosmo;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;

/** Checks every C declaration against the public Java surface. */
public final class CoverageTest {
    private CoverageTest() { }
    static String camel(String name) {
        var words = name.split("_");
        var result = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            result.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return result.toString();
    }
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_cosmo.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var numberForms = new java.util.HashSet<String>();
        for (String line : Files.readAllLines(Path.of("java/not-in-this-package.tsv"))) {
            if (!line.isBlank()) numberForms.add(line.split("\t")[0]);
        }
        var declarations = Pattern.compile("(?:int32_t\\s+|const char \\*\\s*)(rm_cosmo_\\w+)\\(([^;]+)\\);").matcher(header);
        int count = 0;
        while (declarations.find()) {
            String c = declarations.group(1);
            if (numberForms.remove(c)) { count++; continue; }
            boolean single = c.endsWith("_f32");
            String base = c.substring(9).replaceFirst("_f32$", "");
            String name = camel(base);
            int arity = declarations.group(2).equals("void") ? 0
                : (int) declarations.group(2).chars().filter(ch -> ch == ',').count() + 1;
            boolean keyed = declarations.group(2).startsWith("const char *key");
            boolean computing = declarations.group(2).contains("params");
            boolean plain = !computing && declarations.group(2).contains("*out");
            int parameters = computing || plain ? arity - 2 : arity;
            if (keyed) { computing = false; plain = false; parameters = arity - 2; }
            boolean found = false;
            if (c.startsWith("rm_cosmo_settings_")) {
                // The settings calls are covered by the class Settings and the settings forms of Cosmo.
                if (!page.contains("`" + c + "`")) throw new AssertionError("Not documented: " + c);
                count++;
                continue;
            }
            if (c.startsWith("rm_cosmo_set_")) {
                String setName = camel(c.equals("rm_cosmo_set_values_of") ? "set_values_of" : base);
                for (Method method : Cosmo.class.getMethods()) found |= method.getName().equals(setName);
                if (!found) throw new AssertionError("Missing set method: " + c);
                if (!page.contains("`" + c + "`")) throw new AssertionError("Not documented: " + c);
                count++;
                continue;
            }
            for (Method method : Cosmo.class.getMethods()) {
                if (!method.getName().equals(name) || method.getParameterCount() != parameters) continue;
                if (java.util.Arrays.asList(method.getParameterTypes()).contains(Measured.class)) continue;
                if (computing && method.getParameterTypes()[0] != (single ? ParamsF32.class : Params.class)) continue;
                if (keyed) {
                    Class<?> scalar = single ? float.class : double.class;
                    if (method.getParameterTypes()[0] != String.class || method.getParameterTypes()[1] != scalar) continue;
                    for (int i = 1; i < parameters; i++) {
                        if (method.getParameterTypes()[i] != scalar) throw new AssertionError("Wrong scalar precision: " + c);
                    }
                    if (method.getReturnType() != scalar) throw new AssertionError("Wrong return type: " + c);
                }
                if (plain) {
                    Class<?> scalar = single ? float.class : double.class;
                    if (method.getParameterTypes()[0] != scalar) continue;
                    for (Class<?> type : method.getParameterTypes()) {
                        if (type != scalar) throw new AssertionError("Wrong scalar precision: " + c);
                    }
                    if (method.getReturnType() != scalar) throw new AssertionError("Wrong return type: " + c);
                }
                if (computing) {
                    Class<?> scalar = single ? float.class : double.class;
                    for (int i = 1; i < parameters; i++) {
                        if (method.getParameterTypes()[i] != scalar) throw new AssertionError("Wrong scalar precision: " + c);
                    }
                    Class<?> result = base.equals("model") ? (single ? ModelValuesF32.class : ModelValues.class) : scalar;
                    if (method.getReturnType() != result) throw new AssertionError("Wrong return type: " + c);
                }
                found = true;
            }
            if (!found && !page.contains("Unsupported: `" + c + "` — ")) {
                throw new AssertionError("Missing method or reason: " + c);
            }
            if (!page.contains("`" + c + "`")) throw new AssertionError("Not documented: " + c);
            count++;
        }
        if (!numberForms.isEmpty()) throw new AssertionError("Unknown number forms: " + numberForms);
        if (count == 0) throw new AssertionError("No C declarations found");
        System.out.println("CoverageTest: " + count + " C functions covered and documented");
    }
}
