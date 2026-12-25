package com.ricemath.extreme;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;
import java.util.List;
import java.util.concurrent.TimeUnit;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;

/** Offline metadata checks and a separate-process missing-platform probe. */
public final class PackagingTest {
    private PackagingTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String text(Element parent, String tag) {
        var entries = parent.getElementsByTagName(tag);
        check(entries.getLength() > 0, "Missing Maven field: " + tag);
        String value = entries.item(0).getTextContent().trim();
        check(!value.isEmpty(), "Empty Maven field: " + tag);
        return value;
    }

    /** Check metadata or probe an unsupported platform.
     * @param args use "missing" in a fresh VM for the loader probe
     * @throws Exception if metadata is invalid
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("loaded")) {
            check(!Extreme.version().isBlank(), "empty native version");
            String os = System.getProperty("os.name"), arch = System.getProperty("os.arch");
            try {
                for (String[] platform : new String[][] {
                        {"Linux", "amd64", "linux-x86_64"},
                        {"Linux", "aarch64", "linux-aarch64"},
                        {"Mac OS X", "x86_64", "macos-x86_64"},
                        {"Darwin", "arm64", "macos-aarch64"},
                        {"Windows 11", "amd64", "windows-x86_64"},
                        {"Windows 11", "arm64", "windows-aarch64"}}) {
                    System.setProperty("os.name", platform[0]);
                    System.setProperty("os.arch", platform[1]);
                    check(Native.platform().equals(platform[2]), "platform alias " + platform[2]);
                }
            } finally {
                System.setProperty("os.name", os);
                System.setProperty("os.arch", arch);
            }
            try (var directories = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                var entries = directories.toList();
                check(entries.size() == 1 && Files.isDirectory(entries.get(0)), "private extraction folder");
                try (var libraries = Files.list(entries.get(0))) {
                    check(libraries.count() == 1, "one extracted native library");
                }
            }
            return;
        }
        if (args.length > 0 && args[0].equals("cleanup")) {
            // Given a bundled library, when its VM exits, then its private extraction folder is removed.
            Path temporary = Files.createTempDirectory("ricemath-java-cleanup-");
            try {
                var builder = new ProcessBuilder(List.of(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + temporary.toAbsolutePath(),
                        "-cp", System.getProperty("java.class.path"), PackagingTest.class.getName(), "loaded"))
                        .inheritIO();
                for (String key : List.of("RICEMATH_EXTREME_LIB", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                        "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                    builder.environment().remove(key);
                }
                Process process = builder.start();
                boolean finished = process.waitFor(10, TimeUnit.SECONDS);
                if (!finished) process.destroyForcibly();
                check(finished && process.exitValue() == 0, "bundled loader child failed");
                try (var directories = Files.list(temporary)) {
                    check(directories.findAny().isEmpty(), "extracted library remains after VM shutdown");
                }
            } finally {
                Files.delete(temporary);
            }
            System.out.println("Java bundled-library extraction and cleanup: PASS");
            return;
        }
        if (args.length > 0 && args[0].equals("missing")) {
            System.setProperty("os.name", "Unavailable OS");
            System.setProperty("os.arch", "unavailable-cpu");
            try {
                Extreme.version();
                throw new AssertionError("Missing platform loaded a library");
            } catch (UnsatisfiedLinkError error) {
                check(error.getMessage().contains("unavailable-os-unavailable-cpu"), error.toString());
                check(error.getMessage().contains("ricemath.extreme.lib"), error.toString());
                System.out.println("Java missing-platform error: PASS");
            }
            return;
        }
        // Given a POM, when parsed without external entities, then Central metadata and versions match.
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Element pom = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile())
                .getDocumentElement();
        check(text(pom, "groupId").equals("com.ricemath"), "groupId");
        check(text(pom, "artifactId").equals("ricemath-extreme"), "artifactId");
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"")
                .matcher(Files.readString(Path.of("Cargo.toml")));
        check(version.find() && version.group(1).equals(text(pom, "version")), "version mismatch");
        for (String field : new String[] {"name", "description", "url", "developers", "scm"}) {
            text(pom, field);
        }
        String licenses = text(pom, "licenses");
        check(licenses.contains("MIT") && licenses.contains("Apache-2.0"), "license names");
        for (String field : new String[] {"connection", "developerConnection", "organization"}) {
            text(pom, field);
        }
        check(text(pom, "url").equals("https://ricemath.com"), "project URL");
        check(pom.getElementsByTagName("license").getLength() == 2, "two licenses required");
        check(pom.getElementsByTagName("dependency").getLength() == 0, "no dependencies");
        String xml = Files.readString(Path.of("java/pom.xml"));
        check(xml.contains("maven-source-plugin") && xml.contains("maven-javadoc-plugin"), "API jars");
        // Given the workflow, when inspected, then publication is tag-only and actions are pinned.
        String workflow = Files.readString(Path.of(".github/workflows/maven.yml"));
        check(workflow.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"),
                "tag-only publish");
        check(workflow.contains("environment: maven-central"), "protected environment");
        check(workflow.contains("needs: replay"), "publish waits for every native replay");
        check(workflow.contains("already on Maven Central; nothing to publish."), "idempotent publication");
        check(workflow.contains("publishing secret $variable is not set"), "missing-secret diagnostic");
        check(workflow.contains("workflow_dispatch:") && workflow.contains("tags: ['v*']"), "triggers");
        for (String line : workflow.lines().toList()) {
            if (line.stripLeading().startsWith("- uses:")) {
                check(line.matches("\\s*- uses: [^ @]+@[0-9a-f]{40} # .+"), line);
                check(!line.contains("/.github/workflows/") && !line.contains("uses: ricemath/"), line);
            }
        }
        String cWorkflow = Files.readString(Path.of(".github/workflows/c-release.yml"));
        var targets = Pattern.compile("- target: ([^\\s]+)\\s+os: ([^\\s]+)").matcher(cWorkflow);
        var distinct = new java.util.TreeSet<String>();
        int entries = 0;
        while (targets.find()) {
            entries++;
            distinct.add(targets.group(1));
            // maven.yml does not bundle Windows on ARM64.
            if (targets.group(1).equals("aarch64-pc-windows-msvc")) {
                continue;
            }
            check(workflow.contains("- target: " + targets.group(1) + "\n            os: "
                    + targets.group(2)), "missing runner " + targets.group(1));
        }
        check(entries == 10 && distinct.size() == 6, "C platform matrix changed; review Java packaging");
        System.out.println("Java POM and Maven workflow: PASS");
    }
}
