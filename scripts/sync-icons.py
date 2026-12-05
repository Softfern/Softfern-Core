#!/usr/bin/env python3
"""Synchronize the bundled Hugeicons SVGs with a pinned upstream revision.

The icon names and file names are read from ``crates/softfern-icons/src/lib.rs``
so this script does not need a second hand-maintained list. Run it from anywhere:

    python3 scripts/sync-icons.py
    python3 scripts/sync-icons.py --check

``--check`` performs no writes and exits non-zero when bundled files differ from
upstream or when the asset directory contains an unexpected SVG.
"""

from __future__ import annotations

import argparse
import re
import sys
import urllib.request
from pathlib import Path

REVISION = "d6da3bbb86dab22c2a6659430cce2782f699a115"
UPSTREAM = f"https://raw.githubusercontent.com/hugeicons/hugeicons/{REVISION}/icons"
EXPECTED_STROKE = 'stroke="#141B34"'

ROOT = Path(__file__).resolve().parents[1]
LIB_SOURCE = ROOT / "crates" / "softfern-icons" / "src" / "lib.rs"
ASSET_DIR = ROOT / "crates" / "softfern-icons" / "assets" / "icons"

NAME_PATTERN = re.compile(r'^\s*[A-Za-z0-9_]+\s*=>\s*"([a-z0-9-]+)"\s*,?\s*$')


def icon_names() -> list[str]:
    if not LIB_SOURCE.is_file():
        raise SystemExit(f"could not find icon definitions at {LIB_SOURCE}")

    names = []
    for line in LIB_SOURCE.read_text(encoding="utf-8").splitlines():
        match = NAME_PATTERN.match(line)
        if match:
            names.append(match.group(1))

    if len(names) < 90:
        raise SystemExit(
            f"expected at least 90 icon definitions, found {len(names)} in {LIB_SOURCE}"
        )
    if len(set(names)) != len(names):
        duplicates = sorted({name for name in names if names.count(name) > 1})
        raise SystemExit(f"duplicate icon definitions: {', '.join(duplicates)}")

    return names


def download(name: str) -> str:
    url = f"{UPSTREAM}/{name}.svg"
    request = urllib.request.Request(
        url,
        headers={"User-Agent": "softfern-core-icon-sync/1.0"},
    )
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            text = response.read().decode("utf-8")
    except Exception as error:  # noqa: BLE001 - report the URL and stop.
        raise SystemExit(f"could not download {url}: {error}") from error

    text = text.replace("\r\n", "\n").replace("\r", "\n").strip() + "\n"
    if not text.startswith("<svg"):
        raise SystemExit(f"{url} did not return an SVG document")
    if EXPECTED_STROKE not in text:
        raise SystemExit(f"{url} does not contain the expected source stroke color")
    return text


def normalize(text: str) -> str:
    return text.replace("\r\n", "\n").replace("\r", "\n").strip() + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="verify bundled icons without writing changes",
    )
    args = parser.parse_args()

    names = icon_names()
    expected = set(names)
    existing = {path.stem for path in ASSET_DIR.glob("*.svg")}
    extra = sorted(existing - expected)

    mismatched: list[str] = []
    for index, name in enumerate(names, start=1):
        content = download(name)
        path = ASSET_DIR / f"{name}.svg"

        if args.check:
            current = ""
            if path.is_file():
                current = normalize(path.read_text(encoding="utf-8"))
            if current != content:
                mismatched.append(name)
        else:
            ASSET_DIR.mkdir(parents=True, exist_ok=True)
            current = ""
            if path.is_file():
                current = normalize(path.read_text(encoding="utf-8"))
            if current != content:
                path.write_bytes(content.encode("utf-8"))
                print(f"updated {path.relative_to(ROOT)}")
        print(f"\r{index}/{len(names)}", end="", file=sys.stderr, flush=True)

    print(file=sys.stderr)

    if extra:
        print("unexpected SVG files in the asset directory:", file=sys.stderr)
        for name in extra:
            print(f"  {name}.svg", file=sys.stderr)

    if args.check:
        if mismatched:
            print("icons differ from the pinned upstream revision:", file=sys.stderr)
            for name in mismatched:
                print(f"  {name}.svg", file=sys.stderr)
        if mismatched or extra:
            return 1
        print(f"verified {len(names)} icons at {REVISION}", file=sys.stderr)
        return 0

    if extra:
        print(
            "remove the unexpected files above or add them to the icon enum",
            file=sys.stderr,
        )
        return 1

    print(f"synchronized {len(names)} icons at {REVISION}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
