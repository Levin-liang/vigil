#!/usr/bin/env python3
"""Generate Vigil app icon, .icns and macOS template tray icons."""
import math
import os
import re
import subprocess
import tempfile

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ICONS = os.path.join(ROOT, "src-tauri", "icons")

OUTER = (
    "M12 3.2c1.7 3 .9 4.9-.2 6.4-.5.7-1 1.5-1 2.5 0 1.2.9 2.1 2 2.1 "
    "1.4 0 2.4-1.2 2.4-2.7 2.6 1.9 3.8 3.8 3.8 5.8 0 3.5-3 6.3-7 6.3"
    "S5 20.8 5 17.3c0-3.7 2.3-6 4.2-8 1.4-1.5 2.4-3.3 2.8-6.1Z"
)
INNER = (
    "M12 19.3c-1.3 0-2.2-1-2.2-2.3 0-1 .5-1.8 1.3-2.6.7.8 1.2 1.5 1.2 2.5 "
    "0 .3-.1.6-.1.8"
)

TOKEN = r"[MmCcSsZz]|-?\d*\.?\d+"
NUMBER = r"-?\d*\.?\d+"


def cubic(p0, p1, p2, p3, steps=24):
    out = []
    for i in range(1, steps + 1):
        t = i / steps
        mt = 1 - t
        x = mt ** 3 * p0[0] + 3 * mt * mt * t * p1[0] + 3 * mt * t * t * p2[0] + t ** 3 * p3[0]
        y = mt ** 3 * p0[1] + 3 * mt * mt * t * p1[1] + 3 * mt * t * t * p2[1] + t ** 3 * p3[1]
        out.append((x, y))
    return out


def is_command(token):
    return token in ("M", "m", "C", "c", "S", "s", "Z", "z")


def parse_path(d):
    tokens = re.findall(TOKEN, d)
    i = 0
    current = (0.0, 0.0)
    start = current
    prev_ctrl = None
    points = []
    closed = False

    while i < len(tokens):
        cmd = tokens[i]
        i += 1
        if cmd in ("M", "m"):
            x, y = float(tokens[i]), float(tokens[i + 1])
            i += 2
            current = (current[0] + x, current[1] + y) if cmd == "m" else (x, y)
            start = current
            points.append(current)
            prev_ctrl = None
        elif cmd in ("C", "c"):
            while i + 5 < len(tokens) and not is_command(tokens[i]):
                x1, y1, x2, y2, x, y = map(float, tokens[i:i + 6])
                i += 6
                p0 = current
                if cmd == "c":
                    p1 = (p0[0] + x1, p0[1] + y1)
                    p2 = (p0[0] + x2, p0[1] + y2)
                    p3 = (p0[0] + x, p0[1] + y)
                else:
                    p1 = (x1, y1)
                    p2 = (x2, y2)
                    p3 = (x, y)
                points.extend(cubic(p0, p1, p2, p3))
                current = p3
                prev_ctrl = p2
        elif cmd in ("S", "s"):
            while i + 3 < len(tokens) and not is_command(tokens[i]):
                x2, y2, x, y = map(float, tokens[i:i + 4])
                i += 4
                p0 = current
                if prev_ctrl is None:
                    p1 = p0
                else:
                    p1 = (2 * p0[0] - prev_ctrl[0], 2 * p0[1] - prev_ctrl[1])
                if cmd == "s":
                    p2 = (p0[0] + x2, p0[1] + y2)
                    p3 = (p0[0] + x, p0[1] + y)
                else:
                    p2 = (x2, y2)
                    p3 = (x, y)
                points.extend(cubic(p0, p1, p2, p3))
                current = p3
                prev_ctrl = p2
        elif cmd in ("Z", "z"):
            closed = True
            points.append(start)
            current = start
            prev_ctrl = None
        else:
            raise ValueError(f"unsupported path command {cmd}")
    return points, closed


def transform(points, scale, dx, dy):
    return [(x * scale + dx, y * scale + dy) for x, y in points]


def draw_flame(img, path, scale, dx, dy, color, stroke=None):
    pts, closed = parse_path(path)
    pts = transform(pts, scale, dx, dy)
    draw = ImageDraw.Draw(img)
    if stroke is not None:
        draw.line(pts, fill=color, width=max(1, int(round(stroke))), joint="curve")
        if closed:
            draw.line([pts[-1], pts[0]], fill=color, width=max(1, int(round(stroke))), joint="curve")
    else:
        draw.polygon(pts, fill=color)


