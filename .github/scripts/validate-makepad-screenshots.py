#!/usr/bin/env python3
"""Reject blank Makepad smoke screenshots and verify each navigation tap changes the UI."""

import hashlib
import struct
import sys
import zlib

HOME_CARD_MIN_PIXELS = 50_000


def read_png(path):
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: not a PNG image")
    offset = 8
    compressed = bytearray()
    width = height = color_type = bit_depth = None
    while offset < len(data):
        length = struct.unpack_from(">I", data, offset)[0]
        chunk_type = data[offset + 4 : offset + 8]
        chunk = data[offset + 8 : offset + 8 + length]
        offset += 12 + length
        if chunk_type == b"IHDR":
            width, height, bit_depth, color_type, compression, filtering, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if bit_depth != 8 or color_type not in (2, 6) or interlace != 0:
                raise ValueError(f"{path}: unsupported PNG format")
        elif chunk_type == b"IDAT":
            compressed.extend(chunk)
        elif chunk_type == b"IEND":
            break
    if width is None:
        raise ValueError(f"{path}: missing PNG header")

    channels = 3 if color_type == 2 else 4
    stride = width * channels
    raw = zlib.decompress(compressed)
    previous = bytearray(stride)
    pixels = bytearray()
    cursor = 0

    def paeth(left, above, upper_left):
        estimate = left + above - upper_left
        distances = (abs(estimate - left), abs(estimate - above), abs(estimate - upper_left))
        return (left, above, upper_left)[distances.index(min(distances))]

    for _ in range(height):
        filter_type = raw[cursor]
        cursor += 1
        row = bytearray(raw[cursor : cursor + stride])
        cursor += stride
        for index in range(stride):
            left = row[index - channels] if index >= channels else 0
            above = previous[index]
            upper_left = previous[index - channels] if index >= channels else 0
            if filter_type == 1:
                row[index] = (row[index] + left) & 255
            elif filter_type == 2:
                row[index] = (row[index] + above) & 255
            elif filter_type == 3:
                row[index] = (row[index] + ((left + above) // 2)) & 255
            elif filter_type == 4:
                row[index] = (row[index] + paeth(left, above, upper_left)) & 255
            elif filter_type != 0:
                raise ValueError(f"{path}: unsupported PNG filter {filter_type}")
        pixels.extend(row)
        previous = row
    return width, height, channels, pixels


def visual_summary(path):
    width, height, channels, pixels = read_png(path)
    if width < 320 or height < 600:
        raise ValueError(f"{path}: screenshot is too small ({width}x{height})")
    visible = 0
    brand_card = 0
    for index in range(0, len(pixels), channels):
        red, green, blue = pixels[index : index + 3]
        if max(red, green, blue) > 30:
            visible += 1
        if abs(red - 0) <= 8 and abs(green - 91) <= 8 and abs(blue - 150) <= 8:
            brand_card += 1
    total = width * height
    if visible < total // 5:
        raise ValueError(f"{path}: screen appears blank ({visible}/{total} visible pixels)")
    return hashlib.sha256(pixels).hexdigest(), brand_card


def check_login_webview(path):
    width, height, channels, pixels = read_png(path)
    x_start = width // 10
    x_end = width * 9 // 10
    y_start = height * 3 // 100
    y_end = height * 15 // 100
    blue_pixels = 0
    for y in range(y_start, y_end):
        for x in range(x_start, x_end):
            index = (y * width + x) * channels
            red, green, blue = pixels[index : index + 3]
            if red <= 16 and abs(green - 91) <= 16 and abs(blue - 150) <= 16:
                blue_pixels += 1
    if blue_pixels < 5_000:
        raise ValueError(
            f"{path}: official login WebView toolbar was not visible ({blue_pixels} blue pixels)"
        )
    print("Official SUAP login WebView opened and rendered its toolbar.")


def check_scroll_changed(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("scroll screenshots have different dimensions or color formats")

    width, height, channels, before_pixels = before
    _, _, _, after_pixels = after
    # Ignore Android's status and navigation bars so the test measures app
    # content movement rather than a clock or system-bar animation.
    start = (height // 10) * width * channels
    end = (height * 85 // 100) * width * channels
    before_content = before_pixels[start:end]
    after_content = after_pixels[start:end]
    changed_bytes = sum(a != b for a, b in zip(before_content, after_content))
    minimum_changed_bytes = len(before_content) // 200
    if changed_bytes < minimum_changed_bytes:
        raise ValueError(
            "vertical swipe did not move enough app content "
            f"({changed_bytes} changed bytes; expected at least {minimum_changed_bytes})"
        )
    print("Vertical scroll screenshot check passed: app content moved.")


def main(paths):
    if len(paths) == 2 and paths[0] == "--check-nonblank":
        visual_summary(paths[1])
        return
    if len(paths) == 2 and paths[0] == "--check-login-webview":
        check_login_webview(paths[1])
        return
    if len(paths) == 3 and paths[0] == "--check-scroll":
        check_scroll_changed(paths[1], paths[2])
        return
    if len(paths) != 5:
        raise ValueError("expected the home image followed by screenshots of all four tabs")
    summaries = [visual_summary(path) for path in paths]
    if summaries[0][1] < HOME_CARD_MIN_PIXELS:
        raise ValueError("home screen did not render its expected SUAP blue dashboard card")
    # Paths are passed in tab order: initial home, home-after-tap, bulletin,
    # schedule, and notices. The final home tap must restore the dashboard.
    if summaries[1][1] < HOME_CARD_MIN_PIXELS:
        raise ValueError("tapping the home tab did not restore the dashboard")
    content_tabs = summaries[2:]
    if any(brand_card >= HOME_CARD_MIN_PIXELS for _, brand_card in content_tabs):
        raise ValueError("a content tab tap left the dashboard visible")
    if len({digest for digest, _ in content_tabs}) != len(content_tabs):
        raise ValueError("one or more content tabs rendered the same screen")
    if any(digest == summaries[0][0] for digest, _ in content_tabs):
        raise ValueError("one or more content tabs did not change the rendered screen")
    print("Makepad smoke screenshots passed: dashboard rendered and all four tabs changed the screen.")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (OSError, ValueError, zlib.error) as error:
        print(f"Makepad screenshot validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
