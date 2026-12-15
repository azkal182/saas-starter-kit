import hashlib
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("spike_midtrans", Path(__file__).resolve().parents[1] / "spike_midtrans.py")
spike = importlib.util.module_from_spec(spec)
spec.loader.exec_module(spike)


class MidtransSpikeTests(unittest.TestCase):
    def setUp(self):
        self.order = {"order_id": "spike-" + "a" * 32, "amount": 10000}
        self.secret = "synthetic-signature-key"
        self.payload = {"order_id": self.order["order_id"], "status_code": "200", "gross_amount": "10000.00"}
        material = self.payload["order_id"] + "200" + "10000.00" + self.secret
        self.payload["signature_key"] = hashlib.sha512(material.encode()).hexdigest()

    def test_notification_signature_and_rejections(self):
        spike.verify_notification(self.payload, self.order, self.secret)
        for field, value in (("order_id", "spike-" + "b" * 32), ("gross_amount", "10001.00"), ("status_code", "201"), ("signature_key", "0" * 128)):
            with self.subTest(field=field), self.assertRaises(spike.SpikeError):
                spike.verify_notification(dict(self.payload, **{field: value}), self.order, self.secret)
        with self.assertRaises(spike.SpikeError):
            spike.verify_notification(self.payload, self.order, "different-synthetic-key")

    def test_reconciliation_uses_provider_status_and_rejects_mismatches(self):
        notification = dict(self.payload, currency="IDR", transaction_id="synthetic-id", transaction_status="pending")
        provider = dict(notification, transaction_status="settlement")
        with patch.object(spike, "request_json", return_value=provider):
            self.assertEqual(spike.reconcile_notification(notification, self.order, self.secret, "synthetic-api-key"), "settlement")
        for changes in ({"transaction_id": "different"}, {"currency": "USD"}, {"gross_amount": "1.00"}):
            with self.subTest(changes=changes), patch.object(spike, "request_json", return_value=dict(provider, **changes)):
                with self.assertRaises(spike.SpikeError):
                    spike.reconcile_notification(notification, self.order, self.secret, "synthetic-api-key")
        with patch.object(spike, "request_json") as request, self.assertRaises(spike.SpikeError):
            spike.reconcile_notification(dict(notification, signature_key="0" * 128), self.order, self.secret, "synthetic-api-key")
        request.assert_not_called()

    def test_environment_must_explicitly_be_sandbox_and_keys_separate(self):
        with patch.dict(os.environ, {"MIDTRANS_ENV": "production", "MIDTRANS_SERVER_KEY": "synthetic"}, clear=True):
            with self.assertRaises(spike.SpikeError):
                spike.key("MIDTRANS_SERVER_KEY")
        with patch.dict(os.environ, {"MIDTRANS_ENV": "sandbox", "MIDTRANS_SERVER_KEY": "synthetic"}, clear=True):
            with self.assertRaises(spike.SpikeError):
                spike.key("MIDTRANS_SIGNATURE_SECRET_KEY")

    def test_initiate_receipt_is_private_and_cannot_overwrite(self):
        with tempfile.TemporaryDirectory() as directory:
            path = str(Path(directory) / "receipt.json")
            args = ["spike_midtrans.py", "initiate", "--amount", "10000", "--receipt", path]
            with patch.dict(os.environ, {"MIDTRANS_ENV": "sandbox", "MIDTRANS_SERVER_KEY": "synthetic"}, clear=True), patch("sys.argv", args), patch.object(spike, "request_json", return_value={"redirect_url": "https://app.sandbox.midtrans.com/synthetic"}) as provider:
                spike.main()
                self.assertEqual(Path(path).stat().st_mode & 0o777, 0o600)
                result = json.loads(Path(path).read_text())
                self.assertEqual(result["amount"], 10000)
                self.assertEqual(provider.call_args.args[0], spike.SNAP_URL)
                with self.assertRaises(spike.SpikeError):
                    spike.main()
                self.assertEqual(provider.call_count, 1)

    def test_malformed_amounts_rejected(self):
        for amount in (10000, "1e4", "-10000", "10000.001", "NaN"):
            with self.subTest(amount=amount), self.assertRaises(spike.SpikeError):
                spike.check_order_amount(dict(self.payload, gross_amount=amount), self.order)

    def test_redirect_denied(self):
        with self.assertRaises(spike.SpikeError):
            spike.NoRedirect().redirect_request(None, None, 302, "", {}, "https://example.com")

    def test_refund_records_intent_and_never_reports_provider_error_as_success(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            (path / "receipt").write_text(json.dumps(self.order))
            args = ["spike_midtrans.py", "refund", "--receipt", str(path / "receipt"), "--intent", str(path / "intent")]
            status = {"order_id": self.order["order_id"], "gross_amount": "10000.00", "transaction_status": "settlement"}
            with patch.dict(os.environ, {"MIDTRANS_ENV": "sandbox", "MIDTRANS_SERVER_KEY": "synthetic"}, clear=True), patch("sys.argv", args), patch.object(spike, "request_json", side_effect=[status, {"status_code": "500"}, status]) as provider:
                with self.assertRaises(spike.SpikeError):
                    spike.main()
                self.assertEqual((path / "intent").stat().st_mode & 0o777, 0o600)
                with self.assertRaises(spike.SpikeError):
                    spike.main()
                self.assertEqual(sum(call.args[1] == "POST" for call in provider.call_args_list), 1)

    def test_refund_rejects_unsettled_mismatched_and_previously_refunded_orders(self):
        status = {"order_id": self.order["order_id"], "gross_amount": "10000.00", "transaction_status": "settlement"}
        invalid = [dict(status, transaction_status="pending"), dict(status, order_id="spike-" + "b" * 32),
                   dict(status, gross_amount="10001.00"), dict(status, refunds=[{"amount": "10000.00"}])]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            (path / "receipt").write_text(json.dumps(self.order))
            args = ["spike_midtrans.py", "refund", "--receipt", str(path / "receipt"), "--intent", str(path / "intent")]
            for response in invalid:
                with self.subTest(response=response), patch.dict(os.environ, {"MIDTRANS_ENV": "sandbox", "MIDTRANS_SERVER_KEY": "synthetic"}, clear=True), patch("sys.argv", args), patch.object(spike, "request_json", return_value=response) as provider:
                    with self.assertRaises(spike.SpikeError):
                        spike.main()
                    self.assertFalse((path / "intent").exists())
                    self.assertEqual(provider.call_count, 1)


if __name__ == "__main__":
    unittest.main()
