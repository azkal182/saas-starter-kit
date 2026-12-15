#!/usr/bin/env python3
"""Manual, sandbox-only Midtrans experiment; not a payment integration."""
import argparse
import base64
import hashlib
import hmac
import json
import os
import re
import secrets
import sys
import urllib.error
import urllib.request
from decimal import Decimal, InvalidOperation

SNAP_URL = "https://app.sandbox.midtrans.com/snap/v1/transactions"
STATUS_URL = "https://api.sandbox.midtrans.com/v2/{}/status"
REFUND_URL = "https://api.sandbox.midtrans.com/v2/{}/refund"
ORDER_PATTERN = re.compile(r"spike-[a-f0-9]{32}\Z")


class SpikeError(Exception):
    pass


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise SpikeError("Provider returned a redirect; request refused")


def key(name):
    if os.environ.get("MIDTRANS_ENV") != "sandbox":
        raise SpikeError("MIDTRANS_ENV must be sandbox")
    value = os.environ.get(name, "")
    if not value or "\n" in value or "\r" in value:
        raise SpikeError(f"{name} must be set in the environment")
    return value


def request_json(url, method, server_key, body=None):
    auth = base64.b64encode((server_key + ":").encode()).decode()
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(url, data=data, method=method, headers={
        "Accept": "application/json", "Content-Type": "application/json",
        "Authorization": "Basic " + auth,
    })
    # No proxy or redirect can receive the sandbox credential.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
    try:
        with opener.open(request, timeout=30) as response:
            raw = response.read(1024 * 1024 + 1)
            if len(raw) > 1024 * 1024:
                raise SpikeError("Provider response exceeds size limit")
            result = json.loads(raw)
    except (urllib.error.URLError, TimeoutError, ValueError, OSError):
        raise SpikeError("Provider request failed; response details suppressed") from None
    if not isinstance(result, dict):
        raise SpikeError("Unexpected provider response")
    return result


def receipt(path):
    try:
        with open(path, encoding="utf-8") as stream:
            result = json.load(stream)
    except (OSError, ValueError):
        raise SpikeError("Cannot read receipt") from None
    if not isinstance(result, dict) or not isinstance(result.get("order_id"), str) or not ORDER_PATTERN.fullmatch(result["order_id"]) or type(result.get("amount")) is not int or result["amount"] <= 0:
        raise SpikeError("Invalid spike receipt")
    return result


def check_order_amount(payload, order):
    if payload.get("order_id") != order["order_id"]:
        raise SpikeError("Order ID mismatch")
    amount = payload.get("gross_amount")
    if not isinstance(amount, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]{1,2})?", amount):
        raise SpikeError("Invalid provider amount")
    try:
        if Decimal(amount) != Decimal(order["amount"]):
            raise SpikeError("Amount mismatch")
    except InvalidOperation:
        raise SpikeError("Invalid provider amount") from None


def verify_notification(payload, order, secret):
    check_order_amount(payload, order)
    status = payload.get("status_code")
    signature = payload.get("signature_key")
    if not isinstance(status, str) or not re.fullmatch(r"[0-9]{3}", status) or not isinstance(signature, str) or not re.fullmatch(r"[0-9a-fA-F]{128}", signature):
        raise SpikeError("Invalid notification signature fields")
    material = order["order_id"] + status + payload["gross_amount"] + secret
    expected = hashlib.sha512(material.encode()).hexdigest()
    if not hmac.compare_digest(expected, signature.lower()):
        raise SpikeError("Notification signature mismatch")


