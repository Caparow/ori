"""Loopback HTTP transport for generated clients and raw protocol checks."""
import json
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from ori_api.baboon_codecs import BaboonCodecContext


def request(origin, path, data, content_type, headers=None):
    return urlopen(Request(f"{origin}/api/{path}", data=data, headers={
        "Origin": origin, "Content-Type": content_type, **(headers or {}),
    }), timeout=15)


def client(origin, Client):
    def binary(service, method, data):
        with request(origin, f"{service}/{method}", data, "application/octet-stream") as response:
            return response.read()

    def text(service, method, data):
        with request(origin, f"{service}/{method}", data.encode(), "application/json") as response:
            return response.read().decode()

    return Client(binary, text, BaboonCodecContext.Compact)


def post(origin, path, payload, headers=None):
    try:
        response = request(origin, path, json.dumps(payload).encode(), "application/json", headers)
    except HTTPError as error:
        response = error
    with response:
        if response.headers.get_content_type() == "application/json":
            return response.status, json.load(response)
        return response.status, response.read().decode()
