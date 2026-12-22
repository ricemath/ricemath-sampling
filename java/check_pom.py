"""Validate Maven metadata offline, using only the Python standard library."""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def check_licenses(root, ns):
    """Require both project licenses and their URLs."""
    licenses = root.findall("m:licenses/m:license", ns)
    if {item.findtext("m:name", "", ns) for item in licenses} != {"MIT", "Apache-2.0"}:
        raise ValueError("both MIT and Apache-2.0 licenses are required")
    if any(not item.findtext("m:url", "", ns) for item in licenses):
        raise ValueError("license URL missing")


def validate(path):
    """Reject incomplete metadata or a version different from the Rust package."""
    root = ET.parse(path).getroot()
    ns = {"m": "http://maven.apache.org/POM/4.0.0"}

    def value(name):
        return root.findtext("/".join("m:" + part for part in name.split("/")), "", ns).strip()

    match = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(), re.MULTILINE)
    if match is None:
        raise ValueError("Cargo.toml package version missing")
    version = match[1]
    expected = {"modelVersion": "4.0.0", "groupId": "com.ricemath", "artifactId": "ricemath-sampling",
                "version": version, "url": "https://ricemath.com", "properties/maven.compiler.release": "22"}
    for name, want in expected.items():
        if value(name) != want:
            raise ValueError(f"{name} must be {want}")
    for name in ("name", "description", "developers/developer/name", "developers/developer/url",
                 "scm/connection", "scm/developerConnection", "scm/url"):
        if not value(name):
            raise ValueError(f"missing {name}")
    check_licenses(root, ns)
    if root.findall(".//m:dependency", ns):
        raise ValueError("Java package must have no dependency")
    for artifact in ("maven-source-plugin", "maven-javadoc-plugin"):
        if not any(item.text == artifact for item in root.findall(".//m:artifactId", ns)):
            raise ValueError(f"missing {artifact}")
    print(f"Maven metadata OK: com.ricemath:ricemath-sampling:{version}")


if __name__ == "__main__":
    try:
        validate(sys.argv[1] if len(sys.argv) > 1 else "java/pom.xml")
    except (ET.ParseError, ValueError) as error:
        sys.exit(f"pom.xml: {error}")
