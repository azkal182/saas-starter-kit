#!/usr/bin/env python3
"""Validate the OpenAPI document and, optionally, one live HTTP response."""
import argparse
import json
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import urlopen

import yaml
from jsonschema import Draft202012Validator
from openapi_spec_validator import validate

ROOT = Path(__file__).resolve().parent.parent
CONTRACT = ROOT / "contracts/openapi/core.yaml"


def pointer_segment(value):
    return str(value).replace("~", "~0").replace("/", "~1")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-url", help="API origin; omit for document validation only")
    parser.add_argument("--path", help="documented GET path")
    parser.add_argument("--query", default="", help="query string for the live request")
    parser.add_argument("--status", type=int, help="expected HTTP status")
    args = parser.parse_args()
    with CONTRACT.open(encoding="utf-8") as source:
        document = yaml.safe_load(source)
    validate(document)
    if not args.base_url:
        if args.path or args.status or args.query:
            parser.error("--path, --query and --status require --base-url")
        print("OpenAPI document is valid")
        return
    if not args.path or args.status is None:
        parser.error("--base-url requires --path and --status")

    try:
        url = args.base_url.rstrip("/") + args.path + ("?" + args.query if args.query else "")
        response = urlopen(url, timeout=5)
    except HTTPError as error:
        response = error
    with response:
        actual_status = response.status
        content_type = response.headers.get_content_type()
        headers = response.headers
        body = json.load(response)
    if actual_status != args.status:
        raise AssertionError(f"expected status {args.status}, received {actual_status}")
    operation = document["paths"][args.path]["get"]["responses"][str(actual_status)]
    if content_type not in operation["content"]:
        raise AssertionError(f"undocumented content type {content_type}")
    for name, definition in operation.get("headers", {}).items():
        if "const" in definition.get("schema", {}) and headers.get(name) != definition["schema"]["const"]:
            raise AssertionError(f"response header {name} does not match contract")
    pointer = "/".join(map(pointer_segment, (args.path, "get", "responses", actual_status, "content", content_type, "schema")))
    # Keep the entire document as the root so local references resolve correctly.
    response_schema = {**document, "$ref": f"#/paths/{pointer}"}
    Draft202012Validator(response_schema, format_checker=Draft202012Validator.FORMAT_CHECKER).validate(body)
    print(f"{args.path}: {actual_status} {content_type} matches OpenAPI")


if __name__ == "__main__":
    main()
