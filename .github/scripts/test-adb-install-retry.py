#!/usr/bin/env python3
"""Exercise transient and permanent failures in the Android smoke installer."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / ".github/scripts/adb-install-retry.sh"


MOCK_ADB = r'''#!/usr/bin/env python3
import os
import sys
from pathlib import Path

args = sys.argv[1:]
events = Path(os.environ["ADB_MOCK_EVENTS"])
with events.open("a", encoding="utf-8") as stream:
    stream.write(" ".join(args) + "\n")

if "install" in args:
    count_file = Path(os.environ["ADB_MOCK_INSTALL_COUNT"])
    count = int(count_file.read_text() if count_file.exists() else "0")
    count_file.write_text(str(count + 1))
    results = os.environ["ADB_MOCK_INSTALL_RESULTS"].split(",")
    result = results[min(count, len(results) - 1)]
    if result == "success":
        print("Success")
        raise SystemExit(0)
    if result == "permanent":
        print("Failure [INSTALL_FAILED_NO_MATCHING_ABIS]")
        raise SystemExit(1)
    print("cmd: Failure calling service package: Broken pipe (32)")
    raise SystemExit(1)

if "get-state" in args:
    print("device")
elif "list" in args and "packages" in args:
    print("package:android")
'''


class AdbInstallRetryTests(unittest.TestCase):
    def run_installer(self, outcomes):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        temp = Path(temporary.name)
        bin_dir = temp / "bin"
        bin_dir.mkdir()
        adb = bin_dir / "adb"
        adb.write_text(MOCK_ADB, encoding="utf-8")
        adb.chmod(0o755)
        sleep = bin_dir / "sleep"
        sleep.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        sleep.chmod(0o755)
        env = os.environ.copy()
        env.update(
            PATH=f"{bin_dir}:{env['PATH']}",
            ADB_MOCK_EVENTS=str(temp / "events"),
            ADB_MOCK_INSTALL_COUNT=str(temp / "install-count"),
            ADB_MOCK_INSTALL_RESULTS=outcomes,
        )
        result = subprocess.run(
            ["bash", "-c", 'source "$1"; adb_install_retry emulator-5554 app.apk', "_", str(HELPER)],
            check=False,
            capture_output=True,
            text=True,
            env=env,
        )
        events = (temp / "events").read_text(encoding="utf-8").splitlines()
        return result, events

    def test_retries_package_service_broken_pipe_and_installs(self):
        result, events = self.run_installer("transient,success")

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Success", result.stdout)
        self.assertEqual(sum("install" in event for event in events), 2)
        self.assertTrue(any("kill-server" in event for event in events))
        self.assertTrue(any("wait-for-device" in event for event in events))

    def test_does_not_retry_permanent_apk_install_error(self):
        result, events = self.run_installer("permanent,success")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("INSTALL_FAILED_NO_MATCHING_ABIS", result.stderr)
        self.assertEqual(sum("install" in event for event in events), 1)
        self.assertFalse(any("kill-server" in event for event in events))

    def test_stops_after_five_repeated_transient_failures(self):
        result, events = self.run_installer("transient")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("after 5 attempts", result.stderr)
        self.assertEqual(sum("install" in event for event in events), 5)


if __name__ == "__main__":
    unittest.main()