def reconcile_notification(payload, order, signature_secret, server_key):
    # The signature does not include transaction_status or currency: retrieve
    # the authoritative status rather than treating either as signed evidence.
    verify_notification(payload, order, signature_secret)
    provider = request_json(STATUS_URL.format(order["order_id"]), "GET", server_key)
    check_order_amount(provider, order)
    transaction_id = provider.get("transaction_id")
    if not isinstance(transaction_id, str) or not transaction_id or payload.get("transaction_id") != transaction_id:
        raise SpikeError("Provider transaction ID mismatch")
    if payload.get("currency") != "IDR" or provider.get("currency") != "IDR":
        raise SpikeError("Currency mismatch")
    state = provider.get("transaction_status")
    if not isinstance(state, str) or not re.fullmatch(r"[a-z_]{1,32}", state):
        raise SpikeError("Unexpected provider transaction status")
    return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    initiate = sub.add_parser("initiate")
    initiate.add_argument("--amount", type=int, required=True, help="synthetic IDR amount")
    initiate.add_argument("--receipt", required=True, help="new private receipt file")
    initiate.add_argument("--card-only", action="store_true", help="limit sandbox checkout to the credit-card simulator")
    initiate.add_argument("--bca-va-only", action="store_true", help="limit sandbox checkout to the BCA VA simulator")
    status = sub.add_parser("status")
    status.add_argument("--receipt", required=True)
    notification = sub.add_parser("verify-notification")
    notification.add_argument("--receipt", required=True)
    notification.add_argument("--notification", required=True)
    reconcile = sub.add_parser("reconcile-notification")
    reconcile.add_argument("--receipt", required=True)
    reconcile.add_argument("--notification", required=True)
    refund = sub.add_parser("refund")
    refund.add_argument("--receipt", required=True)
    refund.add_argument("--intent", required=True, help="new private refund intent file")
    args = parser.parse_args()
    if args.command == "initiate":
        server_key = key("MIDTRANS_SERVER_KEY")
        if args.amount <= 0:
            raise SpikeError("Amount must be a positive integer")
        if args.card_only and args.bca_va_only:
            raise SpikeError("Choose only one payment method")
        order = {"order_id": "spike-" + secrets.token_hex(16), "amount": args.amount}
        try:
            fd = os.open(args.receipt, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            out = os.fdopen(fd, "w", encoding="utf-8")
        except OSError:
            raise SpikeError("Cannot create new private receipt") from None
        with out:
            json.dump(order, out)
            out.flush()
            body = {"transaction_details": {"order_id": order["order_id"], "gross_amount": order["amount"]}}
            if args.card_only:
                body.update({"enabled_payments": ["credit_card"], "credit_card": {"secure": True}})
            elif args.bca_va_only:
                body["enabled_payments"] = ["bca_va"]
            result = request_json(SNAP_URL, "POST", server_key, body)
            # Store the checkout URL privately; never print it or the token to logs.
            url = result.get("redirect_url")
            if not isinstance(url, str) or not url.startswith("https://app.sandbox.midtrans.com/"):
                raise SpikeError("Unexpected checkout URL; receipt retains order ID")
            order["redirect_url"] = url
            out.seek(0)
            json.dump(order, out)
            out.truncate()
        print("Sandbox initiation succeeded; checkout URL is in the private receipt.")
    elif args.command == "status":
        server_key = key("MIDTRANS_SERVER_KEY")
        order = receipt(args.receipt)
        result = request_json(STATUS_URL.format(order["order_id"]), "GET", server_key)
        check_order_amount(result, order)
        state = result.get("transaction_status")
        if not isinstance(state, str) or not re.fullmatch(r"[a-z_]{1,32}", state):
            raise SpikeError("Unexpected provider transaction status")
        print("Order and amount match; provider transaction status:", state)
    elif args.command == "refund":
        server_key = key("MIDTRANS_SERVER_KEY")
        order = receipt(args.receipt)
        current = request_json(STATUS_URL.format(order["order_id"]), "GET", server_key)
        check_order_amount(current, order)
        if current.get("transaction_status") != "settlement":
            raise SpikeError("Refund requires a settled transaction")
        if current.get("refunds"):
            raise SpikeError("Existing refund records require manual reconciliation")
        refund_key = "spike-" + secrets.token_hex(16)
        intent = {"order_id": order["order_id"], "amount": order["amount"], "refund_key": refund_key}
        try:
            fd = os.open(args.intent, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            with os.fdopen(fd, "w", encoding="utf-8") as out:
                json.dump(intent, out)
        except OSError:
            raise SpikeError("Cannot create new private refund intent") from None
        result = request_json(REFUND_URL.format(order["order_id"]), "POST", server_key,
            {"refund_key": refund_key, "amount": order["amount"], "reason": "Synthetic sandbox spike"})
        code = result.get("status_code")
        if not isinstance(code, str) or not re.fullmatch(r"[0-9]{3}", code):
            raise SpikeError("Unexpected refund response; reconcile before any retry")
        print("Refund response status code:", code)
        if not code.startswith("2"):
            raise SpikeError("Provider did not confirm refund; reconcile before any retry")
        print("Refund response received; verify refund details with provider status.")
    else:
        secret = key("MIDTRANS_SIGNATURE_SECRET_KEY")
        order = receipt(args.receipt)
        try:
            with open(args.notification, encoding="utf-8") as stream:
                payload = json.load(stream)
        except (OSError, ValueError):
            raise SpikeError("Cannot read notification") from None
        if not isinstance(payload, dict):
            raise SpikeError("Invalid notification")
        if args.command == "reconcile-notification":
            state = reconcile_notification(payload, order, secret, key("MIDTRANS_SERVER_KEY"))
            print("Notification verified; authoritative provider status:", state)
        else:
            verify_notification(payload, order, secret)
            print("Signature, order and amount match. Reconcile with provider status before acting.")


if __name__ == "__main__":
    try:
        main()
    except SpikeError as exc:
        print(f"Spike failed: {exc}", file=sys.stderr)
        sys.exit(1)
