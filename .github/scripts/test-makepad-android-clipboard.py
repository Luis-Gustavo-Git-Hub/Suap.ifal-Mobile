#!/usr/bin/env python3
"""Regression checks for Android clipboard paste in Makepad text inputs."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

SHARESHEET_SCRIPT = Path(__file__).with_name("find-android-sharesheet-copy.py")
SHARESHEET_SPEC = importlib.util.spec_from_file_location(
    "find_android_sharesheet_copy", SHARESHEET_SCRIPT
)
SHARESHEET = importlib.util.module_from_spec(SHARESHEET_SPEC)
SHARESHEET_SPEC.loader.exec_module(SHARESHEET)


SCRIPT = Path(__file__).with_name("patch-makepad-android-clipboard.py")
SPEC = importlib.util.spec_from_file_location("makepad_android_clipboard_patch", SCRIPT)
PATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PATCH)

VALIDATOR_SCRIPT = Path(__file__).with_name("validate-makepad-screenshots.py")
VALIDATOR_SPEC = importlib.util.spec_from_file_location(
    "makepad_screenshot_checks", VALIDATOR_SCRIPT
)
VALIDATOR = importlib.util.module_from_spec(VALIDATOR_SPEC)
VALIDATOR_SPEC.loader.exec_module(VALIDATOR)


class AndroidClipboardPatchTests(unittest.TestCase):
    def test_sharesheet_copy_button_bounds_are_resolved(self):
        xml = '''<hierarchy><node text="" bounds="[0,0][1080,1920]">
<node text="Copy" content-desc="" clickable="true" bounds="[490,300][590,360]"/>
</node></hierarchy>'''
        self.assertEqual(SHARESHEET.copy_action_coordinates(xml), (540, 330))

    def test_sharesheet_copy_button_can_be_found_by_accessibility_label(self):
        xml = '''<hierarchy><node text="" bounds="[0,0][1080,1920]">
<node text="" content-desc="Copy to clipboard" clickable="true" bounds="[400,200][680,280]"/>
</node></hierarchy>'''
        self.assertEqual(SHARESHEET.copy_action_coordinates(xml), (540, 240))

    def test_sharesheet_copy_button_is_required(self):
        with self.assertRaisesRegex(ValueError, "Copy action was not found"):
            SHARESHEET.copy_action_coordinates('<hierarchy><node text="Share"/></hierarchy>')

    def test_resolver_requires_and_finds_enabled_one_time_copy_confirmation(self):
        xml = '''<hierarchy><node text="" bounds="[0,0][1080,1920]">
<node text="Just once" resource-id="android:id/button_once" enabled="true" bounds="[631,1694][853,1836]"/>
</node></hierarchy>'''
        self.assertEqual(SHARESHEET.confirm_once_coordinates(xml), (742, 1765))

    def test_resolver_does_not_tap_disabled_copy_confirmation(self):
        xml = '''<hierarchy><node text="" bounds="[0,0][1080,1920]">
<node text="Just once" resource-id="android:id/button_once" enabled="false" bounds="[631,1694][853,1836]"/>
</node></hierarchy>'''
        with self.assertRaisesRegex(ValueError, "confirmation is disabled"):
            SHARESHEET.confirm_once_coordinates(xml)

    def test_resolver_requires_copy_confirmation_button(self):
        with self.assertRaisesRegex(ValueError, "confirmation was not found"):
            SHARESHEET.confirm_once_coordinates('<hierarchy><node text="Share"/></hierarchy>')

    def test_emulator_smoke_copies_one_synthetic_value_for_all_four_fields(self):
        smoke = Path(__file__).with_name("makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        self.assertEqual(smoke.count('set_clipboard_from_sharesheet "'), 1)
        self.assertIn('set_clipboard_from_sharesheet "ciPasteAllCredentialFields"', smoke)
        self.assertEqual(smoke.count("paste_profile_value \"$"), 4)

    def test_suap_paste_coordinates_come_from_the_live_profile_screen(self):
        smoke = Path(__file__).with_name("makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        self.assertIn("before SUAP paste", smoke)
        self.assertIn('capture_screen "$profile_credentials_screen"', smoke)
        self.assertIn("--find-profile-credential-controls", smoke)

    def test_profile_has_explicit_paste_actions_for_each_credential_field(self):
        main_rs = SCRIPT.parents[2] / "rust/mobile-app/src/main.rs"
        source = main_rs.read_text(encoding="utf-8")
        fields = {
            "profile_username_input": "profile_username_paste_button",
            "profile_password_input": "profile_password_paste_button",
            "profile_sigaa_username_input": "profile_sigaa_username_paste_button",
            "profile_sigaa_password_input": "profile_sigaa_password_paste_button",
        }
        for input_id, button_id in fields.items():
            with self.subTest(field=input_id):
                self.assertIn(f"{input_id} = <LoginInput>", source)
                self.assertIn(f"{button_id} = <ClipboardAction>", source)
                self.assertIn(f".button(id!({button_id}))", source)
                self.assertIn(f".text_input(id!({input_id}))", source)

        self.assertGreaterEqual(source.count("cx.paste_from_clipboard();"), 4)

    def test_activity_reads_plain_clipboard_text_without_logging_it(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "MakepadActivity.java"
            path.write_text(
                """class MakepadActivity {
    public void copyToClipboard(String content) {
        clipboard.setPrimaryClip(ClipData.newPlainText("app", content));
    }
}
""",
                encoding="utf-8",
            )
            PATCH.patch_activity(path)
            source = path.read_text(encoding="utf-8")

        self.assertIn("public String getClipboardText()", source)
        self.assertIn("clipboard.hasPrimaryClip()", source)
        self.assertIn("clip.getItemAt(0).coerceToText(this)", source)
        helper = source.split("public String getClipboardText()", 1)[1].split(
            "public void copyToClipboard", 1
        )[0]
        self.assertNotIn("Log.", helper)

    def test_platform_routes_long_press_ctrl_v_and_android_paste_to_focused_input(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            platform = root / "platform"
            widgets = root / "widgets"
            (platform / "src/os/linux/android").mkdir(parents=True)
            (widgets / "src").mkdir(parents=True)
            (platform / "src/cx_api.rs").write_text(
                """    CopyToClipboard(String),
            Self::CopyToClipboard(..)=>write!(f, "CopyToClipboard"),
    /// Copies the given string to the clipboard.
