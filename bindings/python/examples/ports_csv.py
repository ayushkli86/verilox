# SPDX-License-Identifier: Apache-2.0
"""Prints the ports of every module as a table for a spreadsheet.

Usage: python ports_csv.py FILE_LIST...
"""

import csv
import sys

import verilox
from _usage import require_arguments

require_arguments(sys.argv[1:], __doc__, 1)
design = verilox.compile(file_lists=sys.argv[1:], expand=False)
if design.has_errors:
    sys.exit("\n".join(str(d) for d in design.diagnostics))
table = csv.writer(sys.stdout, lineterminator="\n")
table.writerow(["module", "port", "direction", "width", "type"])
for module in design.instances():
    if module.parent is None:
        for port in module.ports:
            table.writerow([module.path, port.name, port.direction, port.width, port.data_type])
