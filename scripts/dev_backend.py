#!/usr/bin/env python3
"""Run the incomplete Slice 0 backend locally with isolated Compose services."""
import base64
import json
import os
from pathlib import Path
import secrets
import ssl
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parent.parent
ENV_FILE = Path(os.environ.get("SAAS_DEV_ENV_FILE", ROOT / ".env")).resolve()
APP = ROOT / "infra/compose/compose.yaml"
IDENTITY = ROOT / "infra/compose/identity.yaml"


def compose(file, *args, capture=False):
    return subprocess.run(
        ["docker", "compose", "--env-file", str(ENV_FILE), "-f", str(file), *args],
        cwd=ROOT, check=True, text=True, capture_output=capture,
    ).stdout


def resolved_environment(file, service):
    config = json.loads(compose(file, "config", "--format", "json", capture=True))
    return config["services"][service]["environment"]


def validate_secrets(app, db, idp):
    if app["APP_ENV"] != "development":
        raise ValueError("The local stack only supports APP_ENV=development")
    values = [
        app["POSTGRES_PASSWORD"], app["SAAS_DEV_MIGRATION_PASSWORD"],
        app["SAAS_DEV_RUNTIME_PASSWORD"], db["POSTGRES_PASSWORD"],
        db["SAAS_DEV_IDP_DB_PASSWORD"], idp["BOOTSTRAP_ADMIN_PASSWORD_PLAIN"],
    ]
    if any(not value or "replace-with" in value for value in values) or len(set(values)) != len(values):
        raise ValueError("Set distinct, generated local passwords in the environment file")
    key = idp["ENC_KEYS"].removeprefix("dev/")
    try:
        decoded_key = base64.b64decode(key, validate=True)
    except ValueError as error:
        raise ValueError("Set SAAS_DEV_IDP_ENCRYPTION_KEY to a base64-encoded 32-byte key") from error
    if len(decoded_key) != 32:
        raise ValueError("Set SAAS_DEV_IDP_ENCRYPTION_KEY to a base64-encoded 32-byte key")


def wait_for_identity():
    # LOCAL_TEST uses a self-signed certificate and is restricted to localhost.
    context = ssl._create_unverified_context()
    url = "https://localhost:8443/auth/v1/.well-known/openid-configuration"
    for _ in range(75):
        try:
            with urlopen(url, context=context, timeout=1) as response:
                metadata = json.load(response)
            if metadata.get("issuer") == "https://localhost:8443/auth/v1/":
                return
            raise ValueError("Unexpected Rauthy issuer")
        except (OSError, TimeoutError):
            time.sleep(1)
    raise RuntimeError("Local Rauthy discovery did not become available")


def ensure_dev_client_registered(web_port):
    context = ssl._create_unverified_context()
    url = (
        "https://localhost:8443/auth/v1/oidc/authorize"
        f"?response_type=code&client_id=saas-web"
        f"&redirect_uri={quote(f'http://127.0.0.1:{web_port}/api/v1/auth/callback', safe='')}"
        "&scope=openid&state=probe&nonce=probe"
        "&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        "&code_challenge_method=S256"
    )
    try:
        with urlopen(url, context=context, timeout=3):
            return
    except Exception as error:
        if getattr(error, "code", None) == 404:
            raise RuntimeError(
                "Local Rauthy volume was initialized without client 'saas-web'. "
                "Reset the dev identity volume once with: "
                "make dev-down && docker volume rm compose_identity_postgres_data"
            ) from error


def identity_compose(override_file, *args):
    return subprocess.run(
        [
            "docker",
            "compose",
            "--env-file",
            str(ENV_FILE),
            "-f",
            str(IDENTITY),
            "-f",
            str(override_file),
            *args,
        ],
        cwd=ROOT,
        check=True,
        text=True,
    )


