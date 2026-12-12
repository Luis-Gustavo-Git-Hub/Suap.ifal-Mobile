#!/usr/bin/env python3
"""Regression checks for Makepad's Android diagnostic writer patch."""

import importlib.util
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
PATCH_PATH = ROOT / ".github/scripts/patch-makepad-android-diagnostics.py"
SPEC = importlib.util.spec_from_file_location("makepad_diagnostics_patch", PATCH_PATH)
PATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PATCH)


ACTIVITY_STUB = '''import android.content.Context;
class MakepadActivity {
    //% MAIN_ACTIVITY_BODY

    private MakepadSurface view;
    public MakepadSurface(Context context){
        super(context);
    }
    public void surfaceCreated(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceCreated");
        Surface surface = holder.getSurface();
    }
    public void surfaceDestroyed(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceDestroyed");
        Surface surface = holder.getSurface();
    }
    public void surfaceChanged(SurfaceHolder holder,
                               int format,
                               int width,
                               int height) {
        Log.i("SAPP", "surfaceChanged");
        Surface surface = holder.getSurface();
    }
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        this.requestWindowFeature(Window.FEATURE_NO_TITLE);
    }
    protected void onStart() {
        super.onStart();
    }
    protected void onResume() {
        super.onResume();
        MakepadNative.activityOnResume();
    }
    protected void onPause() {
        super.onPause();
    }
    protected void onStop() {
        super.onStop();
    }
    protected void onDestroy() {
        super.onDestroy();
    }
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        MakepadNative.activityOnWindowFocusChanged(hasFocus);
    }
}
'''


class AndroidDiagnosticsPatchTests(unittest.TestCase):
    def patched_activity(self):
        temporary = tempfile.TemporaryDirectory()
        root = Path(temporary.name)
        activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
        activity.parent.mkdir(parents=True)
        activity.write_text(ACTIVITY_STUB, encoding="utf-8")
        PATCH.patch_activity(root)
        return temporary, activity.read_text(encoding="utf-8")

    def test_each_write_closes_the_media_store_stream_and_keeps_a_private_copy(self):
        temporary, source = self.patched_activity()
        with temporary:
            self.assertIn("private static Uri diagnosticsUri;", source)
            self.assertIn("private static File diagnosticsPrivateFile;", source)
            self.assertIn("webview_provider=", source)
            self.assertIn("device=", source)
            self.assertIn("publishedRows <= 0", source)
            self.assertNotIn("OutputStream diagnosticsOutput", source)
            self.assertEqual(source.count('openOutputStream(diagnosticsUri, "wa")'), 1)
            self.assertIn(
                'try (OutputStream output = getContentResolver().openOutputStream(diagnosticsUri, "wa"))',
                source,
            )
            self.assertIn("new FileOutputStream(diagnosticsPrivateFile, true)", source)
            self.assertIn("diagnosticsUri = null;", source)
            self.assertIn("continuing with app storage", source)

    def test_logs_lifecycle_and_surface_loss(self):
        temporary, source = self.patched_activity()
        with temporary:
            for marker in (
                "activity_onCreate",
                "activity_onStart",
                "activity_onResume",
                "activity_onPause",
                "activity_onStop",
                "activity_onDestroy",
                "surface_created",
                "surface_changed width=",
                "surface_destroyed",
                "window_focus=",
            ):
                self.assertIn(marker, source)

    def test_d8_receives_webchrome_and_diagnostics_nested_classes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            compile_file = root / "tools/cargo_makepad/src/android/compile.rs"
            compile_file.parent.mkdir(parents=True)
            compile_file.write_text(
                '            (compiled_java_classes_dir.join("MakepadActivity$1.class").to_str().unwrap()),\n'
                '            (compiled_java_classes_dir.join("MakepadActivity$2.class").to_str().unwrap()),\n'
                '            (compiled_java_classes_dir.join("MakepadActivity$3.class").to_str().unwrap()),\n'
                '            (compiled_java_classes_dir.join("MakepadActivity$4.class").to_str().unwrap()),\n',
                encoding="utf-8",
            )
            PATCH.patch_d8_diagnostics_class(root)
            source = compile_file.read_text(encoding="utf-8")
            self.assertIn('MakepadActivity$5.class', source)
            self.assertIn('MakepadActivity$DiagnosticsExceptionHandler.class', source)

    def test_smoke_collects_shared_and_private_diagnostic_files(self):
        smoke = (ROOT / ".github/scripts/makepad-android-smoke.sh").read_text(encoding="utf-8")
        self.assertIn("/sdcard/Documents/SUAP", smoke)
        self.assertIn(
            "/sdcard/Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP", smoke
        )
        self.assertIn("awk '!seen[$0]++'", smoke)


if __name__ == "__main__":
    unittest.main(verbosity=2)
