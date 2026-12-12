#!/usr/bin/env python3

import tempfile
import unittest
from pathlib import Path

from importlib.machinery import SourceFileLoader

resolver = SourceFileLoader(
    "makepad_launcher_resolver", str(Path(__file__).with_name("resolve-makepad-launcher.py"))
).load_module()


class ResolveMakepadLauncherTests(unittest.TestCase):
    def setUp(self):
        self.tempdir = tempfile.TemporaryDirectory()
        self.manifest = Path(self.tempdir.name) / "AndroidManifest.xml"

    def tearDown(self):
        self.tempdir.cleanup()

    def write_manifest(self, activity_attributes, filters):
        self.manifest.write_text(
            f"""<manifest xmlns:android="http://schemas.android.com/apk/res/android">
              <application><activity {activity_attributes}>{filters}</activity></application>
            </manifest>""",
            encoding="utf-8",
        )

    def test_uses_package_manager_resolution_when_available(self):
        self.write_manifest('android:name=".Fallback" android:exported="true"', "")
        result = resolver.resolve_launcher(
            self.manifest,
            "org.ifal.suapmobile.prototype",
            "No activity found\norg.ifal.suapmobile.prototype/.MakepadApp\n",
        )
        self.assertEqual(result, "org.ifal.suapmobile.prototype/.MakepadApp")

    def test_falls_back_to_exported_main_launcher_activity(self):
        self.write_manifest(
            'android:name=".MakepadApp" android:exported="true"',
            """<intent-filter>
              <action android:name="android.intent.action.MAIN"/>
              <category android:name="android.intent.category.LAUNCHER"/>
            </intent-filter>""",
        )
        self.assertEqual(
            resolver.resolve_launcher(
                self.manifest,
                "org.ifal.suapmobile.prototype",
                "No activity found",
            ),
            "org.ifal.suapmobile.prototype/.MakepadApp",
        )

    def test_rejects_nonexported_or_nonlauncher_activity(self):
        launcher_filter = """<intent-filter>
          <action android:name="android.intent.action.MAIN"/>
          <category android:name="android.intent.category.LAUNCHER"/>
        </intent-filter>"""
        self.write_manifest('android:name=".Hidden" android:exported="false"', launcher_filter)
        self.assertIsNone(
            resolver.resolve_launcher(self.manifest, "org.ifal.suapmobile.prototype", "")
        )
        self.write_manifest(
            'android:name=".NotLauncher" android:exported="true"',
            "<intent-filter><action android:name=\"android.intent.action.VIEW\"/></intent-filter>",
        )
        self.assertIsNone(
            resolver.resolve_launcher(self.manifest, "org.ifal.suapmobile.prototype", "")
        )


if __name__ == "__main__":
    unittest.main()
