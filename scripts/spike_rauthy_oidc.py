#!/usr/bin/env python3
"""Local disposable Rauthy provider experiment; this is not application auth."""
import base64
import hashlib
import json
import secrets
import sys
import time
from urllib.parse import parse_qs, urlsplit

import requests
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from urllib3.exceptions import InsecureRequestWarning

BASE = "https://localhost:8443/auth/v1"
ISSUER = BASE + "/"
CLIENT = "slice0-spike"
REDIRECT = "https://localhost:3000/auth/callback"
EMAIL = "spike-user@example.com"
PASSWORD = "LocalSpike-Testing-123!"
requests.packages.urllib3.disable_warnings(category=InsecureRequestWarning)


def decode64(value):
    return base64.urlsafe_b64decode(value + "=" * (-len(value) % 4))


def local_endpoint(value):
    url = urlsplit(value)
    if url.scheme != "https" or url.hostname != "localhost" or url.port != 8443:
        raise ValueError("Provider endpoint is not the isolated local demo")
    return value


def solve_pow(challenge):
    bits = int(challenge.split(":")[1])
    if not 0 <= bits <= 22:
        raise ValueError("Unsupported proof-of-work difficulty")
    for counter in range(1 << 25):
        answer = f"{challenge}{counter}"
        digest = int.from_bytes(hashlib.sha256(answer.encode()).digest(), "big")
        if digest >> (256 - bits) == 0:
            return answer
    raise RuntimeError("Proof-of-work limit exceeded")


def validate_id_token(token, nonce, metadata, session):
    header64, claims64, signature64 = token.split(".")
    header = json.loads(decode64(header64))
    claims = json.loads(decode64(claims64))
    if header.get("alg") != "EdDSA":
        raise ValueError("Unexpected ID token algorithm")
    response = session.get(local_endpoint(metadata["jwks_uri"]), allow_redirects=False, timeout=10)
    response.raise_for_status()
    jwks = response.json()
    matches = [key for key in jwks["keys"] if key.get("kid") == header.get("kid") and key.get("kty") == "OKP" and key.get("crv") == "Ed25519"]
    if len(matches) != 1:
        raise ValueError("No unique matching signing key")
    public_key = Ed25519PublicKey.from_public_bytes(decode64(matches[0]["x"]))
    public_key.verify(decode64(signature64), f"{header64}.{claims64}".encode())
    audience = claims.get("aud")
    if (claims.get("iss") != ISSUER or not (audience == CLIENT or isinstance(audience, list) and CLIENT in audience)
            or isinstance(audience, list) and len(audience) > 1 and claims.get("azp") != CLIENT
            or claims.get("nonce") != nonce or not isinstance(claims.get("exp"), (int, float))
            or claims["exp"] <= time.time() or not isinstance(claims.get("iat"), (int, float))
            or claims["iat"] <= 0 or claims["iat"] > time.time() + 60 or not claims.get("sub")):
        raise ValueError("Invalid ID token claims")
    return claims


