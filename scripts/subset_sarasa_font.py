#!/usr/bin/env python3
"""Generate PikoViewer's OFL-compliant Sarasa Gothic SC subset.

Usage:
    python scripts/subset_sarasa_font.py INPUT_FULL_TTF OUTPUT_SUBSET_TTF

Requires fonttools (`python -m pip install fonttools`).

The input font is Sarasa Gothic SC Regular distributed under SIL OFL 1.1.
Required characters cover ASCII/Latin, punctuation/symbols used by the UI,
GB2312 symbols and Hanzi, and every character in `locales/*.json`. Characters
found only in Rust source files are added when the input font has them; data
tables such as the CP437 decode table may contain characters absent from the
font, so those are reported and skipped rather than treated as failures.

The modified subset is renamed internally to "PikoViewer UI" to avoid using
reserved font names, while retaining the original copyright notice and adding
the SIL OFL 1.1 license records.
"""

from __future__ import annotations

import pathlib
import sys

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAX_BYTES = 8 * 1024 * 1024
SUBSET_NAME = "PikoViewer UI"
SUBSET_NOTE = "Subset of Sarasa Gothic SC Regular by PikoViewer"
OFL_DESCRIPTION = "This Font Software is licensed under the SIL Open Font License, Version 1.1."
OFL_URL = "https://openfontlicense.org/"
LAYOUT_FEATURES = ["kern", "liga", "clig", "calt", "ccmp", "locl", "mark", "mkmk"]


def range_codepoints(start: int, end: int) -> set[int]:
    return set(range(start, end + 1))


def gb2312_codepoints() -> set[int]:
    chars: set[int] = set()
    for lead in range(0xA1, 0xF8):
        for trail in range(0xA1, 0xFF):
            try:
                ch = bytes((lead, trail)).decode("gb2312")
            except UnicodeDecodeError:
                continue
            for c in ch:
                chars.add(ord(c))
    return chars


def locale_required_codepoints() -> set[int]:
    required: set[int] = set()
    for path in sorted((ROOT / "locales").glob("*.json")):
        for ch in path.read_text(encoding="utf-8"):
            if ch.isprintable():
                required.add(ord(ch))
    return required


def source_codepoints() -> set[int]:
    chars: set[int] = set()
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for ch in path.read_text(encoding="utf-8"):
            if ch.isprintable():
                chars.add(ord(ch))
    return chars


def preferred_range_codepoints() -> set[int]:
    ranges: set[int] = set()
    for start, end in (
        (0x20, 0x7E),
        (0xA0, 0xFF),
        (0x2000, 0x206F),
        (0x2190, 0x21FF),
        (0x2200, 0x22FF),
        (0x3000, 0x303F),
        (0x3040, 0x30FF),
        (0xFF00, 0xFFEF),
    ):
        ranges |= range_codepoints(start, end)
    return ranges


def strict_required_codepoints() -> set[int]:
    # GB2312 and current UI locale strings must always be covered.
    return gb2312_codepoints() | locale_required_codepoints()


def rename_subset(font: TTFont) -> None:
    name = font["name"]
    for rec in list(name.names):
        name_id = rec.nameID
        if name_id in (1, 16):
            new = SUBSET_NAME
        elif name_id == 3:
            new = f"{SUBSET_NAME} Regular; {SUBSET_NOTE}"
        elif name_id == 4:
            new = SUBSET_NAME
        elif name_id == 6:
            new = "PikoViewerUI-Regular"
        else:
            continue
        name.setName(new, name_id, rec.platformID, rec.platEncID, rec.langID)
    name.setName(SUBSET_NOTE, 10, 3, 1, 0x409)
    name.setName(OFL_DESCRIPTION, 13, 3, 1, 0x409)
    name.setName(OFL_URL, 14, 3, 1, 0x409)


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(f"usage: {argv[0]} INPUT_FULL_TTF OUTPUT_SUBSET_TTF", file=sys.stderr)
        return 2
    src = pathlib.Path(argv[1])
    dst = pathlib.Path(argv[2])
    if not src.is_file():
        print(f"error: input font not found: {src}", file=sys.stderr)
        return 2

    input_font = TTFont(src)
    input_cmap = set(input_font.getBestCmap())
    strict_required = strict_required_codepoints()
    missing_input = sorted(strict_required - input_cmap)
    if missing_input:
        preview = "".join(chr(c) for c in missing_input[:40])
        print(
            f"error: {len(missing_input)} required characters are absent from input font: {preview!r}",
            file=sys.stderr,
        )
        return 1
    range_optional = preferred_range_codepoints() & input_cmap
    source_chars = source_codepoints()
    skipped_source = source_chars - input_cmap
    optional = ((range_optional | source_chars) & input_cmap) - strict_required
    required = strict_required | range_optional

    requested = sorted(required | optional)
    options = subset.Options()
    options.layout_features = LAYOUT_FEATURES
    options.notdef_outline = True
    options.recommended_glyphs = True
    options.hinting = True

    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=requested)
    subsetter.subset(input_font)
    rename_subset(input_font)
    dst.parent.mkdir(parents=True, exist_ok=True)
    input_font.save(dst)

    output_font = TTFont(dst)
    output_cmap = set(output_font.getBestCmap())
    missing_output = sorted(strict_required - output_cmap)
    if missing_output:
        preview = "".join(chr(c) for c in missing_output[:40])
        print(
            f"error: {len(missing_output)} required characters are absent from subset: {preview!r}",
            file=sys.stderr,
        )
        return 1
    missing_requested = sorted(required - output_cmap)
    if missing_requested:
        preview = "".join(chr(c) for c in missing_requested[:40])
        print(
            f"error: {len(missing_requested)} requested characters are absent from subset: {preview!r}",
            file=sys.stderr,
        )
        return 1
    print(f"strict required chars covered: {len(strict_required)}")
    print(f"optional source chars included: {len(optional)}")
    if skipped_source:
        preview = "".join(chr(c) for c in sorted(skipped_source)[:40])
        print(f"skipped source chars absent from input font: {len(skipped_source)} ({preview!r})")
    else:
        print("skipped source chars absent from input font: 0")
    print(f"codepoints requested: {len(requested)}, output cmap: {len(output_cmap)}")
    src_bytes = src.stat().st_size
    out_bytes = dst.stat().st_size
    print(f"input bytes: {src_bytes}")
    print(f"output bytes: {out_bytes} ({out_bytes / (1024 * 1024):.2f} MiB)")
    if out_bytes > MAX_BYTES:
        print(
            f"error: output exceeds target limit of {MAX_BYTES} bytes ({MAX_BYTES / (1024 * 1024):.0f} MiB)",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
