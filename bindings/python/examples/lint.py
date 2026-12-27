# SPDX-License-Identifier: Apache-2.0
"""Prints the findings in a design as GitHub annotations, and ends with the
status 1 when there are errors or new findings of the codes in FAIL_ON.

Usage: python lint.py FILE_LIST [--accepted FILE [--update]]
"""

import argparse
import os
import sys
from collections import Counter
from functools import lru_cache
from pathlib import Path

import verilox

FAIL_ON = {
    "W-CASE-COVERED",
    "W-COMB-LOOP",
    "W-LATCH-INFERRED",
    "W-MULTI-DRIVER",
    "W-RACE",
    "W-SENSITIVITY",
    "W-WIDTH-TRUNC",
}


@lru_cache(maxsize=None)
def source_lines(file):
    try:
        return Path(file).read_bytes().decode("utf-8", "replace").split("\n")
    except OSError:
        return []


parser = argparse.ArgumentParser(description="Checks a design.")
parser.add_argument("file_list")
parser.add_argument("--accepted", type=Path, help="file with findings that may stay")
parser.add_argument("--update", action="store_true", help="write that file anew")
options = parser.parse_args()
if options.update and not options.accepted:
    parser.error("--update needs --accepted")

design = verilox.compile(file_lists=[options.file_list])
findings = design.diagnostics
if not design.has_errors:
    findings += design.dataflow().diagnostics

here = os.path.realpath(".")
accepted = Counter()
if options.accepted and not options.update:
    accepted.update(options.accepted.read_text(encoding="utf-8").splitlines())
keys, failed = [], False
for d in findings:
    file = Path(os.path.relpath(d.file, here)).as_posix()
    if d.severity != "error":
        # The same message can stand for several places in a file.
        source = "".join(source_lines(d.file)[d.line - 1 : d.line])
        key = " ".join(f"{d.code} {file}: {d.message}: {source}".split())
        keys.append(key)
        accepted[key] -= 1
        if options.update or accepted[key] >= 0:
            continue
    level = "notice" if d.severity == "note" else d.severity
    message = d.message.replace("%", "%25").replace("\n", "%0A")
    print(f"::{level} file={file},line={d.line},col={d.column},title={d.code}::{message}")
    failed |= d.severity == "error" or d.code in FAIL_ON
if options.update and not design.has_errors:
    options.accepted.write_text("".join(f"{key}\n" for key in sorted(keys)), encoding="utf-8")
sys.exit(failed)
