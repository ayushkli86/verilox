# SPDX-License-Identifier: Apache-2.0
"""Writes bindings/python/THIRD-PARTY-LICENSES: the crates linked into the
Python wheel, with the license files of those that do not offer Apache-2.0.

Usage: python3 scripts/third_party_licenses.py [--check]

With --check, fails when the file does not match the locked dependencies.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINDINGS = ROOT / "bindings/python"
OUTPUT = BINDINGS / "THIRD-PARTY-LICENSES"
LICENSE_FILES = ("LICEN", "COPYING", "UNLICENSE", "NOTICE", "COPYRIGHT")
RULE = "=" * 78


def linked_crates() -> list:
    """Third-party packages the library is linked with, on any platform."""
    command = ["cargo", "metadata", "--locked", "--format-version", "1"]
    out = subprocess.run(command, cwd=BINDINGS, check=True, capture_output=True)
    metadata = json.loads(out.stdout)
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    found = {}
    todo = [metadata["resolve"]["root"]]
    while todo:
        package = packages[todo.pop()]
        if package["id"] in found or any(
            "proc-macro" in t["kind"] for t in package["targets"]
        ):
            continue
        found[package["id"]] = package
        for dep in nodes[package["id"]]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    third_party = [p for p in found.values() if p["source"]]
    return sorted(third_party, key=lambda p: (p["name"], p["version"]))


def offers_apache(package: dict) -> bool:
    return "Apache-2.0" in re.split(r"\s+OR\s+|/", package["license"] or "")


def license_texts(package: dict) -> list:
    folder = Path(package["manifest_path"]).parent
    files = [f for f in folder.iterdir() if f.name.upper().startswith(LICENSE_FILES)]
    if not files:
        sys.exit(f"{package['name']} {package['version']} has no license file")
    return [(f.name, f.read_text(encoding="utf-8")) for f in sorted(files)]


def generate() -> str:
    crates = linked_crates()
    apache = sorted({p["name"] for p in crates if offers_apache(p)})
    out = [
        "The Python wheels of verilox contain compiled code of the Rust standard",
        "library and of the crates below.",
        "",
        "Used under the Apache License, Version 2.0, whose text is in LICENSE:",
        "",
        *(f"  {name}" for name in ["the Rust standard library", *apache]),
        "",
        "Used under the licenses that follow:",
        "",
    ]
    others = [p for p in crates if not offers_apache(p)]
    out += [f"  {p['name']} ({p['license']})" for p in others]
    text = "\n".join(out) + "\n"
    for package in others:
        for name, content in license_texts(package):
            text += f"\n{RULE}\n{package['name']}: {name}\n{RULE}\n\n{content}"
            text += "" if content.endswith("\n") else "\n"
    return text


def main() -> int:
    text = generate()
    if "--check" not in sys.argv[1:]:
        OUTPUT.write_text(text, encoding="utf-8", newline="\n")
        return 0
    if OUTPUT.is_file() and OUTPUT.read_text(encoding="utf-8") == text:
        print("the licenses of the crates in the wheel are up to date")
        return 0
    print(f"{OUTPUT.relative_to(ROOT)} is stale; run python3 scripts/third_party_licenses.py")
    return 1


if __name__ == "__main__":
    sys.exit(main())
