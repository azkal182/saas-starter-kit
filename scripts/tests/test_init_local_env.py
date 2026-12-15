import base64
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "init_local_env.py"


class LocalEnvironmentTests(unittest.TestCase):
    def test_secrets_are_private_distinct_and_existing_file_is_preserved(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / ".env"
            result = subprocess.run([sys.executable, str(SCRIPT), "--path", str(path)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(stat.S_IMODE(path.stat().st_mode) & 0o077, 0)
            original = path.read_text()
            entries = dict(line.split("=", 1) for line in original.splitlines() if line and not line.startswith("#"))
            self.assertEqual(entries["APP_ENV"], "development")
            passwords = [value for name, value in entries.items() if name.endswith("PASSWORD")]
            self.assertEqual(len(passwords), 6)
            self.assertEqual(len(set(passwords)), 6)
            self.assertTrue(all(len(value) >= 32 for value in passwords))
            self.assertTrue(all(value not in result.stdout + result.stderr for value in passwords))
            self.assertNotIn(entries["SAAS_DEV_IDP_ENCRYPTION_KEY"], result.stdout + result.stderr)
            self.assertEqual(len(base64.b64decode(entries["SAAS_DEV_IDP_ENCRYPTION_KEY"], validate=True)), 32)
            second = subprocess.run([sys.executable, str(SCRIPT), "--path", str(path)], capture_output=True, text=True)
            self.assertNotEqual(second.returncode, 0)
            self.assertEqual(path.read_text(), original)

    def test_symlink_is_not_followed(self):
        with tempfile.TemporaryDirectory() as directory:
            destination = Path(directory) / "existing"
            destination.write_text("preserve")
            link = Path(directory) / ".env"
            os.symlink(destination, link)
            result = subprocess.run([sys.executable, str(SCRIPT), "--path", str(link)], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(destination.read_text(), "preserve")

    def test_fill_placeholders_preserves_existing_settings_and_rejects_duplicates(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / ".env"
            example = SCRIPT.parent.parent / ".env.example"
            path.write_text(example.read_text().replace("MIDTRANS_SERVER_KEY=", "MIDTRANS_SERVER_KEY=synthetic-user-value"))
            result = subprocess.run([sys.executable, str(SCRIPT), "--path", str(path), "--fill-placeholders"], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            contents = path.read_text()
            self.assertIn("MIDTRANS_SERVER_KEY=synthetic-user-value", contents)
            self.assertNotIn("SAAS_DEV_POSTGRES_PASSWORD=replace-with", contents)
            self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o600)
            result = subprocess.run([sys.executable, str(SCRIPT), "--path", str(path), "--fill-placeholders"], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0)
            self.assertEqual(path.read_text(), contents)
            path.write_text(contents + "MIDTRANS_SERVER_KEY=duplicate\n")
            original = path.read_text()
            result = subprocess.run([sys.executable, str(SCRIPT), "--path", str(path), "--fill-placeholders"], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(path.read_text(), original)


if __name__ == "__main__":
    unittest.main()
