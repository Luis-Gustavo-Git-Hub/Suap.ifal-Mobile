#!/usr/bin/env python3
"""Check Makepad dashboard rendering, profile privacy, login, scrolling, and navigation."""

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
    today_card = 0
    for index in range(0, len(pixels), channels):
        red, green, blue = pixels[index : index + 3]
        if max(red, green, blue) > 30:
            visible += 1
        if abs(red - 226) <= 8 and abs(green - 238) <= 8 and abs(blue - 233) <= 8:
            today_card += 1
    total = width * height
    if visible < total // 5:
        raise ValueError(f"{path}: screen appears blank ({visible}/{total} visible pixels)")
    return hashlib.sha256(pixels).hexdigest(), today_card


def check_login_webview(path, service="SUAP"):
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
    print(f"Official {service} login WebView opened and rendered its toolbar.")


def check_profile_entry(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("profile screenshots have different dimensions or color formats")
    before_pixels = before[3]
    after_pixels = after[3]
    changed = sum(
        before_pixels[index : index + 3] != after_pixels[index : index + 3]
        for index in range(0, len(before_pixels), before[2])
    )
    minimum_changed = before[0] * before[1] // 100
    if changed < minimum_changed:
        raise ValueError(
            "tapping the dashboard account button did not open the Profile tab "
            f"({changed} changed pixels; expected at least {minimum_changed})"
        )
    _, profile_home_card = visual_summary(after_path)
    if profile_home_card >= HOME_CARD_MIN_PIXELS:
        raise ValueError("dashboard account button left the dashboard visible")
    print("Dashboard account shortcut opened the Profile tab.")


def find_profile_credential_controls_from_pixels(width, height, channels, pixels):
    def bands(color, tolerance, minimum_row_fraction, minimum_height_fraction, maximum_height_fraction):
        first_y = height // 10
        last_y = height * 85 // 100
        row_counts = {}
        x_start = width // 20
        x_end = width * 19 // 20
        for y in range(first_y, last_y):
            count = 0
            for x in range(x_start, x_end):
                index = (y * width + x) * channels
                if all(abs(pixels[index + channel] - color[channel]) <= tolerance for channel in range(3)):
                    count += 1
            row_counts[y] = count

        active = [
            y
            for y, count in row_counts.items()
            if count >= width * minimum_row_fraction
        ]
        groups = []
        if not active:
            return groups
        start = previous = active[0]
        for y in active[1:]:
            if y - previous > 3:
                groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
                start = y
            previous = y
        groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
        minimum_height = max(4, int(height * minimum_height_fraction))
        maximum_height = max(minimum_height, int(height * maximum_height_fraction))
        return [
            group
            for group in groups
            if minimum_height <= group[1] - group[0] + 1 <= maximum_height
        ]

    input_bands = bands((241, 245, 248), 2, 0.40, 0.01, 0.10)
    button_bands = bands((0, 91, 150), 4, 0.45, 0.01, 0.10)
    if not button_bands:
        raise ValueError("the Profile save button was not found in the screenshot")
    button = max(button_bands, key=lambda group: (group[1] - group[0] + 1) * group[2])
    fields = [group for group in input_bands if group[1] < button[0]]
    if len(fields) < 2:
        raise ValueError(
            f"expected two visible SUAP credential inputs above the save button; found {len(fields)}"
        )
    username, password = fields[-2:]
    center_x = width // 2
    return (
        center_x,
        (username[0] + username[1]) // 2,
        center_x,
        (password[0] + password[1]) // 2,
        center_x,
        (button[0] + button[1]) // 2,
    )


def find_profile_credential_controls(path):
    return find_profile_credential_controls_from_pixels(*read_png(path))


def find_profile_quick_action_bands(width, height, channels, pixels):
    x_start = width // 20
    x_end = width * 19 // 20
    first_y = height // 10
    last_y = height * 85 // 100
    row_counts = {}
    for y in range(first_y, last_y):
        count = 0
        for x in range(x_start, x_end):
            index = (y * width + x) * channels
            if all(
                abs(pixels[index + channel] - color) <= 3
                for channel, color in enumerate((234, 242, 247))
            ):
                count += 1
        row_counts[y] = count

    active = [y for y, count in row_counts.items() if count >= width * 0.45]
    if not active:
        return []
    groups = []
    start = previous = active[0]
    for y in active[1:]:
        if y - previous > 3:
            groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
            start = y
        previous = y
    groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
    minimum_height = max(4, int(height * 0.01))
    maximum_height = max(minimum_height, int(height * 0.10))
    buttons = [
        group
        for group in groups
        if minimum_height <= group[1] - group[0] + 1 <= maximum_height
    ]
    return buttons


def find_profile_primary_action_bands(width, height, channels, pixels):
    x_start = width // 20
    x_end = width * 19 // 20
    first_y = height // 10
    last_y = height * 85 // 100
    row_counts = {}
    for y in range(first_y, last_y):
        count = 0
        for x in range(x_start, x_end):
            index = (y * width + x) * channels
            if all(
                abs(pixels[index + channel] - color) <= 4
                for channel, color in enumerate((0, 91, 150))
            ):
                count += 1
        row_counts[y] = count

    active = [y for y, count in row_counts.items() if count >= width * 0.45]
    if not active:
        return []
    groups = []
    start = previous = active[0]
    for y in active[1:]:
        if y - previous > 3:
            groups.append(
                (start, previous, max(row_counts[row] for row in range(start, previous + 1)))
            )
            start = y
        previous = y
    groups.append(
        (start, previous, max(row_counts[row] for row in range(start, previous + 1)))
    )
    minimum_height = max(4, int(height * 0.01))
    maximum_height = max(minimum_height, int(height * 0.10))
    return [
        group
        for group in groups
        if minimum_height <= group[1] - group[0] + 1 <= maximum_height
    ]


def find_profile_official_login_button_from_pixels(width, height, channels, pixels):
    buttons = find_profile_quick_action_bands(width, height, channels, pixels)
    if not buttons:
        raise ValueError("the official SUAP action band was not found in the Profile screenshot")
    button = max(buttons, key=lambda group: (group[1] - group[0] + 1) * group[2])
    return width // 2, (button[0] + button[1]) // 2


def find_profile_official_login_button(path):
    return find_profile_official_login_button_from_pixels(*read_png(path))


def find_profile_sigaa_login_button_from_pixels(width, height, channels, pixels):
    quick_actions = find_profile_quick_action_bands(width, height, channels, pixels)
    primary_actions = find_profile_primary_action_bands(width, height, channels, pixels)
    candidates = []
    for action in quick_actions:
        action_y = (action[0] + action[1]) // 2
        if any(
            0 < action_y - (primary[0] + primary[1]) // 2 < height // 5
            for primary in primary_actions
        ):
            candidates.append(action)
    if not candidates:
        raise ValueError(
            "the SIGAA action band was not visible below its credential save button"
        )
    button = max(candidates, key=lambda group: (group[0] + group[1]) // 2)
    return width // 2, (button[0] + button[1]) // 2


def find_profile_sigaa_login_button(path):
    return find_profile_sigaa_login_button_from_pixels(*read_png(path))


def find_profile_sigaa_save_button_from_pixels(width, height, channels, pixels):
    buttons = find_profile_primary_action_bands(width, height, channels, pixels)
    if not buttons:
        raise ValueError("the SIGAA credential save button was not visible")
    button = max(buttons, key=lambda group: (group[0] + group[1]) // 2)
    return width // 2, (button[0] + button[1]) // 2


def find_profile_sigaa_save_button(path):
    return find_profile_sigaa_save_button_from_pixels(*read_png(path))


def find_profile_sigaa_credential_controls_from_pixels(width, height, channels, pixels):
    _, sigaa_login_y = find_profile_sigaa_login_button_from_pixels(
        width, height, channels, pixels
    )

    def bands(color, tolerance, minimum_row_fraction, minimum_height_fraction, maximum_height_fraction):
        first_y = height // 10
        last_y = height * 85 // 100
        row_counts = {}
        x_start = width // 20
        x_end = width * 19 // 20
        for y in range(first_y, last_y):
            count = 0
            for x in range(x_start, x_end):
                index = (y * width + x) * channels
                if all(abs(pixels[index + channel] - color[channel]) <= tolerance for channel in range(3)):
                    count += 1
            row_counts[y] = count

        active = [y for y, count in row_counts.items() if count >= width * minimum_row_fraction]
        groups = []
        if not active:
            return groups
        start = previous = active[0]
        for y in active[1:]:
            if y - previous > 3:
                groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
                start = y
            previous = y
        groups.append((start, previous, max(row_counts[row] for row in range(start, previous + 1))))
        minimum_height = max(4, int(height * minimum_height_fraction))
        maximum_height = max(minimum_height, int(height * maximum_height_fraction))
        return [
            group
            for group in groups
            if minimum_height <= group[1] - group[0] + 1 <= maximum_height
        ]

    inputs = bands((241, 245, 248), 2, 0.40, 0.01, 0.10)
    buttons = bands((0, 91, 150), 4, 0.45, 0.01, 0.10)
    sigaa_save_buttons = [
        group
        for group in buttons
        if 0 < sigaa_login_y - (group[0] + group[1]) // 2 < height // 5
    ]
    if not sigaa_save_buttons:
        raise ValueError("the SIGAA save button was not visible above the SIGAA login action")
    button = max(sigaa_save_buttons, key=lambda group: (group[0] + group[1]) // 2)
    fields = [group for group in inputs if group[1] < button[0]]
    if len(fields) < 2:
        raise ValueError("expected visible SIGAA username and password inputs above the save button")
    username, password = fields[-2:]
    center_x = width // 2
    return (
        center_x,
        (username[0] + username[1]) // 2,
        center_x,
        (password[0] + password[1]) // 2,
        center_x,
        (button[0] + button[1]) // 2,
    )


def find_profile_sigaa_credential_controls(path):
    return find_profile_sigaa_credential_controls_from_pixels(*read_png(path))


def check_profile_credentials_saved(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("profile credential screenshots have different dimensions or formats")
    before_pixels = before[3]
    after_pixels = after[3]
    changed = sum(
        before_pixels[index : index + 3] != after_pixels[index : index + 3]
        for index in range(0, len(before_pixels), before[2])
    )
    minimum_changed = before[0] * before[1] // 2_000
    if changed < minimum_changed:
        raise ValueError(
            "saving credentials did not change the visible saved state "
            f"({changed} changed pixels; expected at least {minimum_changed})"
        )
    visual_summary(after_path)
    print("Profile displayed the saved credentials state.")


def sigaa_saved_status_changed_pixels(width, height, channels, before_pixels, after_pixels, save_y):
    status_top = max(height // 10, save_y - height * 25 // 100)
    status_bottom = min(height * 85 // 100, save_y - height * 19 // 100)
    changed = 0
    for y in range(status_top, status_bottom):
        for x in range(width // 20, width * 19 // 20):
            index = (y * width + x) * channels
            if before_pixels[index : index + 3] != after_pixels[index : index + 3]:
                changed += 1
    return changed


def check_sigaa_credentials_saved(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("SIGAA credential screenshots have different dimensions or formats")
    _, save_y = find_profile_sigaa_save_button_from_pixels(*after[:3], after[3])
    changed = sigaa_saved_status_changed_pixels(
        after[0], after[1], after[2], before[3], after[3], save_y
    )
    if changed < 20:
        raise ValueError(
            "SIGAA saved-credentials status did not change above the save button "
            f"({changed} changed pixels; expected at least 20)"
        )
    visual_summary(after_path)
    print("Profile displayed the saved SIGAA credentials state.")


def credential_paste_changed_pixels(width, height, channels, before_pixels, after_pixels, center_x, center_y):
    x_start = max(0, width // 20)
    x_end = min(width, width * 4 // 5)
    y_radius = max(12, height // 100)
    y_start = max(0, center_y - y_radius)
    y_end = min(height, center_y + y_radius + 1)
    changed = 0
    for y in range(y_start, y_end):
        for x in range(x_start, x_end):
            index = (y * width + x) * channels
            if before_pixels[index : index + 3] != after_pixels[index : index + 3]:
                changed += 1
    return changed


def credential_paste_changed_span(
    width, height, channels, before_pixels, after_pixels, center_x, center_y
):
    x_start = max(0, width // 20)
    x_end = min(width, width * 4 // 5)
    y_radius = max(12, height // 100)
    y_start = max(0, center_y - y_radius)
    y_end = min(height, center_y + y_radius + 1)
    changed_columns = []
    for x in range(x_start, x_end):
        if any(
            before_pixels[(y * width + x) * channels : (y * width + x) * channels + 3]
            != after_pixels[(y * width + x) * channels : (y * width + x) * channels + 3]
            for y in range(y_start, y_end)
        ):
            changed_columns.append(x)
    if not changed_columns:
        return 0
    return changed_columns[-1] - changed_columns[0] + 1


def credential_paste_minimum_span(width):
    return max(40, width // 30)


def check_credential_paste(before_path, after_path, center_x, center_y):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("clipboard paste screenshots have different dimensions or formats")
    changed = credential_paste_changed_pixels(
        after[0], after[1], after[2], before[3], after[3], center_x, center_y
    )
    minimum_changed = max(100, after[0] * after[1] // 50_000)
    changed_span = credential_paste_changed_span(
        after[0], after[1], after[2], before[3], after[3], center_x, center_y
    )
    minimum_span = credential_paste_minimum_span(after[0])
    if changed < minimum_changed or changed_span < minimum_span:
        raise ValueError(
            "complete clipboard text did not appear in the selected credential field "
            f"({changed} changed pixels, {changed_span}px span; expected at least "
            f"{minimum_changed} pixels and {minimum_span}px span)"
        )
    print(
        "Clipboard paste changed the selected credential field "
        f"({changed} pixels, {changed_span}px span)."
    )


def check_profile_privacy(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("profile screenshots have different dimensions or color formats")
    before_pixels = before[3]
    after_pixels = after[3]
    changed = sum(
        before_pixels[index : index + 3] != after_pixels[index : index + 3]
        for index in range(0, len(before_pixels), before[2])
    )
    minimum_changed = max(200, before[0] * before[1] // 2_000)
    if changed < minimum_changed:
        raise ValueError(
            "tapping the profile privacy control did not change its visible state "
            f"({changed} changed pixels; expected at least {minimum_changed})"
        )
    print("Profile privacy control changed its visible state.")


def check_equivalent_screens(before_path, after_path):
    before = read_png(before_path)
    after = read_png(after_path)
    if before[:3] != after[:3]:
        raise ValueError("login screenshots have different dimensions or color formats")
    width, height, channels, before_pixels = before
    _, _, _, after_pixels = after
    _, after_next_class = visual_summary(after_path)
    if after_next_class < HOME_CARD_MIN_PIXELS:
        raise ValueError("Profile sign-in did not return to the dashboard")
    # Ignore status/navigation bars and tolerate tiny clock or rendering changes.
    start = (height // 10) * width * channels
    end = (height * 85 // 100) * width * channels
    changed_pixels = sum(
        before_pixels[index : index + 3] != after_pixels[index : index + 3]
        for index in range(start, end, channels)
    )
    area_pixels = (end - start) // channels
    maximum_changed = max(50, area_pixels // 50)
    if changed_pixels > maximum_changed:
        raise ValueError(
            "Profile sign-in did not return to the same dashboard login form "
            f"({changed_pixels} changed pixels; expected at most {maximum_changed}, with a 2% tolerance)"
        )
    print("Profile sign-in returned to the dashboard login form.")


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
    if len(paths) == 2 and paths[0] == "--check-sigaa-login-webview":
        check_login_webview(paths[1], "SIGAA")
        return
    if len(paths) == 3 and paths[0] == "--check-profile-entry":
        check_profile_entry(paths[1], paths[2])
        return
    if len(paths) == 2 and paths[0] == "--find-profile-credential-controls":
        print(" ".join(str(value) for value in find_profile_credential_controls(paths[1])))
        return
    if len(paths) == 2 and paths[0] == "--find-profile-official-login":
        print(" ".join(str(value) for value in find_profile_official_login_button(paths[1])))
        return
    if len(paths) == 2 and paths[0] == "--find-profile-sigaa-login":
        print(" ".join(str(value) for value in find_profile_sigaa_login_button(paths[1])))
        return
    if len(paths) == 2 and paths[0] == "--find-profile-sigaa-save-button":
        print(" ".join(str(value) for value in find_profile_sigaa_save_button(paths[1])))
        return
    if len(paths) == 2 and paths[0] == "--find-profile-sigaa-credential-controls":
        print(" ".join(str(value) for value in find_profile_sigaa_credential_controls(paths[1])))
        return
    if len(paths) == 3 and paths[0] == "--check-profile-credentials-saved":
        check_profile_credentials_saved(paths[1], paths[2])
        return
    if len(paths) == 3 and paths[0] == "--check-sigaa-credentials-saved":
        check_sigaa_credentials_saved(paths[1], paths[2])
        return
    if len(paths) == 5 and paths[0] == "--check-credential-paste":
        check_credential_paste(paths[1], paths[2], int(paths[3]), int(paths[4]))
        return
    if len(paths) == 3 and paths[0] == "--check-profile-privacy":
        check_profile_privacy(paths[1], paths[2])
        return
    if len(paths) == 3 and paths[0] == "--check-equivalent":
        check_equivalent_screens(paths[1], paths[2])
        return
    if len(paths) == 3 and paths[0] == "--check-scroll":
        check_scroll_changed(paths[1], paths[2])
        return
    if len(paths) != 6:
        raise ValueError("expected the home image followed by screenshots of all five tabs")
    summaries = [visual_summary(path) for path in paths]
    if summaries[0][1] < HOME_CARD_MIN_PIXELS:
        raise ValueError("home screen did not render its compact next-class card")
    # Paths are passed in tab order: initial home, home-after-tap, bulletin,
    # schedule, notices, and profile. The home tap must restore the dashboard.
    if summaries[1][1] < HOME_CARD_MIN_PIXELS:
        raise ValueError("tapping the home tab did not restore the next-class card")
    content_tabs = summaries[2:]
    if any(today_card >= HOME_CARD_MIN_PIXELS for _, today_card in content_tabs):
        raise ValueError("a content tab tap left the dashboard visible")
    if len({digest for digest, _ in content_tabs}) != len(content_tabs):
        raise ValueError("one or more content tabs rendered the same screen")
    if any(digest == summaries[0][0] for digest, _ in content_tabs):
        raise ValueError("one or more content tabs did not change the rendered screen")
    print("Makepad smoke screenshots passed: dashboard rendered and all five tabs changed the screen.")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (OSError, ValueError, zlib.error) as error:
        print(f"Makepad screenshot validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
