package com.ricemath.cosmo;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Tests loader order in fresh JVMs so no library state is shared between cases. */
public final class LoaderTest {
    private LoaderTest() { }
    private static void probe(String property, String environment, String libraryPath, String extraJar,
                              boolean success) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("-XX:-UsePerfData");
        command.add("--enable-native-access=ALL-UNNAMED");
        command.add("-Djava.library.path=" + libraryPath);
        if (property != null) command.add("-Dricemath.cosmo.lib=" + property);
        command.add("-cp");
        command.add(System.getProperty("java.class.path") + (extraJar == null ? "" : java.io.File.pathSeparator + extraJar));
        command.add(LoaderTest.class.getName());
        command.add("child");
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_COSMO_LIB");
        if (environment != null) builder.environment().put("RICEMATH_COSMO_LIB", environment);
        Process child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("Loader probe timed out");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (success) ReplayTest.require(child.exitValue() == 0 && output.contains("loaded "), output);
        else ReplayTest.require(child.exitValue() != 0 && output.contains("ricemath.cosmo.lib")
            && output.contains(System.mapLibraryName("ricemath_cosmo_capi")), output);
    }
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            System.out.println("loaded " + Cosmo.version());
            return;
        }
        // Checked first, before any probe or call that could load the native library in this process.
        try {
            NativeLibrary.platform("Plan9", "mips");
            throw new AssertionError("unknown platform accepted");
        } catch (UnsatisfiedLinkError expected) {
            ReplayTest.require(expected.getMessage().contains("Plan9-mips")
                && expected.getMessage().contains("ricemath.cosmo.lib"), expected.getMessage());
        }
        Path library = Path.of(System.getProperty("ricemath.cosmo.lib")).toAbsolutePath();
        Path temporary = Files.createTempDirectory("cosmo-java-loader-");
        Path jar = temporary.resolve("native.jar");
        try {
            String absent = temporary.resolve("absent").toString();
            probe(library.toString(), absent, absent, null, true);
            probe(absent, library.toString(), absent, null, true);
            probe(null, null, library.getParent().toString(), null, true);
            probe(absent, absent, absent, null, false);
            try (var archive = new JarOutputStream(Files.newOutputStream(jar))) {
                archive.putNextEntry(new JarEntry("native/" + NativeLibrary.platform(System.getProperty("os.name"),
                    System.getProperty("os.arch")) + "/" + System.mapLibraryName("ricemath_cosmo_capi")));
                Files.copy(library, archive);
                archive.closeEntry();
            }
            probe(absent, absent, absent, jar.toString(), true);
            ReplayTest.require(NativeLibrary.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos name");
            System.out.println("LoaderTest: property, environment, packed jar, system path and failure message passed");
        } finally {
            Files.deleteIfExists(jar);
            Files.deleteIfExists(temporary);
        }
    }
}
