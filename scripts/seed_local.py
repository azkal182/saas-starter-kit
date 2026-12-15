#!/usr/bin/env python3
"""Run the guarded seed against the currently running local Compose database."""
import os
import subprocess
import sys
from urllib.parse import quote

import dev_backend


def main():
    if not dev_backend.ENV_FILE.is_file():
        raise ValueError("Create a private local .env first")
    app = dev_backend.resolved_environment(dev_backend.APP, "postgres")
    password = app["SAAS_DEV_MIGRATION_PASSWORD"]
    if app["APP_ENV"] != "development" or not password or "replace-with" in password:
        raise ValueError("Configure development and a generated migration password")
    address = dev_backend.compose(dev_backend.APP, "port", "postgres", "5432", capture=True).strip()
    host, port = address.rsplit(":", 1)
    if host != "127.0.0.1" or not port.isdigit():
        raise ValueError("Local PostgreSQL must be running and bound to loopback")
    env = os.environ.copy()
    env["APP_ENV"] = "development"
    env["MIGRATION_DATABASE_URL"] = f"postgresql://saas_migration:{quote(password, safe='')}@{host}:{port}/saas_dev"
    subprocess.run(["cargo", "run", "--locked", "-p", "saas-api", "--bin", "seed"], cwd=dev_backend.ROOT, env=env, check=True)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        print(f"Cannot run local seed: {type(error).__name__}", file=sys.stderr)
        sys.exit(1)
