"""Validate Maven metadata offline, using only the Python standard library."""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from types import SimpleNamespace


def _reject_doctype(_name: str, _pubid: str | None, _system: str | None) -> None:
    """Reject DTDs before the parser can expand their entity declarations."""
    message = "document type declarations are not allowed in Maven metadata"
    raise ET.ParseError(message)


class _MetadataParser(ET.XMLParser):
    """Parse metadata with a target that rejects DTDs and entity declarations."""

    def __init__(self) -> None:
        tree = ET.TreeBuilder()
        super().__init__(target=SimpleNamespace(
            start=tree.start, end=tree.end, data=tree.data, close=tree.close,
            doctype=_reject_doctype,
        ))


def _metadata_root(path: str | Path) -> ET.Element:
    """Read local metadata without loading external resources or accepting DTDs."""
    parser = _MetadataParser()
    with Path(path).open("rb") as source:
        while chunk := source.read(65536):
            parser.feed(chunk)
    return parser.close()


def check_licenses(root: ET.Element, ns: dict[str, str]) -> None:
    """Require both project licenses and their URLs."""
    licenses = root.findall("m:licenses/m:license", ns)
    if {item.findtext("m:name", "", ns) for item in licenses} != {"MIT", "Apache-2.0"}:
        message = "both MIT and Apache-2.0 licenses are required"
        raise ValueError(message)
    if any(not item.findtext("m:url", "", ns) for item in licenses):
        message = "license URL missing"
        raise ValueError(message)


def validate(path: str | Path) -> None:
    """Reject incomplete metadata or a version different from the Rust package."""
    root = _metadata_root(path)
    ns = {"m": "http://maven.apache.org/POM/4.0.0"}

    def value(name: str) -> str:
        return root.findtext("/".join("m:" + part for part in name.split("/")), "", ns).strip()

    match = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(), re.MULTILINE)
    if match is None:
        message = "Cargo.toml package version missing"
        raise ValueError(message)
    version = match[1]
    expected = {
        "modelVersion": "4.0.0",
        "groupId": "com.ricemath",
        "artifactId": "ricemath-sampling",
        "version": version,
        "url": "https://ricemath.com",
        "properties/maven.compiler.release": "22",
    }
    for name, want in expected.items():
        if value(name) != want:
            message = f"{name} must be {want}"
            raise ValueError(message)
    for name in ("name", "description", "developers/developer/name", "developers/developer/url",
                 "scm/connection", "scm/developerConnection", "scm/url"):
        if not value(name):
            message = f"missing {name}"
            raise ValueError(message)
    check_licenses(root, ns)
    if root.findall(".//m:dependency", ns):
        message = "Java package must have no dependency"
        raise ValueError(message)
    for artifact in ("maven-source-plugin", "maven-javadoc-plugin"):
        if not any(item.text == artifact for item in root.findall(".//m:artifactId", ns)):
            message = f"missing {artifact}"
            raise ValueError(message)
    print(f"Maven metadata OK: com.ricemath:ricemath-sampling:{version}")


if __name__ == "__main__":
    try:
        validate(sys.argv[1] if len(sys.argv) > 1 else "java/pom.xml")
    except (ET.ParseError, ValueError) as error:
        sys.exit(f"pom.xml: {error}")
