#!/usr/bin/env python3
"""Add safe, automatic Android startup and renderer diagnostics to Makepad."""

import sys
import os
from pathlib import Path


def replace_once(source, old, new, description):
    if source.count(old) != 1:
        raise ValueError(f"expected exactly one {description} insertion point")
    return source.replace(old, new, 1)


def patch_activity(root):
    path = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "import android.content.Context;\n",
        """import android.content.Context;
import android.content.ContentValues;
import android.net.Uri;
import android.os.Environment;
import android.provider.MediaStore;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.lang.ref.WeakReference;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
""",
        "diagnostic imports",
    )

    members = """    //% MAIN_ACTIVITY_BODY

    private static final Object diagnosticsLock = new Object();
    private static final long diagnosticsLimitBytes = 512 * 1024;
    private static Uri diagnosticsUri;
    private static File diagnosticsPrivateFile;
    private static long diagnosticsBytes;
    private static boolean diagnosticsSharedFailureReported;
    private static WeakReference<MakepadActivity> diagnosticsActivity = new WeakReference<>(null);
    private static boolean diagnosticsExceptionHandlerInstalled;

    private static final class DiagnosticsExceptionHandler implements Thread.UncaughtExceptionHandler {
        private final Thread.UncaughtExceptionHandler previous;

        DiagnosticsExceptionHandler(Thread.UncaughtExceptionHandler previous) {
            this.previous = previous;
        }

        @Override
        public void uncaughtException(Thread thread, Throwable error) {
            MakepadActivity activity = null;
            synchronized (diagnosticsLock) {
                if (diagnosticsActivity != null) {
                    activity = diagnosticsActivity.get();
                }
            }
            if (activity != null && error != null) {
                StringBuilder summary = new StringBuilder("JAVA_FATAL type=")
                    .append(error.getClass().getName())
                    .append(" thread=")
                    .append(thread.getName());
                StackTraceElement[] frames = error.getStackTrace();
                for (int index = 0; index < frames.length && index < 32; index++) {
                    summary.append("\\n at ").append(frames[index]);
                }
                activity.appendDiagnostic(summary.toString());
            }
            if (previous != null) {
                previous.uncaughtException(thread, error);
            }
        }
    }

    private void initializeDiagnostics() {
        synchronized (diagnosticsLock) {
            diagnosticsUri = null;
            diagnosticsPrivateFile = null;
            diagnosticsBytes = 0;
            diagnosticsSharedFailureReported = false;
            String timestamp = new SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(new Date());
            String filename = "suap-mobile-diagnostics-" + timestamp + ".txt";
            String location = "Documents/SUAP/" + filename;

            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                Uri uri = null;
                try {
                    ContentValues values = new ContentValues();
                    values.put(MediaStore.MediaColumns.DISPLAY_NAME, filename);
                    values.put(MediaStore.MediaColumns.MIME_TYPE, "text/plain");
                    values.put(MediaStore.MediaColumns.RELATIVE_PATH,
                        Environment.DIRECTORY_DOCUMENTS + "/SUAP/");
                    values.put(MediaStore.MediaColumns.IS_PENDING, 1);
                    uri = getContentResolver().insert(MediaStore.Files.getContentUri("external"), values);
                    if (uri != null) {
                        ContentValues published = new ContentValues();
                        published.put(MediaStore.MediaColumns.IS_PENDING, 0);
                        int publishedRows = getContentResolver().update(uri, published, null, null);
                        if (publishedRows <= 0) {
                            throw new IOException("Could not publish diagnostics file");
                        }
                        diagnosticsUri = uri;
                    }
                } catch (Exception error) {
                    if (uri != null) {
                        try {
                            getContentResolver().delete(uri, null, null);
                        } catch (Exception ignored) {
                        }
                    }
                    Log.w("SUAPDiagnostics", "Shared Documents unavailable; using app storage", error);
                }
            }

            try {
                File base = getExternalFilesDir(Environment.DIRECTORY_DOCUMENTS);
                if (base == null) {
                    base = new File(getFilesDir(), Environment.DIRECTORY_DOCUMENTS);
                }
                File directory = new File(base, "SUAP");
                if (!directory.exists() && !directory.mkdirs()) {
                    throw new IOException("Could not create app diagnostics directory");
                }
                diagnosticsPrivateFile = new File(directory, filename);
                try (FileOutputStream output = new FileOutputStream(diagnosticsPrivateFile, false)) {
                    output.flush();
                }
                if (diagnosticsUri == null) {
                    location = diagnosticsPrivateFile.getAbsolutePath();
                }
            } catch (IOException error) {
                Log.e("SUAPDiagnostics", "Could not create private diagnostics copy", error);
                if (diagnosticsUri == null) {
                    Log.e("SUAPDiagnostics", "No diagnostics destination is available");
                }
            }

            diagnosticsActivity = new WeakReference<>(this);
            if (!diagnosticsExceptionHandlerInstalled) {
                Thread.setDefaultUncaughtExceptionHandler(
                    new DiagnosticsExceptionHandler(Thread.getDefaultUncaughtExceptionHandler()));
                diagnosticsExceptionHandlerInstalled = true;
            }
            String webViewProvider = "unavailable";
            if (Build.VERSION.SDK_INT >= 26) {
                try {
                    android.content.pm.PackageInfo provider = android.webkit.WebView.getCurrentWebViewPackage();
                    if (provider != null) {
                        webViewProvider = provider.packageName + "/" + provider.versionName;
                    }
                } catch (Exception error) {
                    webViewProvider = "query_failed_" + error.getClass().getSimpleName();
                }
            }
            appendDiagnostic("SUAP_DIAGNOSTIC: app_start android_sdk=" + Build.VERSION.SDK_INT
                + " release=" + Build.VERSION.RELEASE
                + " device=" + Build.MANUFACTURER + "/" + Build.MODEL
                + " webview_provider=" + webViewProvider + " log_file=" + location
                + " shared_storage_available=" + (diagnosticsUri != null)
                + " recovery_copy=" + (diagnosticsPrivateFile != null));
        }
    }

    public void appendDiagnostic(String message) {
        if (message == null) {
            return;
        }
        String safe = message.replace("\\0", " ").replace("\\r", "\\\\r").replace("\\n", "\\\\n");
        if (safe.length() > 4096) {
            safe = safe.substring(0, 4096) + " [truncated]";
        }
        byte[] bytes = (new SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSSZ", Locale.US).format(new Date())
            + " " + safe + System.lineSeparator()).getBytes(StandardCharsets.UTF_8);
        synchronized (diagnosticsLock) {
            if (diagnosticsBytes + bytes.length > diagnosticsLimitBytes) {
                return;
            }
            boolean privateWriteSucceeded = false;
            if (diagnosticsPrivateFile != null) {
                try (FileOutputStream output = new FileOutputStream(diagnosticsPrivateFile, true)) {
                    output.write(bytes);
                    output.flush();
                    privateWriteSucceeded = true;
                } catch (IOException error) {
                    diagnosticsPrivateFile = null;
                    Log.w("SUAPDiagnostics", "Could not append private diagnostics copy", error);
                }
            }
            boolean sharedWriteSucceeded = false;
            if (diagnosticsUri != null) {
                try (OutputStream output = getContentResolver().openOutputStream(diagnosticsUri, "wa")) {
                    if (output == null) {
                        throw new IOException("Documents stream unavailable");
                    }
                    output.write(bytes);
                    output.flush();
                    sharedWriteSucceeded = true;
                } catch (Exception error) {
                    boolean reportFallback = privateWriteSucceeded && !diagnosticsSharedFailureReported;
                    diagnosticsUri = null;
                    diagnosticsSharedFailureReported = true;
                    Log.w("SUAPDiagnostics", "Documents provider unavailable; continuing with app storage", error);
                    if (reportFallback) {
                        appendDiagnostic("SUAP_DIAGNOSTIC: documents_write_failed error_type="
                            + error.getClass().getSimpleName() + " fallback=app_storage");
                    }
                }
            }
            if (privateWriteSucceeded || sharedWriteSucceeded) {
                diagnosticsBytes += bytes.length;
            } else {
                Log.w("SUAPDiagnostics", "No diagnostics destination accepted the event");
            }
        }
    }

    private MakepadSurface view;
"""
    source = replace_once(
        source,
        "    //% MAIN_ACTIVITY_BODY\n\n    private MakepadSurface view;\n",
        members,
        "diagnostic activity members",
    )
    source = replace_once(
        source,
        "    public MakepadSurface(Context context){\n        super(context);\n",
        """    private void recordDiagnostic(String message) {
        Context context = getContext();
        if (context instanceof MakepadActivity) {
            ((MakepadActivity) context).appendDiagnostic(message);
        }
    }

    public MakepadSurface(Context context){
        super(context);
""",
        "surface diagnostic helper",
    )
    source = replace_once(
        source,
        """    public void surfaceCreated(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceCreated");
        Surface surface = holder.getSurface();
""",
        """    public void surfaceCreated(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceCreated");
        recordDiagnostic("surface_created");
        Surface surface = holder.getSurface();
""",
        "surface-created marker",
    )
    source = replace_once(
        source,
        """    public void surfaceDestroyed(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceDestroyed");
        Surface surface = holder.getSurface();
""",
        """    public void surfaceDestroyed(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceDestroyed");
        recordDiagnostic("surface_destroyed");
        Surface surface = holder.getSurface();
""",
        "surface-destroyed marker",
    )
    source = replace_once(
        source,
        """        Log.i("SAPP", "surfaceChanged");
        Surface surface = holder.getSurface();
""",
        """        Log.i("SAPP", "surfaceChanged");
        recordDiagnostic("surface_changed width=" + width + " height=" + height);
        Surface surface = holder.getSurface();
""",
        "surface-changed marker",
    )
    source = replace_once(
        source,
        "        super.onCreate(savedInstanceState);\n",
        """        super.onCreate(savedInstanceState);
        initializeDiagnostics();
        appendDiagnostic("activity_onCreate");
""",
        "activity onCreate marker",
    )
    source = replace_once(
        source,
        """    protected void onResume() {
        super.onResume();
        MakepadNative.activityOnResume();
""",
        """    protected void onResume() {
        super.onResume();
        appendDiagnostic("activity_onResume");
        MakepadNative.activityOnResume();
""",
        "activity onResume marker",
    )
    source = replace_once(
        source,
        """    protected void onStart() {
        super.onStart();
""",
        """    protected void onStart() {
        super.onStart();
        appendDiagnostic("activity_onStart");
""",
        "activity onStart marker",
    )
    source = replace_once(
        source,
        """    protected void onPause() {
        super.onPause();
""",
        """    protected void onPause() {
        super.onPause();
        appendDiagnostic("activity_onPause");
""",
        "activity onPause marker",
    )
    source = replace_once(
        source,
        """    protected void onStop() {
        super.onStop();
""",
        """    protected void onStop() {
        super.onStop();
        appendDiagnostic("activity_onStop");
""",
        "activity onStop marker",
    )
    source = replace_once(
        source,
        """    protected void onDestroy() {
        super.onDestroy();
""",
        """    protected void onDestroy() {
        super.onDestroy();
        appendDiagnostic("activity_onDestroy");
""",
        "activity onDestroy marker",
    )
    source = replace_once(
        source,
        """    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        MakepadNative.activityOnWindowFocusChanged(hasFocus);
""",
        """    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        appendDiagnostic("window_focus=" + hasFocus);
        MakepadNative.activityOnWindowFocusChanged(hasFocus);
""",
        "window focus marker",
    )
    path.write_text(source, encoding="utf-8")


