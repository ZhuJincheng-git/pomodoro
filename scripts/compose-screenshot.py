#!/usr/bin/env python3
"""Compose documentation screenshots from raw window captures.

`scripts/capture-screenshot.ps1` records the visible card of the (transparent,
frameless) Orbit window. This script rounds the corners, adds the reference
flat card without any simulated drop shadow and lays it on a soft gradient so
the screenshots look clean on GitHub regardless of the desktop wallpaper they
were captured over.

    python scripts/compose-screenshot.py docs/assets/raw-timer.png docs/assets/screenshot-timer.png
    python scripts/compose-screenshot.py docs/assets/raw-mini.png docs/assets/screenshot-mini.png --mini
"""

from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent

LIGHT_TOP = (233, 229, 220)
LIGHT_BOTTOM = (203, 198, 188)
DARK_TOP = (17, 19, 18)
DARK_BOTTOM = (27, 30, 28)

RADIUS = 26
MINI_RADIUS = 20
PADDING = 56
SHADOW_OFFSET = (0, 0)
SHADOW_BLUR = 0
SHADOW_ALPHA = 0


def gradient(size: tuple[int, int], top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    width, height = size
    column = Image.new("RGB", (1, height))
    pixels = column.load()
    for y in range(height):
        t = y / max(1, height - 1)
        pixels[0, y] = tuple(  # type: ignore[index]
            round(top[index] + (bottom[index] - top[index]) * t) for index in range(3)
        )
    return column.resize((width, height), Image.Resampling.NEAREST)


def rounded_mask(size: tuple[int, int], radius: int) -> Image.Image:
    mask = Image.new("L", size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size[0] - 1, size[1] - 1), radius=radius, fill=255)
    return mask


def compose(source: Path, destination: Path, *, dark: bool, mini: bool) -> None:
    card = Image.open(source).convert("RGB")
    radius = max(8, round((MINI_RADIUS if mini else RADIUS) * card.width / (220 if mini else 860)))

    shadow_pad = SHADOW_BLUR * 2
    canvas_width = card.width + PADDING * 2 + shadow_pad
    canvas_height = card.height + PADDING * 2 + shadow_pad

    palette = gradient(
        (canvas_width, canvas_height),
        DARK_TOP if dark else LIGHT_TOP,
        DARK_BOTTOM if dark else LIGHT_BOTTOM,
    ).convert("RGBA")

    # Soft drop shadow beneath the card.
    shadow = Image.new("RGBA", (canvas_width, canvas_height), (0, 0, 0, 0))
    shadow_draw = ImageDraw.Draw(shadow)
    card_origin = (PADDING + shadow_pad // 2, PADDING + shadow_pad // 2)
    shadow_draw.rounded_rectangle(
        (
            card_origin[0] + SHADOW_OFFSET[0],
            card_origin[1] + SHADOW_OFFSET[1],
            card_origin[0] + card.width + SHADOW_OFFSET[0],
            card_origin[1] + card.height + SHADOW_OFFSET[1],
        ),
        radius=radius,
        fill=(0, 0, 0, SHADOW_ALPHA),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(SHADOW_BLUR))
    palette.alpha_composite(shadow)

    # The card itself, corner-masked.
    card_rgba = card.convert("RGBA")
    card_rgba.putalpha(rounded_mask(card.size, radius))
    palette.alpha_composite(card_rgba, dest=(card_origin[0], card_origin[1]))

    destination.parent.mkdir(parents=True, exist_ok=True)
    palette.convert("RGB").save(destination, "PNG")
    try:
        shown = destination.relative_to(ROOT)
    except ValueError:
        shown = destination
    print(f"wrote {shown} ({palette.width}x{palette.height})")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--dark", action="store_true", help="Dark gradient backdrop")
    parser.add_argument("--mini", action="store_true", help="Mini window capture")
    parser.add_argument(
        "--output-width",
        type=int,
        default=0,
        help="Downscale the composed image to this width (docs friendly)",
    )
    args = parser.parse_args()

    source = args.source if args.source.is_absolute() else ROOT / args.source
    destination = args.destination if args.destination.is_absolute() else ROOT / args.destination
    compose(source, destination, dark=args.dark, mini=args.mini)

    if args.output_width > 0:
        image = Image.open(destination)
        if image.width > args.output_width:
            height = round(image.height * args.output_width / image.width)
            image.resize((args.output_width, height), Image.Resampling.LANCZOS).save(
                destination, "PNG"
            )
            print(f"resized to {args.output_width}x{height}")


if __name__ == "__main__":
    main()