def main():
    if not ENV_FILE.is_file():
        raise ValueError("Create a local environment file from .env.example first")
    app = resolved_environment(APP, "postgres")
    db = resolved_environment(IDENTITY, "identity-db")
    idp = resolved_environment(IDENTITY, "identity")
    validate_secrets(app, db, idp)

    web_port = os.environ.get("WEB_PORT", "5173")
    with tempfile.TemporaryDirectory(prefix="saas-dev-idp-") as tmpdir:
        tmp = Path(tmpdir)
        bootstrap_dir = tmp / "bootstrap"
        bootstrap_dir.mkdir(mode=0o755)
        tmp.chmod(0o755)
        bootstrap_dir.chmod(0o755)

        redirect_uris = [
            f"http://127.0.0.1:{web_port}/api/v1/auth/callback",
            f"http://localhost:{web_port}/api/v1/auth/callback",
        ]
        (bootstrap_dir / "clients.json").write_text(
            json.dumps(
                [
                    {
                        "id": "saas-web",
                        "name": "SaaS Starter Kit Local Dev",
                        "secret": None,
                        "redirect_uris": redirect_uris,
                        "enabled": True,
                        "flows_enabled": ["authorization_code", "refresh_token"],
                        "access_token_alg": "EdDSA",
                        "id_token_alg": "EdDSA",
                        "auth_code_lifetime": 60,
                        "access_token_lifetime": 300,
                        "scopes": ["openid", "profile", "email"],
                        "default_scopes": ["openid", "profile", "email"],
                        "challenges": ["S256"],
                        "force_mfa": False,
                    }
                ]
            ),
            encoding="utf-8",
        )
        (bootstrap_dir / "users.json").write_text(
            json.dumps(
                [
                    {
                        "email": "dev-user@example.com",
                        "given_name": "Dev",
                        "family_name": "User",
                        "password": {"Plain": "LocalDev-Testing-123!"},
                        "roles": ["user"],
                        "enabled": True,
                        "email_verified": True,
                    }
                ]
            ),
            encoding="utf-8",
        )
        (bootstrap_dir / "clients.json").chmod(0o644)
        (bootstrap_dir / "users.json").chmod(0o644)
        override_file = tmp / "identity-override.yaml"
        override_file.write_text(
            "\n".join(
                [
                    "services:",
                    "  identity:",
                    "    environment:",
                    "      BOOTSTRAP_DIR: /app/bootstrap",
                    '      TOKEN_REVOKE_ON_LOGOUT: "true"',
                    "    volumes:",
                    f"      - {bootstrap_dir}:/app/bootstrap:ro",
                    "",
                ]
            ),
            encoding="utf-8",
        )

        compose(APP, "up", "-d", "--wait")
        identity_compose(override_file, "up", "-d")
        wait_for_identity()
        ensure_dev_client_registered(web_port)

    address = compose(APP, "port", "postgres", "5432", capture=True).strip()
    host, port = address.rsplit(":", 1)
    if host != "127.0.0.1" or not port.isdigit():
        raise ValueError("Development PostgreSQL must be bound to loopback")
    env = os.environ.copy()
    env["APP_ENV"] = "development"
    for variable, role, key in [
        ("MIGRATION_DATABASE_URL", "saas_migration", "SAAS_DEV_MIGRATION_PASSWORD"),
        ("DATABASE_URL", "saas_runtime", "SAAS_DEV_RUNTIME_PASSWORD"),
    ]:
        env[variable] = f"postgresql://{role}:{quote(app[key], safe='')}@{host}:{port}/saas_dev"
    for line in ENV_FILE.read_text(encoding="utf-8").splitlines():
        name, sep, value = line.partition("=")
        if sep and name.strip() == "SESSION_ENCRYPTION_KEY" and value.strip() and "replace-with" not in value:
            env.setdefault("SESSION_ENCRYPTION_KEY", value.strip())
    env.setdefault("SESSION_ENCRYPTION_KEY", base64.b64encode(secrets.token_bytes(32)).decode("ascii"))
    env.setdefault("OIDC_ISSUER", "https://localhost:8443/auth/v1/")
    env.setdefault("OIDC_CLIENT_ID", "saas-web")
    env.setdefault("OIDC_REDIRECT_URI", f"http://127.0.0.1:{web_port}/api/v1/auth/callback")
    env.setdefault("OIDC_ALLOW_INSECURE_LOCALHOST_TLS", "true")
    subprocess.run(["cargo", "run", "--locked", "-p", "saas-api", "--bin", "migrate"], cwd=ROOT, env=env, check=True)
    print(
        "Starting local API with Rauthy OIDC configured (dev user: dev-user@example.com).",
        flush=True,
    )
    os.chdir(ROOT)
    os.execvpe("cargo", ["cargo", "run", "--locked", "-p", "saas-api", "--bin", "saas-api"], env)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        print(f"Cannot start backend: {error}", file=sys.stderr)
        sys.exit(1)
