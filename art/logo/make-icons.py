#!/usr/bin/env python3
"""Render the PrismOcean logo into every place that ships it.

The artwork is `prismocean-icon.svg` (the app mark) and `prismocean-logo.svg` (the mark with the wordmark).
This script only needs Chrome or Edge to rasterise SVG: every size is rendered by a tiny HTML
page that draws the SVG at the wanted pixel size, screenshotted headless, so no Python imaging library is
involved.

Outputs:
  crates/prismocean/assets/icon/prismocean.png   512 px, the window icon and the Linux AppImage's
  crates/prismocean/assets/icon/prismocean.ico   Windows: 16, 20, 24, 32, 40, 48, 64, 128, 256, PNG-compressed
  crates/prismocean/assets/icon/prismocean.icns  macOS: 128, 256, 512, 1024
  Android/app/src/main/res/drawable-nodpi/   adaptive launcher layers at 432 px (108 dp at xxxhdpi):
                                             a full-bleed background and the phone inside the 72 dp safe zone,
                                             plus a one-colour monochrome layer for Android 13 themed icons.

Usage: python art/logo/make-icons.py [--edge PATH]
"""
import argparse
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DESKTOP = ROOT / "crates/prismocean/assets/icon"
ANDROID = ROOT / "Android/app/src/main/res/drawable-nodpi"
ICON = HERE / "prismocean-icon.svg"

ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
ICNS_CHUNKS = ((b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024))
ANDROID_SIZE = 432
SAFE_ZONE = 288  # 72 dp of 108 dp
DRAW_SIZE = 512  # the phone is drawn larger than the safe zone so it fills the launcher shape


def find_browser(explicit):
    if explicit:
        return Path(explicit)
    for candidate in (
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ):
        if Path(candidate).exists():
            return Path(candidate)
    for name in ("msedge", "google-chrome", "chromium", "chromium-browser"):
        found = shutil.which(name)
        if found:
            return Path(found)
    raise SystemExit("No Chrome or Edge found; pass --browser PATH")


def render(edge, body, size, out, background="transparent"):
    """BODY is HTML drawn at SIZE px square; the page is transparent unless BACKGROUND says otherwise."""
    page = (
        "<!doctype html><meta charset=utf-8>"
        f"<style>html,body{{margin:0;padding:0;width:{size}px;height:{size}px;overflow:hidden;"
        f"background:{background}}}</style>{body}"
    )
    with tempfile.TemporaryDirectory() as tmp:
        html = Path(tmp) / "page.html"
        html.write_text(page, encoding="utf-8")
        profile = Path(tmp) / "profile"
        subprocess.run(
            [
                str(edge),
                "--headless=new",
                "--disable-gpu",
                "--no-first-run",
                "--no-default-browser-check",
                "--hide-scrollbars",
                f"--user-data-dir={profile}",
                "--default-background-color=00000000",
                f"--window-size={size},{size}",
                f"--screenshot={out}",
                html.as_uri(),
            ],
            check=True,
            timeout=90,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )


def svg_body(size):
    return (
        f'<img src="{ICON.as_uri()}" width="{size}" height="{size}" '
        f'style="display:block;width:{size}px;height:{size}px">'
    )


def render_icon(edge, size, out):
    render(edge, svg_body(size), size, out)


def render_layer(edge, name, size, out, background):
    """One Android layer: NAME is the phone, background or monochrome drawing, centred in a 432 canvas."""
    doc = (HERE / f"{name}.svg").as_uri()
    if name == "background":
        body = f'<img src="{doc}" width="{size}" height="{size}" style="display:block">'
    else:
        inset = (size - DRAW_SIZE) // 2
        body = (
            f'<div style="position:absolute;left:{inset}px;top:{inset}px;width:{DRAW_SIZE}px;height:{DRAW_SIZE}px">'
            f'<img src="{doc}" width="{DRAW_SIZE}" height="{DRAW_SIZE}" style="display:block"></div>'
        )
    render(edge, body, size, out, background=background)


def write_ico(pngs, out):
    head = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries = b""
    data = b""
    for size, blob in pngs:
        side = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(blob), offset)
        data += blob
        offset += len(blob)
    out.write_bytes(head + entries + data)


def write_icns(pngs, out):
    chunks = b""
    for tag, size in ICNS_CHUNKS:
        blob = dict(pngs).get(size)
        if blob is None:
            raise SystemExit(f"missing {size} px render for the icns")
        chunks += tag + struct.pack(">I", len(blob) + 8) + blob
    out.write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", help="path to Chrome or Edge")
    args = parser.parse_args()
    edge = find_browser(args.browser)

    DESKTOP.mkdir(parents=True, exist_ok=True)
    ANDROID.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        pngs = {}
        for size in sorted({*ICO_SIZES, *[s for _, s in ICNS_CHUNKS], 512}):
            out = tmp / f"icon-{size}.png"
            render_icon(edge, size, out)
            pngs[size] = out.read_bytes()
        (DESKTOP / "prismocean.png").write_bytes(pngs[512])
        write_ico([(n, pngs[n]) for n in ICO_SIZES], DESKTOP / "prismocean.ico")
        write_icns([(n, pngs[n]) for n in (128, 256, 512, 1024)], DESKTOP / "prismocean.icns")

        for name, out_name, background in (
            ("background", "ic_launcher_background.png", "transparent"),
            ("foreground", "ic_launcher_foreground.png", "transparent"),
            ("monochrome", "ic_launcher_monochrome.png", "transparent"),
        ):
            out = tmp / out_name
            render_layer(edge, name, ANDROID_SIZE, out, background)
            (ANDROID / out_name).write_bytes(out.read_bytes())

    print("wrote", DESKTOP / "prismocean.png", DESKTOP / "prismocean.ico", DESKTOP / "prismocean.icns")
    print("wrote", ANDROID / "ic_launcher_background.png", "and two layers")


if __name__ == "__main__":
    sys.exit(main())
