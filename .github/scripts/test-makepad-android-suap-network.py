#!/usr/bin/env python3
"""Regression checks for the generated Android SUAP adapter patch."""

import importlib.util
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
PATCH_PATH = ROOT / ".github/scripts/patch-makepad-android-suap-network.py"
SPEC = importlib.util.spec_from_file_location("suap_network_patch", PATCH_PATH)
PATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PATCH)


ACTIVITY_STUB = """import android.widget.LinearLayout;
class MakepadActivity {
    private MakepadSurface view;
    public void onCreate() {
        ResizingLayout layout = new ResizingLayout(this);
        layout.addView(view);
        setContentView(layout);
    }
    public void requestHttp(long id, long metadataId, String url, String method, String headers, byte[] body) {}
    public void openWebSocket() {}
    public void onBackPressed() {
        super.onBackPressed();
        MakepadNative.onBackPressed();
    }
    protected void onDestroy() {
        super.onDestroy();
        MakepadNative.activityOnDestroy();
    }
}
"""


class AndroidAdapterPatchTests(unittest.TestCase):
    def test_profile_save_action_does_not_start_suap_authentication(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        save_action = source.split("    fn save_credentials(", 1)[1].split(
            "    fn request_saved_credentials(", 1
        )[0]
        self.assertIn("suap-native://credentials/save", save_action)
        self.assertNotIn("LoginFlow::begin", save_action)
        self.assertNotIn("send_auth_request", save_action)
        self.assertNotIn("SUAP_ORIGIN", save_action)

    def test_credentials_are_keystore_encrypted_and_local_only(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('Cipher.getInstance("AES/GCM/NoPadding")', patched)
        self.assertIn('KeyStore.getInstance("AndroidKeyStore")', patched)
        self.assertIn('new File(getFilesDir(), "suap_secure")', patched)
        self.assertIn('"suap-native://credentials/save".equals(url)', patched)
        self.assertIn('"suap-native://credentials/load".equals(url)', patched)
        self.assertIn("Os.rename(temporary.getAbsolutePath(), destination.getAbsolutePath())", patched)
        self.assertNotIn("class SuapLocalResponse", patched)
        self.assertLess(
            patched.index("handleSuapCredentialsRequest(id, metadataId, url, body)"),
            patched.index("new MakepadNetwork()"),
        )
        self.assertNotIn("Log.", patched[patched.index("private void handleSuapCredentialsRequest"):])


if __name__ == "__main__":
    unittest.main()
