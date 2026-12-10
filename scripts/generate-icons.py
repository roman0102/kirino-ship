#!/usr/bin/env python3
"""Generate crisp Obsidian × Kirino Purple & Mint icons for Kirino Ship Desktop & Chrome Extension."""
import os
import struct
from PIL import Image, ImageDraw


def render_master(size: int = 1024) -> Image.Image:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Rounded dark obsidian tile with subtle purple border
    pad = int(size * 0.05)
    radius = int(size * 0.22)
    draw.rounded_rectangle(
        [pad, pad, size - pad, size - pad],
        radius=radius,
        fill=(14, 18, 29, 255),
        outline=(107, 51, 210, 255),
        width=max(2, int(size * 0.032)),
    )

    # Inner glowing purple diagonal badge
    cx, cy = size // 2, size // 2
    r_inner = int(size * 0.34)
    draw.ellipse(
        [cx - r_inner, cy - r_inner, cx + r_inner, cy + r_inner],
        fill=(107, 51, 210, 52),
    )

    # Stylized isometric shipping crate base (Kirino Purple)
    bx = int(size * 0.27)
    by = int(size * 0.56)
    bw = int(size * 0.46)
    bh = int(size * 0.25)
    draw.rounded_rectangle(
        [bx, by, bx + bw, by + bh],
        radius=int(size * 0.055),
        fill=(107, 51, 210, 255),
        outline=(167, 139, 250, 255),
        width=max(2, int(size * 0.018)),
    )

    # Crate tape stripe
    tx = int(size * 0.46)
    draw.rectangle(
        [tx, by + int(size * 0.02), tx + int(size * 0.08), by + bh - int(size * 0.02)],
        fill=(167, 139, 250, 140),
    )

    # Upward launch arrow (KirinoLoot Mint #2edba8) emerging from the crate
    arrow_pts = [
        (cx, int(size * 0.17)),
        (int(size * 0.69), int(size * 0.41)),
        (int(size * 0.575), int(size * 0.41)),
        (int(size * 0.575), int(size * 0.63)),
        (int(size * 0.425), int(size * 0.63)),
        (int(size * 0.425), int(size * 0.41)),
        (int(size * 0.31), int(size * 0.41)),
    ]
    draw.polygon(arrow_pts, fill=(46, 219, 168, 255))

    # Subtle sparkle dot at top-right
    sr = int(size * 0.032)
    sx, sy = int(size * 0.76), int(size * 0.24)
    draw.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=(167, 139, 250, 255))
    return img


def write_icns(master: Image.Image, out_path: str) -> None:
    chunks = []
    for ostype, dim in [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512)]:
        from io import BytesIO
        buf = BytesIO()
        master.resize((dim, dim), Image.Resampling.LANCZOS).save(buf, format="PNG")
        data = buf.getvalue()
        chunks.append(ostype + struct.pack(">I", len(data) + 8) + data)
    body = b"".join(chunks)
    with open(out_path, "wb") as f:
        f.write(b"icns" + struct.pack(">I", len(body) + 8) + body)


def main() -> None:
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    master = render_master(1024)

    ext_dir = os.path.join(root, "extension", "icons")
    os.makedirs(ext_dir, exist_ok=True)
    for sz in (16, 48, 128):
        master.resize((sz, sz), Image.Resampling.LANCZOS).save(
            os.path.join(ext_dir, f"icon-{sz}.png")
        )

    tauri_dir = os.path.join(root, "apps", "desktop", "src-tauri", "icons")
    os.makedirs(tauri_dir, exist_ok=True)
    for name, sz in [("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256), ("icon.png", 512)]:
        master.resize((sz, sz), Image.Resampling.LANCZOS).save(os.path.join(tauri_dir, name))

    master.save(
        os.path.join(tauri_dir, "icon.ico"),
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    write_icns(master, os.path.join(tauri_dir, "icon.icns"))

    pub_dir = os.path.join(root, "apps", "desktop", "public")
    os.makedirs(pub_dir, exist_ok=True)
    master.resize((256, 256), Image.Resampling.LANCZOS).save(os.path.join(pub_dir, "logo.png"))
    print("Generated Kirino Ship icons cleanly.")


if __name__ == "__main__":
    main()
