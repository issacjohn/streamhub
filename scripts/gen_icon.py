"""Generate the StreamHub app icon and platform PNG/ICO assets.

Language note: this is a build-time asset script (Python + Pillow), not part of
the app. The app itself is Rust (Tauri backend) with an HTML/CSS/JS UI shell.

Usage: python scripts/gen_icon.py
"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "src-tauri" / "icons"
UI_DIR = ROOT / "ui"
S = 1024
SS = 4  # supersample for crisp, structured geometry


def vgrad(w: int, h: int, top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    grad = Image.new("RGB", (1, h))
    for y in range(h):
        t = y / max(1, h - 1)
        grad.putpixel(
            (0, y),
            tuple(int(top[i] + (bottom[i] - top[i]) * t + 0.5) for i in range(3)),
        )
    return grad.resize((w, h), Image.Resampling.BILINEAR)


def build() -> Image.Image:
    n = S * SS
    u = n / 1024.0  # design units -> pixels

    def px(v: float) -> int:
        return int(round(v * u))

    canvas = Image.new("RGBA", (n, n), (0, 0, 0, 0))

    # Rounded ink background, gentle vertical gradient.
    bg = vgrad(n, n, (25, 28, 40), (10, 11, 17)).convert("RGBA")
    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, n - 1, n - 1), radius=px(224), fill=255)
    canvas.paste(bg, (0, 0), mask)

    draw = ImageDraw.Draw(canvas, "RGBA")

    # Structured grid: two quiet service tiles on top, one wide play tile below.
    x0, y0 = px(176), px(176)
    tile = px(308)
    gap = px(56)
    radius = px(72)

    # Top-left tile.
    tile_left = vgrad(tile, tile, (47, 55, 73), (36, 43, 58)).convert("RGBA")
    m = Image.new("L", (tile, tile), 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, tile - 1, tile - 1), radius=radius, fill=255)
    canvas.paste(tile_left, (x0, y0), m)

    # Top-right tile (same geometry, slightly lighter for depth).
    tile_right = vgrad(tile, tile, (56, 66, 88), (43, 51, 69)).convert("RGBA")
    m2 = Image.new("L", (tile, tile), 0)
    ImageDraw.Draw(m2).rounded_rectangle((0, 0, tile - 1, tile - 1), radius=radius, fill=255)
    canvas.paste(tile_right, (x0 + tile + gap, y0), m2)

    # Wide gold tile.
    wy = y0 + tile + gap
    ww = tile * 2 + gap
    wh = px(308)
    gold = vgrad(ww, wh, (249, 208, 110), (233, 177, 69)).convert("RGBA")
    m3 = Image.new("L", (ww, wh), 0)
    ImageDraw.Draw(m3).rounded_rectangle((0, 0, ww - 1, wh - 1), radius=radius, fill=255)
    canvas.paste(gold, (x0, wy), m3)

    # Play mark, optically centred inside the gold tile.
    cx = x0 + ww / 2
    cy = wy + wh / 2
    tri = [
        (cx - px(56), cy - px(86)),
        (cx - px(56), cy + px(86)),
        (cx + px(92), cy),
    ]
    draw.polygon(tri, fill=(12, 14, 20, 255))

    return canvas.resize((S, S), Image.Resampling.LANCZOS)


def write_brand_svg() -> None:
    svg = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" role="img" aria-label="StreamHub">
  <rect width="64" height="64" rx="16" fill="#0E111A"/>
  <rect x="9.5" y="9.5" width="20" height="20" rx="5.5" fill="#2B3345"/>
  <rect x="34.5" y="9.5" width="20" height="20" rx="5.5" fill="#374158"/>
  <rect x="9.5" y="34.5" width="45" height="20" rx="5.5" fill="#F2C14E"/>
  <path d="M27 39.4c0-.9 1-1.4 1.7-1L38 43c.8.4.8 1.5 0 1.9l-9.3 4.6c-.7.4-1.7-.1-1.7-1V39.4Z" fill="#0C0E14"/>
</svg>
"""
    (UI_DIR / "brand.svg").write_text(svg, encoding="utf-8")


def main() -> None:
    ICON_DIR.mkdir(parents=True, exist_ok=True)
    UI_DIR.mkdir(parents=True, exist_ok=True)
    icon = build()
    icon.save(ICON_DIR / "icon.png")
    icon.resize((512, 512), Image.Resampling.LANCZOS).save(UI_DIR / "icon-512.png")
    icon.resize((256, 256), Image.Resampling.LANCZOS).save(UI_DIR / "icon-256.png")
    for size, name in [(32, "32x32.png"), (128, "128x128.png"), (256, "128x128@2x.png")]:
        icon.resize((size, size), Image.Resampling.LANCZOS).save(ICON_DIR / name)
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    icon.save(ICON_DIR / "icon.ico", sizes=ico_sizes)
    write_brand_svg()
    print("Wrote structured icons to", ICON_DIR)


if __name__ == "__main__":
    main()