def make_tray(filled: bool, alert: bool, color=(0, 0, 0, 255)):
    scale = 4
    canvas = 18 * scale
    img = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    s = 0.66 * scale
    dx = (canvas - 24 * s) / 2
    dy = (canvas - 24 * s) / 2 + 0.5 * scale
    if filled:
        draw_flame(img, OUTER, s, dx, dy, color)
        draw_flame(img, INNER, s, dx, dy, color)
    else:
        draw_flame(img, OUTER, s, dx, dy, color, stroke=1.5 * s)
    if alert:
        d = ImageDraw.Draw(img)
        cx = canvas - 6 * scale / 2
        cy = 6 * scale / 2
        # transparent gap so the dot stays legible when it overlaps the flame
        d.ellipse(
            [cx - 3.6 * scale, cy - 3.6 * scale, cx + 3.6 * scale, cy + 3.6 * scale],
            fill=(0, 0, 0, 0),
        )
        d.ellipse(
            [cx - 2 * scale, cy - 2 * scale, cx + 2 * scale, cy + 2 * scale],
            fill=color,
        )
    img = img.resize((canvas // 2, canvas // 2), Image.LANCZOS)
    return img


def vertical_gradient(width, height, stops):
    img = Image.new("RGB", (1, height))
    px = img.load()
    for y in range(height):
        t = y / max(1, height - 1)
        c0, c1, pos = stops[0], stops[1], stops[1][3]
        if t > pos:
            for a, b in zip(stops, stops[1:]):
                if a[3] <= t <= b[3]:
                    c0, c1 = a, b
                    break
        span = max(1e-6, c1[3] - c0[3])
        k = (t - c0[3]) / span
        c = tuple(int(c0[i] + (c1[i] - c0[i]) * k) for i in range(3))
        px[0, y] = c
    return img.resize((width, height))


def squircle_mask(size, inset, n=5.0):
    mask = Image.new("L", (size, size), 0)
    px = mask.load()
    cx = cy = size / 2
    half = (size - inset * 2) / 2
    for y in range(size):
        for x in range(size):
            nx = abs((x + 0.5 - cx) / half)
            ny = abs((y + 0.5 - cy) / half)
            if nx ** n + ny ** n <= 1:
                px[x, y] = 255
    return mask


def make_app_icon():
    size = 1024
    S = 2
    big = size * S
    stops = [
        (30, 32, 38, 0.0),
        (16, 17, 21, 0.62),
        (11, 12, 14, 1.0),
    ]
    bg = vertical_gradient(big, big, stops).convert("RGBA")

    glow = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    cx, cy = big * 0.5, big * 0.46
    radius = big * 0.44
    for r in range(int(radius), 0, -2):
        k = r / radius
        alpha = int(46 * (1 - k) ** 2)
        gd.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(240, 165, 92, alpha))
    glow = glow.filter(ImageFilter.GaussianBlur(big * 0.02))
    bg.alpha_composite(glow)

    flame_scale = big * 0.0225
    ox = big * 0.5 - 12 * flame_scale
    oy = big * 0.27 - 3.2 * flame_scale
    outer = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    draw_flame(outer, OUTER, flame_scale, ox, oy, (240, 165, 92, 255))
    inner = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    draw_flame(inner, INNER, flame_scale, ox, oy, (255, 243, 223, 255))
    bg.alpha_composite(outer)
    bg.alpha_composite(inner)

    d = ImageDraw.Draw(bg)
    seat_y = big * 0.73
    seat_w = big * 0.10
    d.rounded_rectangle(
        [big * 0.5 - seat_w, seat_y, big * 0.5 + seat_w, seat_y + big * 0.008],
        radius=big * 0.004,
        fill=(58, 62, 69, 255),
    )

    mask = squircle_mask(big, int(big * 0.038), n=5.0)
    bg.putalpha(mask)

    ring = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    rd = ImageDraw.Draw(ring)
    inset = int(big * 0.062)
    rd.rounded_rectangle(
        [inset, inset, big - inset, big - inset],
        radius=int(big * 0.19),
        outline=(233, 161, 92, 78),
        width=int(big * 0.004),
    )
    bg.alpha_composite(ring.filter(ImageFilter.GaussianBlur(big * 0.002)))

    return bg.resize((size, size), Image.LANCZOS)


def main():
    os.makedirs(ICONS, exist_ok=True)
    make_tray(False, False).save(os.path.join(ICONS, "tray-idle.png"))
    make_tray(True, False).save(os.path.join(ICONS, "tray-active.png"))
    make_tray(True, True).save(os.path.join(ICONS, "tray-alert.png"))

    # Windows 托盘不做模板着色，需要自带颜色才能在深色任务栏上看清。
    make_tray(False, False, color=(166, 171, 180, 255)).save(
        os.path.join(ICONS, "tray-win-idle.png")
    )
    make_tray(True, False, color=(230, 159, 92, 255)).save(
        os.path.join(ICONS, "tray-win-active.png")
    )
    make_tray(True, True, color=(224, 92, 92, 255)).save(
        os.path.join(ICONS, "tray-win-alert.png")
    )

    app = make_app_icon()
    app.save(os.path.join(ICONS, "icon.png"))
    app.save(os.path.join(ICONS, "128x128@2x.png"))
    app.resize((128, 128), Image.LANCZOS).save(os.path.join(ICONS, "128x128.png"))
    app.resize((32, 32), Image.LANCZOS).save(os.path.join(ICONS, "32x32.png"))
    app.save(
        os.path.join(ICONS, "icon.ico"),
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    iconset = tempfile.mkdtemp(suffix=".iconset")
    for base in (16, 32, 128, 256, 512):
        app.resize((base, base), Image.LANCZOS).save(os.path.join(iconset, f"icon_{base}x{base}.png"))
        app.resize((base * 2, base * 2), Image.LANCZOS).save(
            os.path.join(iconset, f"icon_{base}x{base}@2x.png")
        )
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", os.path.join(ICONS, "icon.icns")], check=True)
    print("icons written to", ICONS)


if __name__ == "__main__":
    main()
