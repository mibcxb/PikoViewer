#!/usr/bin/env python3
"""Generate THIRD_PARTY_NOTICES.md and THIRD_PARTY_LICENSES.txt.

Reads the resolved Cargo.lock via `cargo metadata --locked`, collects license
texts from the local Cargo registry sources (with canonical fallbacks for
crates that omit license files in their published package), and writes a
human-readable dependency index plus a plain-text bundle of all license texts.

Usage:
    python scripts/generate_third_party_notices.py
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NOTICES_PATH = ROOT / "THIRD_PARTY_NOTICES.md"
TEXTS_PATH = ROOT / "THIRD_PARTY_LICENSES.txt"

BUNDLED_COMPONENTS = [
    {
        "name": "PikoViewer UI (Sarasa Gothic SC Regular subset)",
        "source": "assets/fonts/SarasaGothicSC-Regular-Subset.ttf",
        "license": "OFL-1.1",
        "license_file": "assets/fonts/SarasaGothicSC-LICENSE.txt",
    },
]

DIRECT_PURPOSES = {
    "ab_glyph": "Font loading and glyph rasterization",
    "arboard": "Clipboard image/text integration",
    "cpal": "Cross-platform audio output",
    "crossbeam-channel": "Worker/channel communication",
    "dunce": "Windows path canonicalization",
    "eframe": "Application window and eframe runtime",
    "egui": "Immediate-mode GUI framework",
    "encoding_rs": "Legacy ZIP filename decoding (GBK/CP949 etc.)",
    "image": "Image decoding and encoding",
    "kamadak-exif": "EXIF metadata parsing",
    "opener": "Open files/URLs with default applications",
    "resvg": "SVG rendering and icon rasterization",
    "rusqlite": "SQLite thumbnail cache",
    "tar": "tar archive reading",
    "flate2": "Pure-Rust gzip decompression for tar.gz",
    "bzip2": "Pure-Rust bzip2 decompression for tar.bz2",
    "lzma-rust2": "Pure-Rust xz decompression for tar.xz",
    "serde": "Settings/JSON serialization",
    "serde_json": "Settings and ffprobe JSON parsing",
    "sevenz-rust": "7z archive reading",
    "sha2": "Path/cache hashing",
    "smb2": "Pure-Rust SMB2/3 client",
    "reqwest": "HTTP/WebDAV client with rustls TLS",
    "roxmltree": "WebDAV PROPFIND XML parsing",
    "url": "WebDAV URL parsing and manipulation",
    "percent-encoding": "WebDAV URL path encoding/decoding",
    "httpdate": "WebDAV Last-Modified timestamp parsing",
    "russh": "Pure-Rust SSH transport for SFTP",
    "russh-sftp": "SFTP protocol client",
    "keyring": "OS credential storage for saved remote passwords",
    "tempfile": "Temporary files in tests (dev dependency)",
    "tokio": "Async runtime for SMB/SFTP I/O",
    "trash": "Move files to the system trash",
    "walkdir": "Recursive directory search",
    "windows-sys": "Windows platform APIs",
    "winresource": "Windows executable icon embedding (build script)",
    "zip": "ZIP archive reading",
}

# Preference order when a crate offers a choice (OR). Permissive licenses are
# preferred; GPL/LGPL choices are avoided whenever another option exists.
PREFERENCES = [
    "MIT",
    "Apache-2.0",
    "BSD-3-Clause",
    "BSD-2-Clause",
    "ISC",
    "Zlib",
    "BSL-1.0",
    "Unicode-3.0",
    "OFL-1.1",
    "Ubuntu-font-1.0",
    "CC0-1.0",
    "MIT-0",
    "0BSD",
    "Unlicense",
    "LGPL-2.1-or-later",
    "GPL-2.0-only",
]

EXCLUDED_KEYWORDS = (
    "gnu general public license",
    "gnu lesser general public license",
    "mozilla public license",
    "eclipse public license",
    "creative commons attribution-noncommercial",
)


def run_metadata() -> dict:
    out = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=ROOT,
    )
    return json.loads(out)


def tokenize(expr: str) -> list[str]:
    expr = expr.replace("/", " OR ")
    return re.findall(r"\(|\)|AND|OR|WITH|[A-Za-z0-9.+\-]+", expr)


class ExprParser:
    def __init__(self, expr: str):
        self.tokens = tokenize(expr)
        self.i = 0

    def peek(self) -> str | None:
        return self.tokens[self.i] if self.i < len(self.tokens) else None

    def take(self) -> str:
        tok = self.tokens[self.i]
        self.i += 1
        return tok

    def parse(self) -> list[str]:
        return self.parse_or()

    def parse_or(self) -> list[str]:
        left = self.parse_and()
        while self.peek() == "OR":
            self.take()
            right = self.parse_and()
            left = choose_or(left, right)
        return left

    def parse_and(self) -> list[str]:
        left = self.parse_primary()
        while self.peek() == "AND":
            self.take()
            right = self.parse_primary()
            left = sorted(set(left) | set(right), key=license_rank)
        return left

    def parse_primary(self) -> list[str]:
        tok = self.peek()
        if tok == "(":
            self.take()
            inner = self.parse_or()
            if self.peek() == ")":
                self.take()
            return inner
        if tok is None:
            raise ValueError("unexpected end of license expression")
        ident = self.take()
        if self.peek() == "WITH":
            self.take()
            ident = f"{ident} WITH {self.take()}"
        # The LLVM exception is compatible with the base Apache-2.0 text for
        # notice purposes; keep the base id for text lookup.
        if " WITH " in ident:
            ident = ident.split(" WITH ", 1)[0]
        return [ident]


def license_rank(license_id: str) -> int:
    try:
        return PREFERENCES.index(license_id)
    except ValueError:
        return len(PREFERENCES) + 1


def choose_or(a: list[str], b: list[str]) -> list[str]:
    ka = min(license_rank(x) for x in a)
    kb = min(license_rank(x) for x in b)
    if ka != kb:
        return a if ka < kb else b
    if len(a) != len(b):
        return a if len(a) < len(b) else b
    return a


def select_licenses(expr: str) -> list[str]:
    if not expr:
        return []
    return ExprParser(expr).parse()


def classify_text(name: str, text: str) -> set[str]:
    t = re.sub(r"\s+", " ", text.lower())
    ids: set[str] = set()
    if "apache license" in t and "version 2.0" in t:
        ids.add("Apache-2.0")
    if "to deal in the software without restriction" in t and "permission is hereby granted" in t:
        ids.add("MIT")
    if "redistribution and use in source and binary forms" in t:
        if "neither the name" in t or "may not be used to endorse" in t:
            ids.add("BSD-3-Clause")
        else:
            ids.add("BSD-2-Clause")
    if "boost software license" in t:
        ids.add("BSL-1.0")
    if "permission to use, copy, modify, and/or distribute this software" in t:
        ids.add("ISC")
    if (
        "this software is provided 'as-is'" in t
        or 'this software is provided "as-is"' in t
        or "altered source versions must be plainly marked" in t
    ):
        ids.add("Zlib")
    if (
        "unicode license v3" in t
        or "unicode license agreement" in t
        or "unicode, inc. license agreement" in t
        or "unicode® license" in t
    ):
        ids.add("Unicode-3.0")
    if "sil open font license" in t:
        ids.add("OFL-1.1")
    if "ubuntu font licence" in t:
        ids.add("Ubuntu-font-1.0")
    if "bzip2" in t and "libbzip2" in t and "redistribution and use in source and binary forms" in t:
        ids.add("bzip2-1.0.6")
    if "this is free and unencumbered software" in t:
        ids.add("Unlicense")
    if "cc0 1.0 universal" in t:
        ids.add("CC0-1.0")
    if (
        "community data license agreement" in t
        and "permissive" in t
        and "version 2.0" in t
    ):
        ids.add("CDLA-Permissive-2.0")
    if "mit no attribution" in t:
        ids.add("MIT-0")
    if not ids:
        fn = name.lower()
        if "apache" in fn:
            ids.add("Apache-2.0")
        if "mit" in fn and "permit" not in fn:
            ids.add("MIT")
        if "bsd" in fn:
            ids.add("BSD-3-Clause" if "3" in fn else "BSD-2-Clause")
        if "unicode" in fn:
            ids.add("Unicode-3.0")
        if "ofl" in fn:
            ids.add("OFL-1.1")
        if "ufl" in fn or "ubuntu" in fn:
            ids.add("Ubuntu-font-1.0")
    return ids


def has_excluded_keyword(text: str) -> bool:
    t = re.sub(r"\s+", " ", text.lower())
    return any(k in t for k in EXCLUDED_KEYWORDS)


def is_notice_file(name: str) -> bool:
    low = name.lower()
    return any(k in low for k in ("notice", "third-party", "third_party", "thirdparty", "copyright", "authors"))


def collect_license_files(pkg_dir: Path) -> list[Path]:
    files: list[Path] = []
    for root, dirs, names in os.walk(pkg_dir):
        root_path = Path(root)
        rel = root_path.relative_to(pkg_dir).as_posix()
        top = rel.split("/")[0] if rel != "." else ""
        if top in ("src", "tests", "examples", "benches", "target", ".git", ".github"):
            dirs[:] = []
            continue
        for n in names:
            low = n.lower()
            if (
                low.startswith(("license", "licence", "copying", "notice", "unlicense"))
                or low in ("ofl.txt", "ufl.txt", "ofl-1.1.txt")
            ):
                files.append(Path(root) / n)
            elif "/fonts/" in (Path(root) / n).as_posix().lower() and low.endswith(".txt"):
                # Bundled font license sidecars (Hack-Regular.txt, OFL.txt, UFL.txt, ...)
                files.append(Path(root) / n)
    return sorted(set(files))


def canonical_template(path: Path) -> str:
    text = path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
    return text + "\n"


def load_canonical_texts(all_meta: dict) -> dict[str, str]:
    """Harvest standard license texts from registry files as fallbacks."""
    templates: dict[str, tuple[int, str]] = {}

    def consider(license_id: str, text: str, priority: int) -> None:
        cur = templates.get(license_id)
        if cur is None or priority < cur[0] or (priority == cur[0] and len(text) < len(cur[1])):
            templates[license_id] = (priority, text)

    for p in all_meta["packages"]:
        if p["name"] == "pikoviewer":
            continue
        mp = p.get("manifest_path")
        if not mp:
            continue
        d = Path(mp).parent
        if not d.is_dir():
            continue
        for f in collect_license_files(d):
            try:
                text = f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
            except OSError:
                continue
            if not text:
                continue
            name = f.name.lower()
            ids = classify_text(name, text)
            for lid in ids:
                if lid == "MIT":
                    # Prefer a simple canonical MIT file (without extra notice sections).
                    priority = 0 if "permission is hereby granted" in text.lower() and len(text) < 1300 else 2
                elif lid in ("OFL-1.1", "Ubuntu-font-1.0", "Unicode-3.0"):
                    priority = 0
                elif "third-party" in name or "notice" in name:
                    priority = 3
                else:
                    priority = 1
                consider(lid, text + "\n", priority)
    return {k: v[1] for k, v in templates.items()}


def mit_fallback(authors: str) -> str:
    return f"""MIT License