def patch_d8_diagnostics_class(makepad_root):
    compile_path = makepad_root / "tools/cargo_makepad/src/android/compile.rs"
    source = compile_path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        '            (compiled_java_classes_dir.join("MakepadActivity$2.class").to_str().unwrap()),\n',
        '            (compiled_java_classes_dir.join("MakepadActivity$2.class").to_str().unwrap()),\n'
        '            (compiled_java_classes_dir.join("MakepadActivity$5.class").to_str().unwrap()),\n'
        '            (compiled_java_classes_dir.join("MakepadActivity$DiagnosticsExceptionHandler.class").to_str().unwrap()),\n',
        "D8 SUAP WebChromeClient and diagnostics classes",
    )
    compile_path.write_text(source, encoding="utf-8")


def patch_egl_config(platform_root):
    egl_path = platform_root / "src/os/linux/egl_sys.rs"
    source = egl_path.read_text(encoding="utf-8")
    old_config = """    #[rustfmt::skip]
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
    new_config = """    #[cfg(use_gles_3)]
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
    if source.count(new_config) == 1 and old_config not in source:
        return
    if source.count(old_config) != 1:
        raise ValueError("expected one Android EGL config selection to patch")
    egl_path.write_text(source.replace(old_config, new_config, 1), encoding="utf-8")


