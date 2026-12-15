import os
import subprocess
import sys
import unittest
from unittest.mock import patch

from scripts import dev_stack


class DevStackTests(unittest.TestCase):
    def test_invalid_web_port_fails_before_starting_services(self):
        with patch.dict(os.environ, {"WEB_PORT": "0"}), patch.object(
            dev_stack.subprocess, "run"
        ) as run:
            with self.assertRaisesRegex(ValueError, "WEB_PORT"):
                dev_stack.main()
            run.assert_not_called()

    def test_stop_process_terminates_running_process(self):
        process = subprocess.Popen(
            [sys.executable, "-c", "import time; time.sleep(60)"],
            start_new_session=True,
        )
        try:
            dev_stack.stop_process(process)
            self.assertIsNotNone(process.poll())
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()


if __name__ == "__main__":
    unittest.main()
