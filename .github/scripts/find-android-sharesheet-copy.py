#!/usr/bin/env python3
"""Find Android Sharesheet's Copy action in a UIAutomator dump."""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


BOUNDS = re.compile(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]")


def _coordinates(node, description):
    match = BOUNDS.fullmatch(node.attrib.get("bounds", ""))
    if not match:
        raise ValueError(f"Android Sharesheet {description} has no bounds")
    left, top, right, bottom = (int(value) for value in match.groups())
    return (left + right) // 2, (top + bottom) // 2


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


def confirm_once_coordinates(xml_text):
    root = ET.fromstring(xml_text)
    for node in root.iter("node"):
        if node.attrib.get("resource-id", "").endswith("/button_once"):
            if node.attrib.get("enabled") != "true":
                raise ValueError("Android Sharesheet one-time copy confirmation is disabled")
            return _coordinates(node, "one-time copy confirmation")
    raise ValueError("Android Sharesheet one-time copy confirmation was not found")


def main():
    if len(sys.argv) not in (2, 3):
        raise ValueError(
            "usage: find-android-sharesheet-copy.py UIAUTOMATOR_XML [--confirm-once]"
        )
    xml_text = Path(sys.argv[1]).read_text(encoding="utf-8")
    if len(sys.argv) == 3:
        if sys.argv[2] != "--confirm-once":
            raise ValueError(f"unknown option: {sys.argv[2]}")
        x, y = confirm_once_coordinates(xml_text)
    else:
        x, y = copy_action_coordinates(xml_text)
    print(x, y)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, ET.ParseError) as error:
        print(f"Makepad screenshot validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