def main():
    # The demo uses a temporary self-signed certificate and is bound to localhost.
    session = requests.Session()
    session.verify = False
    session.trust_env = False
    discovery = session.get(BASE + "/.well-known/openid-configuration", allow_redirects=False, timeout=10)
    discovery.raise_for_status()
    metadata = discovery.json()
    assert metadata["issuer"] == ISSUER
    token_endpoint = local_endpoint(metadata["token_endpoint"])

    def authorize():
        verifier = secrets.token_urlsafe(48)
        challenge = base64.urlsafe_b64encode(hashlib.sha256(verifier.encode()).digest()).decode().rstrip("=")
        state, nonce = secrets.token_urlsafe(32), secrets.token_urlsafe(32)
        response = session.post(BASE + "/oidc/session", allow_redirects=False, timeout=10)
        response.raise_for_status()
        csrf = response.json()["csrf_token"]
        pow_response = session.post(BASE + "/pow", allow_redirects=False, timeout=10)
        pow_response.raise_for_status()
        response = session.post(BASE + "/oidc/authorize", headers={"x-csrf-token": csrf}, json={
            "email": EMAIL, "password": PASSWORD, "pow": solve_pow(pow_response.text.strip()),
            "client_id": CLIENT, "redirect_uri": REDIRECT, "scopes": ["openid", "profile", "email"],
            "state": state, "nonce": nonce, "code_challenge": challenge, "code_challenge_method": "S256",
        }, allow_redirects=False, timeout=15)
        if response.status_code != 202:
            raise RuntimeError(f"Provider authorization failed with status {response.status_code}")
        redirect = urlsplit(response.headers["Location"])
        if f"{redirect.scheme}://{redirect.netloc}{redirect.path}" != REDIRECT:
            raise ValueError("Unexpected callback target")
        params = parse_qs(redirect.query, strict_parsing=True)
        if params.get("state") != [state] or len(params.get("code", [])) != 1:
            raise ValueError("Invalid callback state or code")
        return params["code"][0], verifier, nonce

    def exchange(code, verifier):
        return session.post(token_endpoint, data={"grant_type": "authorization_code", "client_id": CLIENT,
            "redirect_uri": REDIRECT, "code": code, "code_verifier": verifier}, allow_redirects=False, timeout=15)

    code, verifier, nonce = authorize()
    response = exchange(code, verifier)
    if response.status_code != 200:
        raise RuntimeError(f"Token exchange failed with status {response.status_code}")
    tokens = response.json()
    id_token = tokens["id_token"]
    claims = validate_id_token(id_token, nonce, metadata, session)
    userinfo = session.get(local_endpoint(metadata["userinfo_endpoint"]),
        headers={"Authorization": "Bearer " + tokens["access_token"]}, allow_redirects=False, timeout=10)
    userinfo.raise_for_status()
    if userinfo.json().get("sub") != claims["sub"]:
        raise ValueError("Userinfo subject does not match the ID token")
    try:
        validate_id_token(id_token, secrets.token_urlsafe(32), metadata, session)
    except ValueError:
        pass
    else:
        raise ValueError("ID token validation accepted the wrong nonce")
    parts = id_token.split(".")
    signature = bytearray(decode64(parts[2]))
    signature[0] ^= 1
    parts[2] = base64.urlsafe_b64encode(signature).decode().rstrip("=")
    try:
        validate_id_token(".".join(parts), nonce, metadata, session)
    except InvalidSignature:
        pass
    else:
        raise ValueError("ID token validation accepted a modified signature")
    if not 400 <= exchange(code, verifier).status_code < 500:
        raise ValueError("Provider did not reject reused authorization code with a client error")
    refresh_token = tokens.get("refresh_token")
    if not refresh_token:
        raise ValueError("Refresh flow enabled but no refresh token issued")
    def refresh(token):
        return session.post(token_endpoint, data={"grant_type": "refresh_token", "client_id": CLIENT,
            "refresh_token": token}, allow_redirects=False, timeout=15)

    def wait_for_refresh_window(token):
        # Rauthy rejects early refreshes. Decode only to schedule the test;
        # the provider itself validates the token when the request is sent.
        claims = json.loads(decode64(token.split(".")[1]))
        delay = max(0, claims["nbf"] - time.time() + 1)
        if delay > 15:
            raise ValueError("Unexpected refresh not-before time")
        time.sleep(delay)

    wait_for_refresh_window(refresh_token)
    refreshed = refresh(refresh_token)
    if refreshed.status_code != 200 or not refreshed.json().get("refresh_token"):
        raise ValueError(f"Refresh token exchange failed with status {refreshed.status_code}")
    refreshed_token = refreshed.json()["refresh_token"]
    revoked = session.post(local_endpoint(metadata["revocation_endpoint"]),
        data={"client_id": CLIENT, "token": refreshed_token, "token_type_hint": "refresh_token"},
        allow_redirects=False, timeout=15)
    if revoked.status_code != 200:
        raise ValueError(f"Refresh token revocation failed with status {revoked.status_code}")
    wait_for_refresh_window(refreshed_token)
    if not 400 <= refresh(refreshed_token).status_code < 500:
        raise ValueError("Provider accepted a revoked refresh token")
    code, _, _ = authorize()
    if not 400 <= exchange(code, secrets.token_urlsafe(48)).status_code < 500:
        raise ValueError("Provider did not reject incorrect PKCE verifier with a client error")
    # Verify logout of a session after refresh, using a fresh independent login.
    code, verifier, nonce = authorize()
    login = exchange(code, verifier)
    if login.status_code != 200:
        raise ValueError("Second login failed")
    logout_tokens = login.json()
    validate_id_token(logout_tokens["id_token"], nonce, metadata, session)
    wait_for_refresh_window(logout_tokens["refresh_token"])
    refreshed = refresh(logout_tokens["refresh_token"])
    if refreshed.status_code != 200 or not refreshed.json().get("refresh_token"):
        raise ValueError("Refresh before logout failed")
    logout_refresh = refreshed.json()["refresh_token"]
    response = session.post(local_endpoint(metadata["end_session_endpoint"]),
        data={"id_token_hint": logout_tokens["id_token"]}, allow_redirects=False, timeout=15)
    if response.status_code != 200:
        raise ValueError(f"Provider logout failed with status {response.status_code}")
    wait_for_refresh_window(logout_refresh)
    if not 400 <= refresh(logout_refresh).status_code < 500:
        raise ValueError("Provider accepted refreshed token after logout")
    print("OIDC code + PKCE, signed ID token, userinfo, refresh revocation, logout after refresh, wrong nonce/signature, replay and wrong verifier checks passed.")


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        # Do not emit provider response bodies, cookies, credentials or tokens.
        print(f"OIDC spike failed: {type(error).__name__}: {error}", file=sys.stderr)
        sys.exit(1)
