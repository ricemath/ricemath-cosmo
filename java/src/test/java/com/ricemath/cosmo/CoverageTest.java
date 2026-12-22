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
        var declarations = Pattern.compile("(?:int32_t\\s+|const char \\*\\s*)(rm_cosmo_\\w+)\\(([^;]+)\\);").matcher(header);
        int count = 0;
        while (declarations.find()) {
            String c = declarations.group(1);
            boolean single = c.endsWith("_f32");
            String base = c.substring(9).replaceFirst("_f32$", "");
            String name = camel(base);
            int arity = declarations.group(2).equals("void") ? 0
                : (int) declarations.group(2).chars().filter(ch -> ch == ',').count() + 1;
            boolean computing = declarations.group(2).contains("params");
            int parameters = computing ? arity - 2 : arity;
            boolean found = false;
            for (Method method : Cosmo.class.getMethods()) {
                if (!method.getName().equals(name) || method.getParameterCount() != parameters) continue;
                if (computing && method.getParameterTypes()[0] != (single ? ParamsF32.class : Params.class)) continue;
                found = true;
            }
            if (!found && !page.contains("Unsupported: `" + c + "` — ")) {
                throw new AssertionError("Missing method or reason: " + c);
            }
            if (!page.contains("`" + c + "`")) throw new AssertionError("Not documented: " + c);
            count++;
        }
        if (count == 0) throw new AssertionError("No C declarations found");
        System.out.println("CoverageTest: " + count + " C functions covered and documented");
    }
}
