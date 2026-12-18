"""Validate an MCP tool's structured success result against its advertised schema."""
from jsonschema import Draft202012Validator


def assert_conforms(tool, reply):
    assert not reply.get("isError"), (tool["name"], reply)
    schema = tool["outputSchema"]
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema).validate(reply["structuredContent"])