""",
                encoding="utf-8",
            )
            (platform / "src/os/linux/android/android_jni.rs").write_text(
                "pub unsafe fn to_java_copy_to_clipboard(content: String) {\n}\n",
                encoding="utf-8",
            )
            (platform / "src/os/linux/android/android.rs").write_text(
                """impl Cx {
    pub(crate) fn handle_message(&mut self, msg: FromJavaMessage) {
                let makepad_keycode = android_to_makepad_key_code(keycode);
                if !makepad_keycode.is_unknown() {
                        } else if makepad_keycode == KeyCode::KeyV {
                            //to_java.paste_from_clipboard();
                CxOsOp::CopyToClipboard(content) => {
                    unsafe {android_jni::to_java_copy_to_clipboard(content);}
                },
    }
}
""",
                encoding="utf-8",
            )
            (widgets / "src/text_input.rs").write_text(
                "            Hit::FingerDown(FingerDownEvent {\n",
                encoding="utf-8",
            )

            PATCH.patch_platform(platform, widgets)
            cx_api = (platform / "src/cx_api.rs").read_text(encoding="utf-8")
            jni = (platform / "src/os/linux/android/android_jni.rs").read_text(encoding="utf-8")
            android = (platform / "src/os/linux/android/android.rs").read_text(encoding="utf-8")
            text_input = (widgets / "src/text_input.rs").read_text(encoding="utf-8")

        self.assertIn("PasteFromClipboard", cx_api)
        self.assertIn("pub fn paste_from_clipboard", cx_api)
        self.assertIn('"getClipboardText"', jni)
        self.assertIn("String::from_utf16_lossy(utf16)", jni)
        self.assertIn("was_paste: true", android)
        self.assertIn("if keycode == 279", android)
        self.assertIn("self.paste_android_clipboard();", android)
        self.assertIn("clipboard_paste text_available chars=", android)
        self.assertIn("clipboard_paste empty", android)
        self.assertIn("clipboard_paste unavailable", android)
        self.assertIn("for character in input.chars()", android)
        self.assertIn("input: character.to_string()", android)
        self.assertIn("text_input_dispatched chars={}", android)
        self.assertIn("Hit::FingerLongPress(_) =>", text_input)
        self.assertIn("cx.paste_from_clipboard();", text_input)

    def test_credential_paste_check_rejects_a_single_character_prefix(self):
        width, height, channels = 1080, 48, 3
        before = bytes([255] * (width * height * channels))

        def after_with_glyph_span(span):
            after = bytearray(before)
            for y in range(20, 28):
                for x in range(100, 100 + span):
                    offset = (y * width + x) * channels
                    after[offset : offset + channels] = b"\x00\x00\x00"
            return bytes(after)

        minimum_span = VALIDATOR.credential_paste_minimum_span(width)
        one_character_span = VALIDATOR.credential_paste_changed_span(
            width, height, channels, before, after_with_glyph_span(12), 400, 24
        )
        whole_string_span = VALIDATOR.credential_paste_changed_span(
            width, height, channels, before, after_with_glyph_span(180), 400, 24
        )

        self.assertLess(one_character_span, minimum_span)
        self.assertGreaterEqual(whole_string_span, minimum_span)


if __name__ == "__main__":
    unittest.main()
