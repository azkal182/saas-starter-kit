#!/usr/bin/env python3
"""Create local development credentials once, without overwriting existing data."""
import argparse
import base64
import os
from pathlib import Path
import secrets
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--path", type=Path, default=Path(os.environ.get("SAAS_DEV_ENV_FILE", ROOT / ".env")))
    parser.add_argument("--fill-placeholders", action="store_true", help="replace only unchanged example credentials in an existing file")
    args = parser.parse_args()
    passwords = [secrets.token_hex(32) for _ in range(5)]
    # Rauthy's bootstrap password may enforce a stronger character policy.
    idp_admin = "Local!A1" + secrets.token_hex(32)
    key = base64.b64encode(secrets.token_bytes(32)).decode("ascii")
    session_key = base64.b64encode(secrets.token_bytes(32)).decode("ascii")
    values = {
        "APP_ENV": "development",
        "SAAS_DEV_POSTGRES_PASSWORD": passwords[0],
        "SAAS_DEV_MIGRATION_PASSWORD": passwords[1],
        "SAAS_DEV_RUNTIME_PASSWORD": passwords[2],
        "SAAS_DEV_POSTGRES_PORT": "55432",
        "SAAS_DEV_IDP_ADMIN_DB_PASSWORD": passwords[3],
        "SAAS_DEV_IDP_DB_PASSWORD": passwords[4],
        "SAAS_DEV_IDP_ADMIN_PASSWORD": idp_admin,
        "SAAS_DEV_IDP_ENCRYPTION_KEY": key,
        "SESSION_ENCRYPTION_KEY": session_key,
    }
    if args.fill_placeholders:
        fill_placeholders(args.path, values)
        return
    # O_EXCL also refuses an existing symlink. Never replace existing secrets.
    fd = os.open(args.path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w", encoding="utf-8") as target:
        target.write("# Local development only. Keep this file private.\n")
        for name, value in values.items():
            target.write(f"{name}={value}\n")
    print(f"Created local environment file: {args.path}")


def fill_placeholders(path, values):
    # Read without following a final symlink and never replace an unexpected file.
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd, encoding="utf-8") as source:
        before = os.fstat(source.fileno())
        original = source.read()
    example = (ROOT / ".env.example").read_text(encoding="utf-8")
    examples = dict(line.split("=", 1) for line in example.splitlines() if line and not line.startswith("#") and "=" in line)
    lines = original.splitlines(keepends=True)
    names = [line.split("=", 1)[0] for line in lines if line and not line.lstrip().startswith("#") and "=" in line]
    if len(names) != len(set(names)):
        raise ValueError("Duplicate environment keys; file was not changed")
    changed = False
    for index, line in enumerate(lines):
        name, separator, value = line.rstrip("\r\n").partition("=")
        if separator and name in values and name in examples and examples[name].startswith("replace-with-") and value == examples[name]:
            ending = line[len(line.rstrip("\r\n")):]
            lines[index] = f"{name}={values[name]}{ending}"
            changed = True
    if not changed:
        print("No example credentials to replace; file was not changed.")
        return
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, prefix=".env-setup-", delete=False) as target:
            temporary = target.name
            target.write("".join(lines))
            target.flush()
            os.fsync(target.fileno())
        current = os.lstat(path)
        if (current.st_dev, current.st_ino, current.st_mtime_ns, current.st_size) != (before.st_dev, before.st_ino, before.st_mtime_ns, before.st_size):
            raise ValueError("Environment file changed during setup; it was not replaced")
        os.replace(temporary, path)
        temporary = None
    finally:
        if temporary is not None:
            os.unlink(temporary)
    print("Replaced unchanged example credentials; existing settings were preserved.")


if __name__ == "__main__":
    try:
        main()
    except FileExistsError:
        print("Environment file already exists; it was not changed.", file=sys.stderr)
        sys.exit(1)
    except OSError as error:
        print(f"Unable to create environment file: {error.strerror}", file=sys.stderr)
        sys.exit(1)
    except ValueError as error:
        print(f"Unable to prepare environment file: {error}", file=sys.stderr)
        sys.exit(1)