def patch_gles3_external_texture_sampler(platform_root):
    opengl_path = platform_root / "src/os/linux/opengl.rs"
    source = opengl_path.read_text(encoding="utf-8")

    old_extension = (
        '        let is_external_texture_supported = available_extensions.split_whitespace()'
        '.any(|ext| ext == "GL_OES_EGL_image_external");'
    )
    new_extension = """        #[cfg(use_gles_3)]
        let external_texture_extension = "GL_OES_EGL_image_external_essl3";
        #[cfg(not(use_gles_3))]
        let external_texture_extension = "GL_OES_EGL_image_external";
        let is_external_texture_supported = available_extensions
            .split_whitespace()
            .any(|ext| ext == external_texture_extension);"""
    if new_extension in source:
        if source.count(new_extension) != 1:
            raise ValueError("found duplicate GLES external texture extension checks")
    else:
        source = replace_once(
            source,
            old_extension,
            new_extension,
            "GLES external texture extension check",
        )

    old_sampler = """        let (tex_ext_import, tex_ext_sampler) = if is_external_texture_supported && !is_vendor_adreno && !is_emulator {(
            "#extension GL_OES_EGL_image_external : require\\n",
            "vec4 sample2dOES(samplerExternalOES sampler, vec2 pos){ return texture2D(sampler, vec2(pos.x, pos.y));}"
        )}
        else{
            ("","")
        };"""
    new_sampler = """        #[cfg(use_gles_3)]
        let (tex_ext_import, tex_ext_sampler) = if is_external_texture_supported && !is_vendor_adreno && !is_emulator {
            (
                "#extension GL_OES_EGL_image_external_essl3 : require\\n",
                "vec4 sample2dOES(samplerExternalOES sampler, vec2 pos){ return texture(sampler, vec2(pos.x, pos.y));}"
            )
        } else {
            ("", "")
        };
        #[cfg(not(use_gles_3))]
        let (tex_ext_import, tex_ext_sampler) = if is_external_texture_supported && !is_vendor_adreno && !is_emulator {
            (
                "#extension GL_OES_EGL_image_external : require\\n",
                "vec4 sample2dOES(samplerExternalOES sampler, vec2 pos){ return texture2D(sampler, vec2(pos.x, pos.y));}"
            )
        } else {
            ("", "")
        };"""
    if new_sampler in source:
        if source.count(new_sampler) != 1:
            raise ValueError("found duplicate GLES external texture sampler definitions")
    else:
        source = replace_once(
            source,
            old_sampler,
            new_sampler,
            "GLES version-specific external texture sampler",
        )

    gles3_sampler = new_sampler.split("#[cfg(not(use_gles_3))]", 1)[0]
    if (
        "GL_OES_EGL_image_external_essl3 : require" not in source
        or "return texture(sampler" not in gles3_sampler
        or "texture2D" in gles3_sampler
    ):
        raise ValueError("GLES 3 external texture sampler is missing ESSL 3 syntax")
    opengl_path.write_text(source, encoding="utf-8")


