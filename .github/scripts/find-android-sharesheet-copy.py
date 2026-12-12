#!/usr/bin/env python3
"""Find Android Sharesheet's Copy action in a UIAutomator dump."""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


BOUNDS = re.compile(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]")


def copy_action_coordinates(xml_text):
    root = ET.fromstring(xml_text)
    candidates = []
    for node in root.iter("node"):
        label = " ".join(
            (node.attrib.get("text", ""), node.attrib.get("content-desc", ""))
        ).strip().lower()
        if not label.startswith("copy") and not label.startswith("copiar"):
            continue
        match = BOUNDS.fullmatch(node.attrib.get("bounds", ""))
        if not match:
            continue
        left, top, right, bottom = (int(value) for value in match.groups())
        candidates.append(
            (
                (right - left) * (bottom - top),
                (left + right) // 2,
                (top + bottom) // 2,
            )
        )
    if not candidates:
        raise ValueError("Android Sharesheet Copy action was not found in the UI hierarchy")
    _, center_x, center_y = min(candidates)
    return center_x, center_y


def main():
    if len(sys.argv) != 2:
        raise ValueError("usage: find-android-sharesheet-copy.py UIAUTOMATOR_XML")
    x, y = copy_action_coordinates(Path(sys.argv[1]).read_text(encoding="utf-8"))
    print(x, y)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, ET.ParseError) as error:
        print(f"Makepad screenshot validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
