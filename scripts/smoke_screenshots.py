#!/usr/bin/env python3
"""Generate tiny fixtures, run GUI screenshot smoke checks and validate PNGs.

Usage:
  python scripts/smoke_screenshots.py [--exe target/release/PikoViewer.exe] [--out-dir DIR]

The script requires a built release binary and a working desktop session.
"""

from __future__ import annotations

import argparse
import io
import pathlib
import struct
import subprocess
import sys
import tarfile
import tempfile
import zipfile
import zlib


TINY_GIF = bytes.fromhex(
    "47494638396101000100800000000000ffffff21f90401000000002c00000000010001000002024401003b"
)


def make_png(width: int, height: int, rgba: tuple[int, int, int, int]) -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    row = b"\x00" + bytes(rgba) * width
    raw = row * height
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def make_fixtures(root: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path]:
    images = root / "images"
    tar_dir = root / "tar_archive"
    images.mkdir()
    tar_dir.mkdir()
    (root / "empty").mkdir()
    image_a = make_png(96, 72, (217, 95, 106, 255))
    image_b = make_png(80, 80, (50, 21, 51, 255))
    (images / "sample_01.png").write_bytes(image_a)
    (images / "sample_02.png").write_bytes(image_b)

    tar_path = tar_dir / "sample.tar.gz"
    with tarfile.open(tar_path, "w:gz") as tf:
        for name, data in (("sub/photo.png", image_a), ("shot!.png", image_b)):
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mtime = 0
            tf.addfile(info, io.BytesIO(data))

    zip_path = root / "gif.zip"
    with zipfile.ZipFile(zip_path, "w") as zf:
        zf.writestr("a.gif", TINY_GIF)
    return images, tar_dir


def validate_png(path: pathlib.Path) -> tuple[int, int, int]:
    if not path.is_file():
        raise AssertionError(f"screenshot was not created: {path}")
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise AssertionError(f"not a PNG file: {path}")
    width, height = struct.unpack(">II", data[16:24])
    if width < 640 or height < 480:
        raise AssertionError(f"screenshot too small ({width}x{height}): {path}")
    if len(data) < 5000:
        raise AssertionError(f"screenshot looks empty ({len(data)} bytes): {path}")
    return width, height, len(data)


def run_smoke(
    exe: pathlib.Path,
    out_png: pathlib.Path,
    extra_args: list[str],
    start_dir: pathlib.Path,
    timeout: int = 90,
) -> tuple[int, int, int]:
    if out_png.exists():
        out_png.unlink()
    cmd = [str(exe), "--smoke-screenshot", str(out_png), *extra_args, str(start_dir)]
    proc = subprocess.run(
        cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=timeout,
        check=False,
    )
    if proc.returncode != 0:
        stderr = proc.stderr.decode("utf-8", errors="replace")[-1000:]
        raise AssertionError(f"smoke command failed ({proc.returncode}): {' '.join(cmd)}\n{stderr}")
    return validate_png(out_png)


def main() -> int:
    parser = argparse.ArgumentParser()
    default_name = "PikoViewer.exe" if sys.platform == "win32" else "PikoViewer"
    parser.add_argument(
        "--exe",
        type=pathlib.Path,
        default=pathlib.Path("target") / "release" / default_name,
    )
    parser.add_argument("--out-dir", type=pathlib.Path, default=None)
    args = parser.parse_args()

    exe = args.exe.resolve()
    if not exe.is_file():
        print(f"error: executable not found: {exe}", file=sys.stderr)
        return 2

    temp_ctx = None
    if args.out_dir is None:
        temp_ctx = tempfile.TemporaryDirectory(prefix="pikoviewer-smoke-")
        out_dir = pathlib.Path(temp_ctx.name)
    else:
        out_dir = args.out_dir.resolve()
        out_dir.mkdir(parents=True, exist_ok=True)

    try:
        images, tar_dir = make_fixtures(out_dir)
        scenarios = [
            ("browse", [], images, out_dir / "smoke_browse.png"),
            ("single_image", ["--smoke-single"], images, out_dir / "smoke_single.png"),
            ("tar_archive", ["--smoke-archive"], tar_dir, out_dir / "smoke_archive.png"),
            (
                "narrow_archive",
                ["--smoke-archive", "--smoke-width", "900", "--smoke-height", "650"],
                tar_dir,
                out_dir / "smoke_narrow_archive.png",
            ),
            (
                "empty_folder",
                [],
                out_dir / "empty",
                out_dir / "smoke_empty.png",
            ),
            (
                "settings_smb",
                ["--smoke-settings-smb"],
                images,
                out_dir / "smoke_settings_smb.png",
            ),
            (
                "batch_rename",
                ["--smoke-batch-rename"],
                images,
                out_dir / "smoke_batch_rename.png",
            ),
            (
                "compare",
                ["--smoke-compare"],
                images,
                out_dir / "smoke_compare.png",
            ),
            (
                "crop",
                ["--smoke-crop"],
                images,
                out_dir / "smoke_crop.png",
            ),
            (
                "export_dialog",
                ["--smoke-export"],
                images,
                out_dir / "smoke_export_dialog.png",
            ),
            (
                "contact_sheet",
                ["--smoke-contact-sheet"],
                images,
                out_dir / "smoke_contact_sheet.png",
            ),
        ]
        for name, extra, start_dir, out_png in scenarios:
            width, height, size = run_smoke(exe, out_png, extra, start_dir)
            print(f"PASS {name}: {out_png.name} {width}x{height} {size} bytes")
    finally:
        if temp_ctx is not None:
            temp_ctx.cleanup()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