def patch_rust_logging(platform_root):
    patch_egl_config(platform_root)
    patch_gles3_external_texture_sampler(platform_root)
    jni_path = platform_root / "src/os/linux/android/android_jni.rs"
    source = jni_path.read_text(encoding="utf-8")
    attach_marker = """pub unsafe fn attach_jni_env() -> *mut jni_sys::JNIEnv {
    let mut env: *mut jni_sys::JNIEnv = std::ptr::null_mut();
    let attach_current_thread = (**get_java_vm()).AttachCurrentThread.unwrap();

    let res = attach_current_thread(get_java_vm(), &mut env, std::ptr::null_mut());
    assert!(res == 0);

    env
}
"""
    diagnostic_writer = """
unsafe fn clear_jni_exception(env: *mut jni_sys::JNIEnv) {
    if let Some(check) = (**env).ExceptionCheck {
        if check(env) != 0 {
            if let Some(clear) = (**env).ExceptionClear {
                clear(env);
            }
        }
    }
}

pub fn append_diagnostic(message: &str) {
    let vm = get_java_vm();
    if vm.is_null() {
        return;
    }
    unsafe {
        let mut env: *mut jni_sys::JNIEnv = std::ptr::null_mut();
        let Some(attach) = (**vm).AttachCurrentThread else {
            return;
        };
        if attach(vm, &mut env, std::ptr::null_mut()) != 0 || env.is_null() {
            return;
        }
        let activity = get_activity();
        if activity.is_null() {
            return;
        }
        let Some(get_object_class) = (**env).GetObjectClass else {
            return;
        };
        let class = get_object_class(env, activity);
        if class.is_null() {
            clear_jni_exception(env);
            return;
        }
        let Some(get_method_id) = (**env).GetMethodID else {
            clear_jni_exception(env);
            return;
        };
        let method = get_method_id(
            env,
            class,
            b"appendDiagnostic\\0".as_ptr() as _,
            b"(Ljava/lang/String;)V\\0".as_ptr() as _,
        );
        if method.is_null() {
            clear_jni_exception(env);
            if let Some(delete_local_ref) = (**env).DeleteLocalRef {
                delete_local_ref(env, class);
            }
            return;
        }
        let Some(new_string) = (**env).NewString else {
            clear_jni_exception(env);
            if let Some(delete_local_ref) = (**env).DeleteLocalRef {
                delete_local_ref(env, class);
            }
            return;
        };
        let utf16: Vec<jni_sys::jchar> = message.encode_utf16().take(4096).collect();
        let java_message = new_string(env, utf16.as_ptr(), utf16.len() as jni_sys::jsize);
        if java_message.is_null() {
            clear_jni_exception(env);
            if let Some(delete_local_ref) = (**env).DeleteLocalRef {
                delete_local_ref(env, class);
            }
            return;
        }
        if let Some(call_void_method) = (**env).CallVoidMethod {
            call_void_method(env, activity, method, java_message);
        }
        clear_jni_exception(env);
        if let Some(delete_local_ref) = (**env).DeleteLocalRef {
            delete_local_ref(env, java_message);
            delete_local_ref(env, class);
        }
    }
}
"""
    source = replace_once(
        source,
        attach_marker,
        attach_marker + diagnostic_writer,
        "JNI diagnostic writer",
    )
    jni_path.write_text(source, encoding="utf-8")

    log_path = platform_root / "src/log.rs"
    source = log_path.read_text(encoding="utf-8")
    function_marker = """pub fn log_with_level(file_name:&str, line_start:u32, column_start:u32, line_end:u32, column_end:u32, message:String, level:LogLevel){
    // lets send out our log message on the studio websocket 
"""
    function_start = """pub fn log_with_level(file_name:&str, line_start:u32, column_start:u32, line_end:u32, column_end:u32, message:String, level:LogLevel){
    #[cfg(target_os = "android")]
    let android_diagnostic = if should_persist_android_diagnostic(&message, level) {
        Some(format!("{}:{}:{} {:?}: {}", file_name, line_start + 1, column_start + 1, level, message))
    } else {
        None
    };

    // lets send out our log message on the studio websocket 
"""
    source = replace_once(source, function_marker, function_start, "Android diagnostic log filter")
    send_marker = """        Cx::send_studio_message(AppToStudio::LogItem(StudioLogItem{
            file_name: file_name.to_string(),
            line_start,
            column_start,
            line_end,
            column_end,
            message,
            explanation: None,
            level
        }));
    }
}
"""
    send_replacement = """        Cx::send_studio_message(AppToStudio::LogItem(StudioLogItem{
            file_name: file_name.to_string(),
            line_start,
            column_start,
            line_end,
            column_end,
            message,
            explanation: None,
            level
        }));
    }

    #[cfg(target_os = "android")]
    if let Some(diagnostic) = android_diagnostic {
        crate::os::linux::android::android_jni::append_diagnostic(&diagnostic);
    }
}
"""
    source = replace_once(source, send_marker, send_replacement, "Android diagnostic log sink")
    source += """

#[cfg(target_os = "android")]
fn should_persist_android_diagnostic(message: &str, level: LogLevel) -> bool {
    let message = message.to_ascii_lowercase();
    if message.contains("suap_diagnostic") || message.contains("panic") {
        return true;
    }
    matches!(level, LogLevel::Error | LogLevel::Panic)
        && ["egl", "gles", "opengl", "shader", "surface", "gl_", "renderer", "graphics"]
            .iter()
            .any(|marker| message.contains(marker))
}
"""
    log_path.write_text(source, encoding="utf-8")

    opengl_path = platform_root / "src/os/linux/opengl.rs"
    source = opengl_path.read_text(encoding="utf-8")
    for shader_kind, shader_variable, shader_source in (
        ("vertex", "vs", "vertex"),
        ("fragment", "fs", "pixel"),
    ):
        marker = f'''                if let Some(error) = Self::opengl_has_shader_error(gl, true, {shader_variable} as usize, &{shader_source}) {{
                    panic!("ERROR::SHADER::{shader_kind.upper()}::COMPILATION_FAILED\\n{{}}", error);
                }}'''
        replacement = f'''                if let Some(error) = Self::opengl_has_shader_error(gl, true, {shader_variable} as usize, &{shader_source}) {{
                    #[cfg(target_os = "android")]
                    {{
                        let compiler_log = error.split_once("\\n1:").map(|(log, _)| log).unwrap_or(error.as_str());
                        crate::error!("SUAP_DIAGNOSTIC: shader_{shader_kind}_compile_failed: {{}}", compiler_log);
                    }}
                    panic!("ERROR::SHADER::{shader_kind.upper()}::COMPILATION_FAILED\\n{{}}", error);
                }}'''
        source = replace_once(
            source,
            marker,
            replacement,
            f"OpenGL ES {shader_kind} shader diagnostic",
        )

    link_marker = '''                if let Some(error) = Self::opengl_has_shader_error(gl, false, program as usize, "") {
                    panic!("ERROR::SHADER::LINK::COMPILATION_FAILED\\n{}", error);
                }'''
    link_replacement = '''                if let Some(error) = Self::opengl_has_shader_error(gl, false, program as usize, "") {
                    #[cfg(target_os = "android")]
                    crate::error!("SUAP_DIAGNOSTIC: shader_program_link_failed: {}", error);
                    panic!("ERROR::SHADER::LINK::COMPILATION_FAILED\\n{}", error);
                }'''
    source = replace_once(source, link_marker, link_replacement, "OpenGL ES program link diagnostic")
    source = replace_once(
        source,
        "    pub fn opengl_compile_shaders(&mut self) {\n        //let p = profile_start();\n",
        "    pub fn opengl_compile_shaders(&mut self) {\n"
        '        #[cfg(target_os = "android")]\n'
        "        let compile_count = self.draw_shaders.compile_set.len();\n"
        "        //let p = profile_start();\n",
        "OpenGL ES shader count",
    )
    source = replace_once(
        source,
        "        self.draw_shaders.compile_set.clear();\n    }\n",
        "        self.draw_shaders.compile_set.clear();\n"
        '        #[cfg(target_os = "android")]\n'
        "        if compile_count > 0 {\n"
        '            crate::log!("SUAP_DIAGNOSTIC: renderer_shader_compilation_completed count={}", compile_count);\n'
        "        }\n"
        "    }\n",
        "OpenGL ES shader completion marker",
    )
    opengl_path.write_text(source, encoding="utf-8")

    android_path = platform_root / "src/os/linux/android/android.rs"
    source = android_path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        """        std::panic::set_hook(Box::new(|info| {
            crate::log!("Custom panic hook: {}", info);
        }));
        
        android_jni::jni_set_activity(activity_handle);
        android_jni::jni_set_from_java_tx(from_java_tx);
""",
        """        android_jni::jni_set_activity(activity_handle);
        crate::log!("SUAP_DIAGNOSTIC: native Android entry started");
        std::panic::set_hook(Box::new(|info| {
            let location = info.location().map(|location| {
                format!("{}:{}:{}", location.file(), location.line(), location.column())
            }).unwrap_or_else(|| "unknown".to_string());
            crate::log!("SUAP_DIAGNOSTIC: rust_panic location={}", location);
        }));
        android_jni::jni_set_from_java_tx(from_java_tx);
""",
        "Android panic hook order",
    )
    source = replace_once(
        source,
        """            let mut cx = startup();
            cx.android_load_dependencies();
            let mut libegl = LibEgl::try_load().expect("Cant load LibEGL");
""",
        """            crate::log!("SUAP_DIAGNOSTIC: app startup callback entered");
            let mut cx = startup();
            cx.android_load_dependencies();
            crate::log!("SUAP_DIAGNOSTIC: loading EGL library");
            let mut libegl = LibEgl::try_load().expect("Cant load LibEGL");
            crate::log!("SUAP_DIAGNOSTIC: EGL library loaded");
""",
        "Android startup stage markers",
    )
    android_path.write_text(source, encoding="utf-8")


def main(makepad_root):
    root = Path(makepad_root)
    patch_activity(root)
    patch_d8_diagnostics_class(root)
    patch_rust_logging(root / "platform")
    print("Enabled bounded Android startup, renderer, and panic logs in Documents/SUAP.")


def patch_cargo_registry():
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    platform_sources = sorted(cargo_home.glob("registry/src/*/makepad-platform-1.0.0"))
    if len(platform_sources) != 1:
        raise ValueError(
            "expected exactly one fetched makepad-platform 1.0.0 registry source under "
            f"{cargo_home}, found {len(platform_sources)}; run cargo fetch first"
        )
    patch_rust_logging(platform_sources[0])
    print(f"Patched Rust diagnostics in {platform_sources[0]}.")


if __name__ == "__main__":
    try:
        if len(sys.argv) == 2 and sys.argv[1] == "--registry":
            patch_cargo_registry()
        elif len(sys.argv) == 2:
            main(sys.argv[1])
        else:
            raise ValueError(
                "usage: patch-makepad-android-diagnostics.py MAKEPAD_ROOT | --registry"
            )
    except (OSError, ValueError) as error:
        print(f"Failed to patch Makepad Android diagnostics: {error}", file=sys.stderr)
        raise SystemExit(1)

