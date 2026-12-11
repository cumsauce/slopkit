"""Check that the HTML kit in web/ still matches slopkit.

    cargo run --example web_data && python3 web/check.py

Fails when slopkit has an element kind the kit cannot draw, when the kit draws an
icon name slopkit does not have, or when tokens.css is out of date.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

WEB = Path(__file__).resolve().parent


def main():
    problems = []
    kit = (WEB / "kit/kit.js").read_text()
    drawn = set(re.findall(r"'([a-z]+)'", re.search(r"const KINDS = \[(.*?)\];", kit, re.S).group(1)))
    for kind in sorted(json.loads((WEB / "kinds.json").read_text())):
        if kind not in drawn:
            problems.append(f"kind {kind!r} is in slopkit but web/kit/kit.js does not draw it")

    names = {n.replace("-", "") for n in json.loads((WEB / "icons.json").read_text())}
    icons = (WEB / "kit/icons.js").read_text()
    block = re.search(r"const icons = \{(.*?)\n  \};", icons, re.S).group(1)
    for name in re.findall(r"^\s*'([a-z0-9-]+)':", block, re.M):
        if name.replace("-", "") not in names:
            problems.append(f"icon {name!r} in web/kit/icons.js is not one of slopkit's")

    tokens = subprocess.run([sys.executable, str(WEB / "sync_tokens.py"), "--check"], capture_output=True, text=True)
    if tokens.returncode:
        problems.append(tokens.stderr.strip() or "tokens are out of date")

    for p in problems:
        print(p, file=sys.stderr)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
