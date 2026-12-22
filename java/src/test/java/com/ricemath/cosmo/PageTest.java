package com.ricemath.cosmo;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Compiles and runs the user-page example and compares its actual output. */
public final class PageTest {
    private PageTest() { }
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var source = Pattern.compile("```java\n(.*?)```", Pattern.DOTALL).matcher(page);
        var output = Pattern.compile("Output:\n\n```text\n(.*?)```", Pattern.DOTALL).matcher(page);
        ReplayTest.require(source.find() && output.find(), "Missing complete example and output");
        Path directory = Files.createTempDirectory("cosmo-java-example-");
        try {
            Path file = directory.resolve("Example.java");
            Files.writeString(file, source.group(1));
            int code = javax.tools.ToolProvider.getSystemJavaCompiler().run(null, null, null,
                "--release", "22", "-Xlint:all", "-Werror", "-cp", System.getProperty("java.class.path"),
                "-d", directory.toString(), file.toString());
            ReplayTest.require(code == 0, "User example did not compile");
            var process = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED", "-Dricemath.cosmo.lib=" + System.getProperty("ricemath.cosmo.lib"),
                "-cp", System.getProperty("java.class.path") + java.io.File.pathSeparator + directory,
                "Example").redirectErrorStream(true).start();
            if (!process.waitFor(10, TimeUnit.SECONDS)) {
                process.destroyForcibly();
                throw new AssertionError("Example timed out");
            }
            String actual = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
            ReplayTest.require(process.exitValue() == 0 && actual.equals(output.group(1)), actual);
            ReplayTest.require(page.contains("## Install") && page.contains("## Release notes")
                && page.contains("<!-- user-page -->") && page.contains("error.kind"), "Incomplete page");
        } finally {
            Files.deleteIfExists(directory.resolve("Example.java"));
            Files.deleteIfExists(directory.resolve("Example.class"));
            Files.deleteIfExists(directory);
        }
        System.out.println("PageTest: complete example compiled and output and error matched");
    }
}
