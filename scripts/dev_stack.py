#!/usr/bin/env python3
"""Run the local backend and Vite together without detaching their processes."""
import os
from pathlib import Path
import queue
import re
import signal
import subprocess
import sys
import threading
import time

ROOT = Path(__file__).resolve().parent.parent
API_ADDRESS = re.compile(r"^API liveness listening on (127\.0\.0\.1:\d+)$")


def stop_process(process):
    if process is None:
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.wait()


def main():
    port = os.environ.get("WEB_PORT", "5173")
    if not port.isascii() or not port.isdigit() or not 1 <= int(port) <= 65535:
        raise ValueError("WEB_PORT must be a port number between 1 and 65535")

    # Fail before starting Compose if the frontend prerequisites are missing.
    subprocess.run(["pnpm", "api:build"], cwd=ROOT, check=True)
    backend = None
    web = None
    try:
        backend = subprocess.Popen(
            [sys.executable, "scripts/dev_backend.py"], cwd=ROOT,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            bufsize=1, start_new_session=True,
        )
        addresses = queue.Queue()

        def forward_backend_output():
            for line in backend.stdout:
                print(line, end="", flush=True)
                match = API_ADDRESS.match(line.strip())
                if match:
                    addresses.put(match.group(1))

        threading.Thread(target=forward_backend_output, daemon=True).start()
        while True:
            try:
                address = addresses.get(timeout=0.2)
                break
            except queue.Empty:
                if backend.poll() is not None:
                    raise RuntimeError("Backend exited before the API became available")

        env = os.environ.copy()
        env["VITE_API_PROXY_TARGET"] = f"http://{address}"
        print(f"Starting frontend on http://127.0.0.1:{port}; API proxy: http://{address}", flush=True)
        web = subprocess.Popen(
            ["pnpm", "--filter", "@saas/web", "exec", "vite", "--host", "127.0.0.1", "--port", port, "--strictPort"],
            cwd=ROOT, env=env, start_new_session=True,
        )
        while True:
            for name, process in (("Backend", backend), ("Frontend", web)):
                status = process.poll()
                if status is not None:
                    raise RuntimeError(f"{name} exited unexpectedly (status {status})")
            time.sleep(0.2)
    finally:
        stop_process(web)
        stop_process(backend)


def interrupt(_signum, _frame):
    raise KeyboardInterrupt


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupt)
    try:
        main()
    except KeyboardInterrupt:
        print("\nLocal API and frontend stopped. Use make dev-down to stop Compose services.", flush=True)
    except (ValueError, RuntimeError, OSError, subprocess.CalledProcessError) as error:
        print(f"Cannot start local stack: {error}", file=sys.stderr)
        sys.exit(1)
