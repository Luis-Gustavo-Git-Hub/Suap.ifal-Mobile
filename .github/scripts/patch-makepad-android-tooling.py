#!/usr/bin/env python3
"""Harden the pinned Makepad Android toolchain and EGL setup."""

import re
import sys
from pathlib import Path


def patch_activity_d8_input(android_compile):
    anonymous_activity = '            (compiled_java_classes_dir.join("MakepadActivity$2.class").to_str().unwrap()),'
    if android_compile.count(anonymous_activity) != 1:
        raise ValueError("expected MakepadActivity$2 in the D8 input list")

    additional_classes = (
        '            (compiled_java_classes_dir.join("MakepadActivity$3.class").to_str().unwrap()),\n'
        '            (compiled_java_classes_dir.join("MakepadActivity$4.class").to_str().unwrap()),'
    )
    return android_compile.replace(
        anonymous_activity,
        anonymous_activity + "\n" + additional_classes,
        1,
    )


def main(makepad_root):
    makepad_root = Path(makepad_root)
    manifest_source = makepad_root / "tools/cargo_makepad/src/android/mod.rs"
    source = manifest_source.read_text(encoding="utf-8")
    features = {"android.hardware.bluetooth_le", "android.software.midi"}
    permissions = {
        "android.permission.READ_EXTERNAL_STORAGE",
        "android.permission.READ_MEDIA_VIDEO",
        "android.permission.READ_MEDIA_IMAGES",
        "android.permission.ACCESS_NETWORK_STATE",
        "android.permission.BLUETOOTH",
        "android.permission.BLUETOOTH_CONNECT",
        "android.permission.CAMERA",
        "android.permission.ACCESS_COARSE_LOCATION",
        "android.permission.ACCESS_FINE_LOCATION",
        "android.permission.USE_BIOMETRIC",
        "android.permission.QUERY_ALL_PACKAGES",
    }
    removed_features = set()
    removed_permissions = set()
    kept_lines = []
    in_queries = False
    saw_queries = False

    for line in source.splitlines(keepends=True):
        if re.match(r"\s*<queries>\s*$", line):
            if in_queries:
                raise ValueError("nested <queries> block in Makepad manifest source")
            in_queries = True
            saw_queries = True
            continue
        if in_queries:
            if re.match(r"\s*</queries>\s*$", line):
                in_queries = False
            continue

        feature_match = re.search(r'<uses-feature android:name="([^"]+)"', line)
        if feature_match and feature_match.group(1) in features:
            removed_features.add(feature_match.group(1))
            continue

        permission_match = re.search(r'<uses-permission android:name="([^"]+)"', line)
        if permission_match and permission_match.group(1) in permissions:
            removed_permissions.add(permission_match.group(1))
            continue
        kept_lines.append(line)

    if in_queries:
        raise ValueError("unclosed <queries> block in Makepad manifest source")
    if removed_features != features:
        raise ValueError(f"expected to remove Makepad features {features}, found {removed_features}")
    if removed_permissions != permissions:
        raise ValueError(
            f"expected to remove Makepad permissions {permissions}, found {removed_permissions}"
        )
    if not saw_queries:
        raise ValueError("expected Makepad's default <queries> block")

    hardened = "".join(kept_lines)
    gles2_requirement = '<uses-feature android:glEsVersion="0x00020000" android:required="true"/>'
    if hardened.count(gles2_requirement) != 1:
        raise ValueError("expected Makepad's default OpenGL ES 2 requirement")
    hardened = hardened.replace(
        gles2_requirement,
        '<uses-feature android:glEsVersion="0x00030000" android:required="true"/>',
        1,
    )
    if 'android:allowBackup="true"' not in hardened:
        raise ValueError("expected Makepad's default allowBackup=true setting")
    if 'android:debuggable="true"' not in hardened:
        raise ValueError("expected Makepad's default debuggable=true setting")
    if 'android:largeHeap="true"' not in hardened:
        raise ValueError("expected Makepad's default largeHeap setting")
    hardened = hardened.replace(
        'android:allowBackup="true"',
        'android:allowBackup="false"\n                    android:extractNativeLibs="true"',
        1,
    )
    hardened = hardened.replace('android:debuggable="true"', 'android:debuggable="false"', 1)
    hardened = hardened.replace('                    android:largeHeap="true"\n', "", 1)
    if hardened.count('android:extractNativeLibs="true"') != 1:
        raise ValueError("failed to enable native library extraction in Makepad's manifest")
    if 'android.permission.INTERNET' not in hardened:
        raise ValueError("network permission is missing from the Makepad manifest")
    manifest_source.write_text(hardened, encoding="utf-8")

    sdk_source = makepad_root / "tools/cargo_makepad/src/android/sdk.rs"
    sdk = sdk_source.read_text(encoding="utf-8")
    ndk_replacements = (
        ('ndk_version_full: "25.2.9519653"', 'ndk_version_full: "28.2.13676358"'),
        ("android-ndk-r25c", "android-ndk-r28c"),
        ("AndroidNDK9519653.app", "AndroidNDK13676358.app"),
    )
    for old, new in ndk_replacements:
        if old not in sdk:
            raise ValueError(f"expected the pinned Makepad Android NDK reference {old!r}")
        sdk = sdk.replace(old, new)
    if "25.2.9519653" in sdk or "android-ndk-r25c" in sdk:
        raise ValueError("Makepad Android toolchain still references NDK r25c")
    sdk_source.write_text(sdk, encoding="utf-8")

    egl_source_path = makepad_root / "platform/src/os/linux/egl_sys.rs"
    egl_source = egl_source_path.read_text(encoding="utf-8")
    old_egl_config = """    #[rustfmt::skip]
    let cfg_attributes = vec![
        EGL_SURFACE_TYPE,
        EGL_WINDOW_BIT,
        EGL_RED_SIZE,
        8,
        EGL_GREEN_SIZE,
        8,
        EGL_BLUE_SIZE,
        8,
        EGL_ALPHA_SIZE,
        0,
        EGL_DEPTH_SIZE,
        24,
        EGL_STENCIL_SIZE,
        0,
        EGL_NONE,
    ];"""
    new_egl_config = """    #[cfg(use_gles_3)]
    let renderable_type = EGL_OPENGL_ES3_BIT_KHR;
    #[cfg(not(use_gles_3))]
    let renderable_type = EGL_OPENGL_ES2_BIT;
    #[rustfmt::skip]
    let cfg_attributes = vec![
        EGL_SURFACE_TYPE,
        EGL_WINDOW_BIT,
        EGL_RED_SIZE,
        8,
        EGL_GREEN_SIZE,
        8,
        EGL_BLUE_SIZE,
        8,
        EGL_ALPHA_SIZE,
        0,
        EGL_RENDERABLE_TYPE,
        renderable_type,
        EGL_DEPTH_SIZE,
        24,
        EGL_STENCIL_SIZE,
        0,
        EGL_NONE,
    ];"""
    if egl_source.count(old_egl_config) != 1:
        raise ValueError("expected one Makepad Android EGL config selection to patch")
    egl_source_path.write_text(
        egl_source.replace(old_egl_config, new_egl_config, 1), encoding="utf-8"
    )

    utils_source = makepad_root / "tools/cargo_makepad/src/utils.rs"
    utils = utils_source.read_text(encoding="utf-8")
    old_lookup = '''                    let dir_file = build_dir.join(format!("{}.path", name));
                    if let Ok(path) = std::fs::read_to_string(&dir_file){
                        dependencies.insert(name, Path::new(&path).into());
                    }'''
    new_lookup = '''                    let path_files = [
                        build_dir.join(format!("{}.path", name)),
                        build_dir.join("build").join(format!("{}.path", name)),
                    ];
                    for dir_file in path_files {
                        if let Ok(path) = std::fs::read_to_string(&dir_file){
                            dependencies.insert(name.clone(), Path::new(&path).into());
                            break;
                        }
                    }'''
    if utils.count(old_lookup) != 1:
        raise ValueError("expected one Makepad dependency resource lookup to patch")
    utils_source.write_text(utils.replace(old_lookup, new_lookup, 1), encoding="utf-8")

    android_compile_source = makepad_root / "tools/cargo_makepad/src/android/compile.rs"
    android_compile = android_compile_source.read_text(encoding="utf-8")
    rustflags_marker = r'let cfg_flag = format!("--cfg android_target=\"{}\"", target_arch_str);'
    rustflags_16kb = r'let cfg_flag = format!("--cfg android_target=\"{}\" -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384", target_arch_str);'
    if android_compile.count(rustflags_marker) != 1:
        raise ValueError("expected one Makepad Android RUSTFLAGS definition to patch for 16 KB pages")
    android_compile = android_compile.replace(rustflags_marker, rustflags_16kb, 1)

    resource_marker = """    // FIX THIS PROPER
    // On quest remove most of the widget resourcse
"""
    explicit_resources = """    // Add bundled Makepad resources directly from the pinned source tree as a
    // fallback when cargo-makepad cannot resolve a dependency's .path file.
    let makepad_root = Path::new(env!(\"CARGO_MANIFEST_DIR\"))
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| \"Could not locate the Makepad source root\".to_string())?;
    for (name, relative_path) in [
        (\"makepad_widgets\", Path::new(\"widgets/resources\")),
        (\"makepad_fonts_emoji\", Path::new(\"widgets/fonts/emoji/resources\")),
        (\"makepad_fonts_chinese_regular\", Path::new(\"widgets/fonts/chinese_regular/resources\")),
        (\"makepad_fonts_chinese_regular_2\", Path::new(\"widgets/fonts/chinese_regular_2/resources\")),
        (\"makepad_fonts_chinese_bold\", Path::new(\"widgets/fonts/chinese_bold/resources\")),
        (\"makepad_fonts_chinese_bold_2\", Path::new(\"widgets/fonts/chinese_bold_2/resources\")),
    ] {
        let source_dir = makepad_root.join(relative_path);
        if !source_dir.is_dir() {
            return Err(format!(\"Missing Makepad resource directory: {:?}\", source_dir));
        }
        let dst_dir = build_paths.out_dir.join(format!(\"assets/makepad/{name}/resources\"));
        mkdir(&dst_dir)?;
        cp_all(&source_dir, &dst_dir, false)?;
        for path in ls(&dst_dir)? {
            let asset = format!(\"assets/makepad/{name}/resources/{}\", path.display());
            if !assets_to_add.contains(&asset) {
                assets_to_add.push(asset);
            }
        }
    }

    assets_to_add.sort();
    assets_to_add.dedup();

"""
    if android_compile.count(resource_marker) != 1:
        raise ValueError("expected one Android resource insertion point in cargo-makepad")
    android_compile = android_compile.replace(resource_marker, explicit_resources + resource_marker, 1)
    android_compile = patch_activity_d8_input(android_compile)
    android_compile_source.write_text(android_compile, encoding="utf-8")
    print(
        "Hardened the Makepad manifest, EGL/GLES config, NDK r28c, "
        "16 KB alignment, and font-resource packaging."
    )


if __name__ == "__main__":
    try:
        if len(sys.argv) != 2:
            raise ValueError("usage: patch-makepad-android-tooling.py MAKEPAD_ROOT")
        main(sys.argv[1])
    except (OSError, ValueError) as error:
        print(f"Failed to harden Makepad Android manifest: {error}", file=sys.stderr)
        raise SystemExit(1)
