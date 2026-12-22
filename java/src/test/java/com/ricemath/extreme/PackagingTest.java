package com.ricemath.extreme;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;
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
        check(workflow.contains("workflow_dispatch:") && workflow.contains("tags: ['v*']"), "triggers");
        for (String line : workflow.lines().toList()) {
            if (line.stripLeading().startsWith("- uses:")) {
                check(line.matches("\\s*- uses: [^ @]+@[0-9a-f]{40} # .+"), line);
                check(!line.contains("/.github/workflows/") && !line.contains("uses: ricemath/"), line);
            }
        }
        String cWorkflow = Files.readString(Path.of(".github/workflows/c-release.yml"));
        var targets = Pattern.compile("- target: ([^\\s]+)\\s+os: ([^\\s]+)").matcher(cWorkflow);
        int count = 0;
        while (targets.find()) {
            check(workflow.contains("- target: " + targets.group(1) + "\n            os: "
                    + targets.group(2)), "missing runner " + targets.group(1));
            count++;
        }
        check(count == 5, "C platform matrix changed; review Java packaging");
        System.out.println("Java POM and Maven workflow: PASS");
    }
}
