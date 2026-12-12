#!/usr/bin/env python3
"""Resolve the Makepad app activity, falling back to its verified manifest."""

from __future__ import annotations

import argparse
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ANDROID_NS = "{http://schemas.android.com/apk/res/android}"


def resolve_launcher(manifest_path: Path, package_name: str, resolver_output: str) -> str | None:
    for line in resolver_output.splitlines():
        component = line.strip().replace("\r", "")
        if component.startswith(package_name + "/") and re.fullmatch(
            r"[A-Za-z0-9_.]+/[A-Za-z0-9_.$]+", component
        ):
            return component

    root = ET.parse(manifest_path).getroot()
    for activity in root.iter():
        if activity.tag.rsplit("}", 1)[-1] != "activity":
            continue
        has_launcher_filter = False
        for intent_filter in activity:
            if intent_filter.tag.rsplit("}", 1)[-1] != "intent-filter":
                continue
            actions = {
                node.attrib.get(ANDROID_NS + "name", "")
                for node in intent_filter
                if node.tag.rsplit("}", 1)[-1] == "action"
            }
            categories = {
                node.attrib.get(ANDROID_NS + "name", "")
                for node in intent_filter
                if node.tag.rsplit("}", 1)[-1] == "category"
            }
            if (
                "android.intent.action.MAIN" in actions
                and "android.intent.category.LAUNCHER" in categories
            ):
                has_launcher_filter = True
                break
        if has_launcher_filter and activity.attrib.get(ANDROID_NS + "exported") == "true":
            name = activity.attrib.get(ANDROID_NS + "name", "")
            if name:
                return f"{package_name}/{name}"
    return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("manifest", type=Path)
    parser.add_argument("package")
    parser.add_argument("resolver_output")
    args = parser.parse_args()
    component = resolve_launcher(args.manifest, args.package, args.resolver_output)
    if component:
        print(component)
        return 0
    print("No exported MAIN/LAUNCHER activity was found.", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