Copyright (c) {authors}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""


def isc_fallback(authors: str) -> str:
    return f"""ISC License

Copyright (c) {authors}

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
"""


def bsl_fallback(authors: str) -> str:
    return f"""Boost Software License - Version 1.0 - August 17th, 2003

Copyright (c) {authors}

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
"""


def zlib_fallback(authors: str) -> str:
    return f"""zlib License

Copyright (c) {authors}

This software is provided 'as-is', without any express or implied
warranty.  In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
"""


def fallback_text(license_id: str, authors: str, canonical: dict[str, str]) -> str:
    if license_id == "MIT":
        return mit_fallback(authors)
    if license_id == "ISC":
        return isc_fallback(authors)
    if license_id == "BSL-1.0":
        return bsl_fallback(authors)
    if license_id == "Zlib":
        return zlib_fallback(authors)
    if license_id == "Apache-2.0":
        apache = (ROOT / "LICENSE").read_text(encoding="utf-8").replace("\r\n", "\n").strip()
        return f"Copyright (c) {authors}\n\n{apache}\n"
    if license_id == "BSD-3-Clause":
        return f"""BSD 3-Clause License

Copyright (c) {authors}

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
"""
    if license_id == "BSD-2-Clause":
        return f"""BSD 2-Clause License

Copyright (c) {authors}

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
"""
    if license_id in canonical:
        return canonical[license_id]
    raise RuntimeError(f"no license text available for fallback license {license_id}")


