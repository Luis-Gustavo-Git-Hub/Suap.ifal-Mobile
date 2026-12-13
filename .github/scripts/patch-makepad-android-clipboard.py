#!/usr/bin/env python3
"""Enable clipboard paste in Makepad Android TextInput widgets."""

import os
import sys
from pathlib import Path


def replace_once(source, old, new, description):
    if source.count(old) != 1:
        raise ValueError(f"expected exactly one {description} insertion point")
    return source.replace(old, new, 1)


def patch_activity(activity_path):
    source = activity_path.read_text(encoding="utf-8")
    clipboard_reader = '''    public String getClipboardText() {
        ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (clipboard == null || !clipboard.hasPrimaryClip()) {
            return "";
        }
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return "";
        }
        CharSequence text = clip.getItemAt(0).coerceToText(this);
        return text == null ? "" : text.toString();
    }

'''
    if clipboard_reader not in source:
        source = replace_once(
            source,
            "    public void copyToClipboard(String content) {\n",
            clipboard_reader + "    public void copyToClipboard(String content) {\n",
            "Android clipboard reader",
        )
    activity_path.write_text(source, encoding="utf-8")


def patch_cx_api(path):
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "    CopyToClipboard(String),\n",
        "    CopyToClipboard(String),\n    #[cfg(target_os = \"android\")]\n    PasteFromClipboard,\n",
        "Android paste operation",
    )
    source = replace_once(
        source,
        '            Self::CopyToClipboard(..)=>write!(f, "CopyToClipboard"),\n',
        '            Self::CopyToClipboard(..)=>write!(f, "CopyToClipboard"),\n'
        '            #[cfg(target_os = "android")]\n'
        '            Self::PasteFromClipboard=>write!(f, "PasteFromClipboard"),\n',
        "Android paste operation debug label",
    )
    source = replace_once(
        source,
        "    /// Copies the given string to the clipboard.\n",
        """    /// Requests clipboard text and inserts it into the focused Android text input.
    #[cfg(target_os = "android")]
    pub fn paste_from_clipboard(&mut self) {
        self.platform_ops.push(CxOsOp::PasteFromClipboard);
    }

    /// Copies the given string to the clipboard.
""",
        "Android paste API",
    )
    path.write_text(source, encoding="utf-8")


def patch_android_jni(path):
    source = path.read_text(encoding="utf-8")
    paste_reader = '''pub unsafe fn to_java_get_clipboard_text() -> Option<String> {
    let env = attach_jni_env();
    let activity = get_activity();
    if env.is_null() || activity.is_null() {
        return None;
    }
    let text = ndk_utils::call_object_method!(
        env,
        activity,
        "getClipboardText",
        "()Ljava/lang/String;"
    );
    if text.is_null() {
        return None;
    }
    let length = (**env).GetStringLength.unwrap()(env, text) as usize;
    let chars = (**env).GetStringChars.unwrap()(env, text, std::ptr::null_mut());
    if chars.is_null() {
        (**env).DeleteLocalRef.unwrap()(env, text);
        return None;
    }
    let utf16 = std::slice::from_raw_parts(chars, length);
    let value = String::from_utf16_lossy(utf16);
    (**env).ReleaseStringChars.unwrap()(env, text, chars);
    (**env).DeleteLocalRef.unwrap()(env, text);
    Some(value)
}

'''
    source = replace_once(
        source,
        "pub unsafe fn to_java_copy_to_clipboard(content: String) {\n",
        paste_reader + "pub unsafe fn to_java_copy_to_clipboard(content: String) {\n",
        "Android JNI clipboard reader",
    )
    path.write_text(source, encoding="utf-8")


