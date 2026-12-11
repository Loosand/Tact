#!/usr/bin/env python3
"""Generate a 512x512 macOS squircle mechanical-keycap icon PNG using Python stdlib only."""

from __future__ import annotations

import math
import struct
import sys
import zlib
from pathlib import Path

SIZE = 512


def sd_rounded_box(px: float, py: float, cx: float, cy: float, hx: float, hy: float, r: float) -> float:
    dx = abs(px - cx) - (hx - r)
    dy = abs(py - cy) - (hy - r)
    ox = dx if dx > 0.0 else 0.0
    oy = dy if dy > 0.0 else 0.0
    inside = dx if dx > dy else dy
    if inside > 0.0:
        inside = 0.0
    return math.hypot(ox, oy) + inside - r


def clamp01(v: float) -> float:
    return 0.0 if v < 0.0 else (1.0 if v > 1.0 else v)


def smoothstep(edge0: float, edge1: float, x: float) -> float:
    t = clamp01((x - edge0) / (edge1 - edge0))
    return t * t * (3.0 - 2.0 * t)


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def blend(dst_r: float, dst_g: float, dst_b: float, dst_a: float, src_r: float, src_g: float, src_b: float, src_a: float) -> tuple[float, float, float, float]:
    out_a = src_a + dst_a * (1.0 - src_a)
    if out_a <= 1e-6:
        return (0.0, 0.0, 0.0, 0.0)
    out_r = (src_r * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a
    out_g = (src_g * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a
    out_b = (src_b * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a
    return (out_r, out_g, out_b, out_a)


def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def render_icon(out_path: Path) -> None:
    raw = bytearray()
    for y in range(SIZE):
        raw.append(0)  # PNG filter type 0 (None)
        fy = float(y) + 0.5
        t_y = fy / SIZE
        for x in range(SIZE):
            fx = float(x) + 0.5
            r, g, b, a = 0.0, 0.0, 0.0, 0.0

            # Soft ambient drop shadow beneath keycap housing
            sd_shadow = sd_rounded_box(fx, fy, 256.0, 266.0, 206.0, 206.0, 96.0)
            if sd_shadow < 24.0:
                sh_a = 0.42 * (1.0 - smoothstep(-6.0, 24.0, sd_shadow))
                r, g, b, a = blend(r, g, b, a, 0.0, 0.0, 0.0, sh_a)

            # Outer anodized keycap housing
            sd_outer = sd_rounded_box(fx, fy, 256.0, 254.0, 206.0, 206.0, 96.0)
            outer_cov = clamp01(0.75 - sd_outer)
            if outer_cov > 0.0:
                grad = clamp01((fy - 48.0) / 412.0)
                base_r = lerp(36.0, 17.0, grad)
                base_g = lerp(40.0, 19.0, grad)
                base_b = lerp(49.0, 25.0, grad)

                # Crisp top rim bevel highlight
                if -3.0 < sd_outer <= 0.5 and fy < 260.0:
                    rim = (1.0 - smoothstep(0.0, 3.0, abs(sd_outer + 1.0))) * (1.0 - smoothstep(140.0, 260.0, fy))
                    base_r = lerp(base_r, 82.0, rim * 0.65)
                    base_g = lerp(base_g, 90.0, rim * 0.65)
                    base_b = lerp(base_b, 106.0, rim * 0.65)

                r, g, b, a = blend(r, g, b, a, base_r, base_g, base_b, outer_cov)

                # Subtle inner well shadow around the sculpted keycap dish
                sd_dish = sd_rounded_box(fx, fy, 256.0, 240.0, 154.0, 146.0, 64.0)
                if -2.0 < sd_dish < 14.0:
                    well_a = 0.45 * (1.0 - smoothstep(0.0, 14.0, max(sd_dish, 0.0)))
                    r, g, b, a = blend(r, g, b, a, 8.0, 10.0, 14.0, well_a)

                # Inner sculpted PBT keycap dish
                dish_cov = clamp01(0.75 - sd_dish)
                if dish_cov > 0.0:
                    d_grad = clamp01((fy - 94.0) / 292.0)
                    dish_r = lerp(50.0, 31.0, d_grad)
                    dish_g = lerp(55.0, 35.0, d_grad)
                    dish_b = lerp(66.0, 44.0, d_grad)

                    if -2.5 < sd_dish <= 0.5:
                        bevel = 1.0 - smoothstep(0.0, 2.2, abs(sd_dish + 1.0))
                        dish_r = lerp(dish_r, 84.0, bevel * 0.45)
                        dish_g = lerp(dish_g, 92.0, bevel * 0.45)
                        dish_b = lerp(dish_b, 108.0, bevel * 0.45)

                    r, g, b, a = blend(r, g, b, a, dish_r, dish_g, dish_b, dish_cov)

                    # Crisp geometric "T" keycap legend
                    sd_top_bar = sd_rounded_box(fx, fy, 256.0, 180.0, 70.0, 17.0, 7.0)
                    sd_stem = sd_rounded_box(fx, fy, 256.0, 236.0, 18.0, 56.0, 7.0)
                    sd_t = sd_top_bar if sd_top_bar < sd_stem else sd_stem
                    t_cov = clamp01(0.75 - sd_t)
                    if t_cov > 0.0:
                        r, g, b, a = blend(r, g, b, a, 244.0, 245.0, 247.0, t_cov * 0.96)

                    # Warm amber tactile dot below the "T"
                    dist_dot = math.hypot(fx - 256.0, fy - 332.0)
                    if dist_dot < 36.0:
                        glow_a = 0.28 * (1.0 - smoothstep(10.0, 36.0, dist_dot))
                        r, g, b, a = blend(r, g, b, a, 245.0, 158.0, 11.0, glow_a)
                    dot_cov = clamp01(13.5 - dist_dot + 0.75)
                    if dot_cov > 0.0:
                        r, g, b, a = blend(r, g, b, a, 245.0, 162.0, 20.0, dot_cov)

            _ = t_y
            raw.append(int(round(clamp01(r / 255.0) * 255.0)))
            raw.append(int(round(clamp01(g / 255.0) * 255.0)))
            raw.append(int(round(clamp01(b / 255.0) * 255.0)))
            raw.append(int(round(clamp01(a) * 255.0)))

    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    png_data = b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", idat) + png_chunk(b"IEND", b"")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(png_data)


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: generate-icon.py <output.png>", file=sys.stderr)
        return 1
    render_icon(Path(sys.argv[1]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
