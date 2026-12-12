#!/usr/bin/env python3
"""Unit tests for the image-based Makepad emulator smoke checks."""

import importlib.util
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("validate-makepad-screenshots.py")
SPEC = importlib.util.spec_from_file_location("validate_makepad_screenshots", SCRIPT)
VALIDATOR = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VALIDATOR)


class ScreenshotValidatorTests(unittest.TestCase):
    def test_credential_paste_detector_sees_text_change_inside_the_field(self):
        width, height, channels = 100, 100, 3
        before = bytearray([241, 245, 248] * (width * height))
        after = bytearray(before)
        for y in range(44, 56):
            for x in range(20, 30):
                index = (y * width + x) * channels
                after[index : index + channels] = bytes((20, 47, 79))

        changed = VALIDATOR.credential_paste_changed_pixels(
            width, height, channels, before, after, 50, 50
        )
        self.assertEqual(changed, 120)

    def test_credential_paste_detector_rejects_a_field_that_did_not_change(self):
        width, height, channels = 100, 100, 3
        pixels = bytearray([241, 245, 248] * (width * height))
        self.assertEqual(
            VALIDATOR.credential_paste_changed_pixels(
                width, height, channels, pixels, pixels, 50, 50
            ),
            0,
        )

    def test_sigaa_action_finder_selects_the_lowest_visible_quick_action(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for start_y in (100, 250):
            for y in range(start_y, start_y + 20):
                for x in range(50, 150):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((234, 242, 247))
        for start_y in (60, 210):
            for y in range(start_y, start_y + 20):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((0, 91, 150))

        self.assertEqual(
            VALIDATOR.find_profile_sigaa_login_button_from_pixels(
                width, height, channels, pixels
            ),
            (100, 259),
        )

        buttons = VALIDATOR.find_profile_quick_action_bands(
            width, height, channels, pixels
        )
        self.assertEqual(len(buttons), 2)

    def test_sigaa_action_finder_rejects_screens_without_quick_actions(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        self.assertEqual(
            VALIDATOR.find_profile_quick_action_bands(width, height, channels, pixels),
            [],
        )
        with self.assertRaisesRegex(ValueError, "SIGAA action band"):
            VALIDATOR.find_profile_sigaa_login_button_from_pixels(
                width, height, channels, pixels
            )

    def test_sigaa_action_finder_accepts_one_button_below_a_save_action(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for start_y, color in ((140, (0, 91, 150)), (190, (234, 242, 247))):
            for y in range(start_y, start_y + 20):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes(color)
        self.assertEqual(
            VALIDATOR.find_profile_sigaa_login_button_from_pixels(
                width, height, channels, pixels
            ),
            (100, 199),
        )

    def test_sigaa_action_finder_does_not_mistake_a_single_suap_button(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for y in range(250, 270):
            for x in range(50, 150):
                index = (y * width + x) * channels
                pixels[index : index + channels] = bytes((234, 242, 247))
        with self.assertRaisesRegex(ValueError, "SIGAA action band"):
            VALIDATOR.find_profile_sigaa_login_button_from_pixels(
                width, height, channels, pixels
            )

    def test_sigaa_save_button_finder_works_without_the_login_action_in_view(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for y in range(200, 220):
            for x in range(20, 180):
                index = (y * width + x) * channels
                pixels[index : index + channels] = bytes((0, 91, 150))

        self.assertEqual(
            VALIDATOR.find_profile_sigaa_save_button_from_pixels(
                width, height, channels, pixels
            ),
            (100, 209),
        )

    def test_sigaa_saved_state_detector_checks_the_label_region_above_save(self):
        width, height, channels = 200, 400, 3
        before = bytearray([255] * (width * height * channels))
        after = bytearray(before)
        for y in range(200, 220):
            for x in range(20, 180):
                index = (y * width + x) * channels
                before[index : index + channels] = bytes((0, 91, 150))
                after[index : index + channels] = bytes((0, 91, 150))
        for y in range(115, 125):
            for x in range(40, 80):
                index = (y * width + x) * channels
                after[index : index + channels] = bytes((20, 47, 79))

        self.assertGreaterEqual(
            VALIDATOR.sigaa_saved_status_changed_pixels(
                width, height, channels, before, after, 209
            ),
            20,
        )
        self.assertEqual(
            VALIDATOR.sigaa_saved_status_changed_pixels(
                width, height, channels, before, before, 209
            ),
            0,
        )

    def test_sigaa_credential_finder_pairs_fields_with_the_save_button_near_sigaa(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for start_y in (100, 300):
            for y in range(start_y, start_y + 20):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((234, 242, 247))
        for start_y in (80, 130, 190, 220):
            for y in range(start_y, start_y + 6):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((241, 245, 248))
        for start_y in (40, 250):
            for y in range(start_y, start_y + 20):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((0, 91, 150))

        self.assertEqual(
            VALIDATOR.find_profile_sigaa_credential_controls_from_pixels(
                width, height, channels, pixels
            ),
            (100, 192, 100, 222, 100, 259),
        )

    def test_sigaa_credential_finder_works_when_only_sigaa_card_is_visible(self):
        width, height, channels = 200, 400, 3
        pixels = bytearray([255] * (width * height * channels))
        for start_y in (80, 130):
            for y in range(start_y, start_y + 6):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes((241, 245, 248))
        for start_y, color in ((190, (0, 91, 150)), (240, (234, 242, 247))):
            for y in range(start_y, start_y + 20):
                for x in range(20, 180):
                    index = (y * width + x) * channels
                    pixels[index : index + channels] = bytes(color)

        self.assertEqual(
            VALIDATOR.find_profile_sigaa_credential_controls_from_pixels(
                width, height, channels, pixels
            ),
            (100, 82, 100, 132, 100, 199),
        )


if __name__ == "__main__":
    unittest.main()