def patch_android_runtime(path):
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "    pub(crate) fn handle_message(&mut self, msg: FromJavaMessage) {\n",
        """    fn paste_android_clipboard(&mut self) {
        match unsafe { android_jni::to_java_get_clipboard_text() } {
            Some(input) if !input.is_empty() => {
                crate::log!("SUAP_DIAGNOSTIC: clipboard_paste text_available chars={}", input.chars().count());
                let mut dispatched = 0;
                for character in input.chars() {
                    self.call_event_handler(&Event::TextInput(TextInputEvent {
                        input: character.to_string(),
                        replace_last: false,
                        was_paste: true,
                    }));
                    dispatched += 1;
                }
                crate::log!("SUAP_DIAGNOSTIC: clipboard_paste text_input_dispatched chars={}", dispatched);
            }
            Some(_) => crate::log!("SUAP_DIAGNOSTIC: clipboard_paste empty"),
            None => crate::log!("SUAP_DIAGNOSTIC: clipboard_paste unavailable"),
        }
    }

    pub(crate) fn handle_message(&mut self, msg: FromJavaMessage) {
""",
        "Android paste event helper",
    )
    source = replace_once(
        source,
        "                let makepad_keycode = android_to_makepad_key_code(keycode);\n"
        "                if !makepad_keycode.is_unknown() {\n",
        "                let makepad_keycode = android_to_makepad_key_code(keycode);\n"
        "                if keycode == 279 {\n"
        "                    self.paste_android_clipboard();\n"
        "                } else if !makepad_keycode.is_unknown() {\n",
        "Android paste key handling",
    )
    source = replace_once(
        source,
        "                        } else if makepad_keycode == KeyCode::KeyV {\n"
        "                            //to_java.paste_from_clipboard();\n",
        "                        } else if makepad_keycode == KeyCode::KeyV {\n"
        "                            self.paste_android_clipboard();\n",
        "Android Ctrl+V handling",
    )
    source = replace_once(
        source,
        "                CxOsOp::CopyToClipboard(content) => {\n"
        "                    unsafe {android_jni::to_java_copy_to_clipboard(content);}\n"
        "                },\n",
        """                CxOsOp::CopyToClipboard(content) => {
                    unsafe {android_jni::to_java_copy_to_clipboard(content);}
                },
                CxOsOp::PasteFromClipboard => {
                    self.paste_android_clipboard();
                },
""",
        "Android paste platform operation",
    )
    path.write_text(source, encoding="utf-8")


def patch_text_input(path):
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "            Hit::FingerDown(FingerDownEvent {\n",
        """            #[cfg(target_os = "android")]
            Hit::FingerLongPress(_) => {
                self.reset_blink_timer(cx);
                cx.paste_from_clipboard();
            }
            Hit::FingerDown(FingerDownEvent {
""",
        "Android long-press paste action",
    )
    path.write_text(source, encoding="utf-8")


def patch_platform(platform_root, widgets_root):
    platform_root = Path(platform_root)
    widgets_root = Path(widgets_root)
    patch_cx_api(platform_root / "src/cx_api.rs")
    patch_android_jni(platform_root / "src/os/linux/android/android_jni.rs")
    patch_android_runtime(platform_root / "src/os/linux/android/android.rs")
    patch_text_input(widgets_root / "src/text_input.rs")


def patch_makepad_root(makepad_root):
    root = Path(makepad_root)
    patch_activity(
        root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
    )
    patch_platform(root / "platform", root / "widgets")


def patch_cargo_registry():
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    registry = cargo_home / "registry/src"
    platform_sources = sorted(registry.glob("index.crates.io-*/makepad-platform-1.0.0"))
    widgets_sources = sorted(registry.glob("index.crates.io-*/makepad-widgets-1.0.0"))
    if len(platform_sources) != 1 or len(widgets_sources) != 1:
        raise ValueError(
            "expected one fetched makepad-platform and makepad-widgets 1.0.0 source under "
            f"{registry}; found platform={len(platform_sources)}, widgets={len(widgets_sources)}"
        )
    patch_platform(platform_sources[0], widgets_sources[0])
    print(f"Enabled Android clipboard paste in {platform_sources[0]} and {widgets_sources[0]}.")


if __name__ == "__main__":
    try:
        if len(sys.argv) == 2 and sys.argv[1] == "--registry":
            patch_cargo_registry()
        elif len(sys.argv) == 2:
            patch_makepad_root(sys.argv[1])
        else:
            raise ValueError("usage: patch-makepad-android-clipboard.py MAKEPAD_ROOT | --registry")
    except (OSError, ValueError) as error:
        print(f"Failed to patch Makepad Android clipboard support: {error}", file=sys.stderr)
        raise SystemExit(1)
