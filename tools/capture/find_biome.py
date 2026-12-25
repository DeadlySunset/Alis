#!/usr/bin/env python3
"""Find a spot well inside a biome on a worldgen_preview biome.png.

  python3 tools/capture/find_biome.py biome.png FROM_CHUNK_X FROM_CHUNK_Z RRGGBB

Prints block x,z of the pixel of that colour closest to the world origin among pixels whose
whole 9-block neighbourhood is the same biome (one pixel = one block column).
"""
import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    pos, chunks, width, height, ctype = 8, b"", 0, 0, 0
    while pos < len(data):
        n = struct.unpack(">I", data[pos:pos + 4])[0]
        kind = data[pos + 4:pos + 8]
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            width, height, _, ctype = struct.unpack(">IIBB", body[:10])
        elif kind == b"IDAT":
            chunks += body
        pos += 12 + n
    bpp = {2: 3, 6: 4}[ctype]
    raw = zlib.decompress(chunks)
    rows, prev, stride = [], bytearray(width * bpp), width * bpp
    for y in range(height):
        f = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line)
        prev = line
    return width, height, bpp, rows


def main():
    path, cx, cz, hexcol = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4].lstrip("#")
    target = tuple(int(hexcol[i:i + 2], 16) for i in (0, 2, 4))
    w, h, bpp, rows = read_png(path)
    px = lambda x, y: tuple(rows[y][x * bpp:x * bpp + 3])
    ox, oz = cx * 16, cz * 16
    best, count = None, 0
    for y in range(4, h - 4, 2):
        for x in range(4, w - 4, 2):
            if px(x, y) != target:
                continue
            count += 1
            if all(px(x + dx, y + dy) == target for dx in (-4, 0, 4) for dy in (-4, 0, 4)):
                bx, bz = ox + x, oz + y
                d = bx * bx + bz * bz
                if best is None or d < best[0]:
                    best = (d, bx, bz)
    if best is None:
        print(f"none ({count} samples of #{hexcol})")
        sys.exit(1)
    print(f"{best[1]},{best[2]}  distance {int(best[0] ** 0.5)}  samples {count}")


if __name__ == "__main__":
    main()
