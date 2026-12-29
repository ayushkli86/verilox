# SPDX-License-Identifier: Apache-2.0
import sys
from pathlib import Path


def require_arguments(arguments, docstring, minimum, maximum=None):
    if len(arguments) >= minimum and (maximum is None or len(arguments) <= maximum):
        return

    usage = next(
        (
            line.strip()
            for line in (docstring or "").splitlines()
            if line.strip().startswith("Usage:")
        ),
        None,
    )
    if usage is None:
        raise RuntimeError(f"{Path(sys.argv[0]).name} is missing its usage line")

    script = Path(sys.argv[0]).name
    if maximum == minimum:
        expected = f"exactly {minimum}"
    elif maximum is None:
        expected = f"at least {minimum}"
    else:
        expected = f"between {minimum} and {maximum}"
    noun = "argument" if minimum == 1 and (maximum is None or maximum == 1) else "arguments"
    print(usage, file=sys.stderr)
    print(f"{script}: error: expected {expected} {noun}, got {len(arguments)}", file=sys.stderr)
    raise SystemExit(2)