def main() -> int:
    meta = run_metadata()
    packages = meta["packages"]
    root_pkg = next(p for p in packages if p["name"] == "pikoviewer")
    resolve_nodes = {n["id"]: n for n in meta.get("resolve", {}).get("nodes", [])}
    direct_ids = {
        d["pkg"]
        for d in resolve_nodes.get(root_pkg["id"], {}).get("deps", [])
        if "pkg" in d
    }

    canonical = load_canonical_texts(meta)

    # unique license texts, keyed by content hash
    unique_texts: dict[str, dict] = {}
    text_order: list[str] = []

    def add_text(text: str, kind: str, source: str, crate: tuple[str, str]) -> str:
        text = text.replace("\r\n", "\n").strip() + "\n"
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        if h not in unique_texts:
            unique_texts[h] = {
                "text": text,
                "kinds": set(),
                "crates": set(),
                "sources": set(),
            }
            text_order.append(h)
        rec = unique_texts[h]
        rec["kinds"].add(kind)
        rec["sources"].add(source)
        rec["crates"].add(crate)
        return h

    entries = []
    fallback_count = 0
    for p in sorted(packages, key=lambda x: (x["name"].lower(), x["version"])):
        if p["name"] == "pikoviewer":
            continue
        name = p["name"]
        version = p["version"]
        expr = p.get("license") or ""
        selected = select_licenses(expr)
        if not selected:
            raise RuntimeError(f"no license expression for {name} {version}")
        bad = [x for x in selected if x in ("GPL-2.0-only", "LGPL-2.1-or-later")]
        if bad:
            raise RuntimeError(f"selected restricted license {bad} for {name} {version} ({expr})")
        authors = "; ".join(p.get("authors") or []) or f"{name} contributors"
        mp = p.get("manifest_path")
        pkg_dir = Path(mp).parent if mp else None
        hashes: list[str] = []
        covered: set[str] = set()
        notice_hashes: list[str] = []
        if pkg_dir and pkg_dir.is_dir():
            for f in collect_license_files(pkg_dir):
                try:
                    raw = f.read_text(encoding="utf-8", errors="replace")
                except OSError:
                    continue
                text = raw.replace("\r\n", "\n").strip()
                if not text:
                    continue
                fname = f.name
                low = fname.lower()
                is_font_sidecar = "/fonts/" in f.as_posix().lower() and low.endswith(".txt")
                ids = classify_text(low, text)
                is_notice = is_notice_file(low)
                candidate_ok = (
                    is_font_sidecar
                    or is_notice
                    or bool(ids & set(selected))
                    or (not ids and low.startswith(("license", "licence", "copying")) and not has_excluded_keyword(text))
                )
                if not candidate_ok:
                    continue
                if ids & set(selected):
                    covered |= ids & set(selected)
                kind = ", ".join(sorted(ids)) if ids else ("Notice" if is_notice else "License")
                h = add_text(text, kind, fname, (name, version))
                if h not in hashes:
                    hashes.append(h)
                if is_notice and h not in notice_hashes:
                    notice_hashes.append(h)
        for lid in selected:
            if lid not in covered:
                fb = fallback_text(lid, authors, canonical)
                h = add_text(fb, lid, f"generated fallback ({lid})", (name, version))
                if h not in hashes:
                    hashes.append(h)
                covered.add(lid)
                fallback_count += 1
        entries.append({
            "name": name,
            "version": version,
            "expr": expr,
            "selected": selected,
            "authors": authors,
            "repo": p.get("repository") or "",
            "hashes": hashes,
            "notice_hashes": notice_hashes,
            "direct": p["id"] in direct_ids,
        })

    bundled_hashes: list[tuple[dict, str]] = []
    for comp in BUNDLED_COMPONENTS:
        license_path = ROOT / comp["license_file"]
        text = license_path.read_text(encoding="utf-8")
        h = add_text(text, comp["license"], license_path.name, (comp["name"], "bundled"))
        bundled_hashes.append((comp, h))

    # Assign stable IDs ordered by license kind then first text.
    def text_sort_key(h: str):
        rec = unique_texts[h]
        crates = sorted(rec["crates"])
        return (sorted(rec["kinds"])[0], crates[0][0].lower(), crates[0][1], h)

    ordered_hashes = sorted(text_order, key=text_sort_key)
    id_of = {h: f"L{i + 1:04d}" for i, h in enumerate(ordered_hashes)}

    # summary
    counts = Counter()
    for e in entries:
        counts.update(e["selected"])
    license_kinds = defaultdict(int)
    for h in ordered_hashes:
        for k in unique_texts[h]["kinds"]:
            license_kinds[k] += 1

    lines: list[str] = []
    lines.append("# Third-Party Notices")
    lines.append("")
    lines.append(
        "PikoViewer (微图) is licensed under the **Apache License 2.0**. "
        "This file lists third-party Rust crates and bundled assets used by PikoViewer and the license texts that apply to them."
    )
    lines.append("")
    lines.append(
        "The inventory is generated from `Cargo.lock` (including build, development and cross-platform "
        "dependencies; PikoViewer itself is excluded from the package count). For crates that offer a choice of licenses (`OR`), PikoViewer uses the permissive "
        "option(s) listed under **Selected licenses** below; GPL/LGPL alternatives are not elected. "
        "All full license and notice texts are bundled in [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt)."
    )
    lines.append("")
    lines.append(f"- Third-party packages: **{len(entries)}**")
    lines.append(f"- Unique license/notice texts: **{len(ordered_hashes)}**")
    lines.append(f"- Packages with generated canonical fallback text: **{fallback_count}** (published crates that omit license files)")
    lines.append("")
    lines.append("Selected license summary:")
    lines.append("")
    lines.append("| Selected license | Packages |")
    lines.append("|---|---:|")
    for lid, n in sorted(counts.items(), key=lambda kv: (-kv[1], kv[0])):
        lines.append(f"| {lid} | {n} |")
    lines.append("")
    lines.append("## Direct dependencies")
    lines.append("")
    lines.append("| Crate | Version | Purpose | Declared license | Selected license(s) | License texts |")
    lines.append("|---|---|---|---|---|---|")
    direct_entries = sorted((e for e in entries if e["direct"]), key=lambda e: e["name"].lower())
    for e in direct_entries:
        refs = ", ".join(id_of[h] for h in e["hashes"])
        purpose = DIRECT_PURPOSES.get(e["name"], "Direct dependency")
        repo = f"[{e['name']}]({e['repo']})" if e["repo"] else e["name"]
        lines.append(
            f"| {repo} | {e['version']} | {purpose} | `{e['expr']}` | {', '.join(e['selected'])} | {refs} |"
        )
    lines.append("")
    lines.append("## Runtime / bundled external components")
    lines.append("")
    lines.append(
        "- **FFmpeg / ffprobe** are optional external executables invoked at runtime for video/audio decoding; "
        "they are not bundled or linked into PikoViewer. Users install FFmpeg separately under its own license "
        "(LGPL/GPL depending on the build)."
    )
    lines.append(
        "- **SQLite** is embedded through `rusqlite` / `libsqlite3-sys` (`bundled` feature). SQLite is in the public domain; "
        "the Rust bindings are MIT licensed (see inventory)."
    )
    lines.append(
        "- **Bundled fonts in `epaint_default_fonts`** (Hack, Ubuntu Light, and optional icon/emoji fonts) retain their "
        "OFL-1.1 / Ubuntu Font Licence texts, included below and in `THIRD_PARTY_LICENSES.txt`."
    )
    for comp, h in bundled_hashes:
        lines.append(
            f"- **{comp['name']}** is bundled at `{comp['source']}` under `{comp['license']}`; "
            f"see [{id_of[h]}] in `THIRD_PARTY_LICENSES.txt`."
        )
    lines.append("")
    lines.append("## All third-party packages")
    lines.append("")
    lines.append("| Package | Version | Declared license | Selected license(s) | License texts |")
    lines.append("|---|---|---|---|---|")
    for e in entries:
        refs = ", ".join(id_of[h] for h in e["hashes"])
        lines.append(
            f"| {e['name']} | {e['version']} | `{e['expr']}` | {', '.join(e['selected'])} | {refs} |"
        )
    lines.append("")
    lines.append("## Notice files and attributions")
    lines.append("")
    notice_entries = [e for e in entries if e["notice_hashes"]]
    if notice_entries:
        lines.append("The following packages ship additional notice/attribution files (full text in `THIRD_PARTY_LICENSES.txt`):")
        lines.append("")
        for e in notice_entries:
            refs = ", ".join(id_of[h] for h in e["notice_hashes"])
            lines.append(f"- **{e['name']} {e['version']}** — {refs}")
    else:
        lines.append("No additional notice files were found in the resolved packages.")
    lines.append("")
    lines.append("## Text index")
    lines.append("")
    lines.append("| ID | License / notice kind | Used by | Source file |")
    lines.append("|---|---|---|---|")
    for h in ordered_hashes:
        rec = unique_texts[h]
        lid = id_of[h]
        kinds = ", ".join(sorted(rec["kinds"]))
        crates = ", ".join(f"{n} {v}" for n, v in sorted(rec["crates"]))
        if len(crates) > 160:
            crates = crates[:157] + "…"
        sources = ", ".join(sorted(rec["sources"]))
        lines.append(f"| {lid} | {kinds} | {crates} | {sources} |")
    lines.append("")
    lines.append("---")
    lines.append("")
    lines.append("Generated by `scripts/generate_third_party_notices.py` from `Cargo.lock` and bundled asset metadata. Re-run after updating dependencies or bundled assets.")
    lines.append("")

    NOTICES_PATH.write_text("\n".join(lines), encoding="utf-8", newline="\n")

    txt: list[str] = []
    txt.append("PikoViewer (微图) — Third-Party License Texts")
    txt.append("==================================================================================")
    txt.append(
        "Full license and notice texts for third-party packages and bundled assets listed in THIRD_PARTY_NOTICES.md.\n"
        "Each section starts with an ID (L0001, ...), the license/notice kind, and the packages that use it."
    )
    txt.append("")
    for h in ordered_hashes:
        rec = unique_texts[h]
        lid = id_of[h]
        kinds = ", ".join(sorted(rec["kinds"]))
        crates = ", ".join(f"{n} {v}" for n, v in sorted(rec["crates"]))
        sources = ", ".join(sorted(rec["sources"]))
        txt.append("=" * 82)
        txt.append(f"[{lid}] {kinds}")
        txt.append(f"Used by: {crates}")
        txt.append(f"Source: {sources}")
        txt.append("-" * 82)
        txt.append(rec["text"].rstrip("\n"))
        txt.append("")
    TEXTS_PATH.write_text("\n".join(txt), encoding="utf-8", newline="\n")

    print(f"Wrote {NOTICES_PATH.name}: {len(entries)} packages, {len(ordered_hashes)} texts")
    print(f"Wrote {TEXTS_PATH.name}: {TEXTS_PATH.stat().st_size} bytes")
    print(f"Fallback texts generated: {fallback_count}")
    print("Selected licenses:", ", ".join(f"{k}={v}" for k, v in sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
