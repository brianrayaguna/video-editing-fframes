#!/usr/bin/env python3
"""Stdlib-only JSON Schema Draft 2020-12 validator for Studio contracts.

Evaluates JSON documents directly against `studio/schemas/*.schema.json` so
Python pipeline loaders never drift from the canonical JSON Schema files and
require zero third-party dependencies.
"""

from __future__ import annotations

import datetime
import functools
import json
import math
import re
from pathlib import Path
from typing import Any

SCHEMA_DIR = Path(__file__).resolve().parents[1] / "schemas"
_ISO_DATE_RE = re.compile(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$")


class SchemaValidationError(ValueError):
    """Raised when a document violates its canonical JSON Schema contract."""


@functools.lru_cache(maxsize=None)
def _compile_regex(pattern: str) -> re.Pattern[str]:
    return re.compile(pattern)


@functools.lru_cache(maxsize=None)
def _load_schema_file(path: str) -> dict[str, Any]:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def load_schema(schema_name: str, *, schema_dir: Path = SCHEMA_DIR) -> dict[str, Any]:
    """Load and cache a JSON Schema document from `studio/schemas/`."""
    path = (Path(schema_dir) / schema_name).resolve()
    return _load_schema_file(str(path))


def resolve_pointer(document: dict[str, Any], pointer: str) -> Any:
    """Resolve an RFC 6901 JSON Pointer (e.g. '/properties/visual_signature') within a schema."""
    if not pointer or pointer == "#":
        return document
    trimmed = pointer[1:] if pointer.startswith("#") else pointer
    if not trimmed:
        return document
    if not trimmed.startswith("/"):
        raise SchemaValidationError(f"Unsupported JSON Pointer: {pointer!r}")
    node: Any = document
    for raw_token in trimmed.lstrip("/").split("/"):
        token = raw_token.replace("~1", "/").replace("~0", "~")
        if isinstance(node, dict) and token in node:
            node = node[token]
        elif isinstance(node, list) and token.isdigit() and int(token) < len(node):
            node = node[int(token)]
        else:
            raise SchemaValidationError(f"JSON Pointer {pointer!r} could not resolve token {token!r}")
    return node


def is_int(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


def is_number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(float(value))


def _matches_type(instance: Any, expected: str) -> bool:
    if expected == "null":
        return instance is None
    if expected == "boolean":
        return isinstance(instance, bool)
    if expected == "integer":
        return is_int(instance)
    if expected == "number":
        return is_number(instance)
    if expected == "string":
        return isinstance(instance, str)
    if expected == "array":
        return isinstance(instance, list)
    if expected == "object":
        return isinstance(instance, dict)
    raise SchemaValidationError(f"Unsupported JSON Schema type {expected!r}")


def _json_equal(left: Any, right: Any) -> bool:
    if isinstance(left, bool) != isinstance(right, bool):
        return False
    if isinstance(left, dict) and isinstance(right, dict):
        return left.keys() == right.keys() and all(_json_equal(left[k], right[k]) for k in left)
    if isinstance(left, list) and isinstance(right, list):
        return len(left) == len(right) and all(_json_equal(a, b) for a, b in zip(left, right))
    return left == right


def _resolve_ref(ref: str, *, root_schema: dict[str, Any], base_dir: Path) -> tuple[Any, dict[str, Any], Path]:
    if ref.startswith("#"):
        return resolve_pointer(root_schema, ref), root_schema, base_dir
    file_part, _, frag_part = ref.partition("#")
    target_path = (base_dir / file_part).resolve()
    target_root = _load_schema_file(str(target_path))
    target_node = resolve_pointer(target_root, f"#{frag_part}" if frag_part else "#")
    return target_node, target_root, target_path.parent


def _validate_format(instance: str, fmt: str, path: str) -> str | None:
    if fmt == "date":
        if not _ISO_DATE_RE.match(instance):
            return f"{path} must be an ISO date YYYY-MM-DD, got {instance!r}"
        try:
            datetime.date.fromisoformat(instance)
        except ValueError:
            return f"{path} is not a valid calendar date: {instance!r}"
    return None


def iter_validation_errors(
    instance: Any,
    schema: Any,
    *,
    root_schema: dict[str, Any] | None = None,
    base_dir: Path = SCHEMA_DIR,
    path: str = "$",
) -> list[str]:
    """Return a deterministic list of human-readable JSON Schema validation errors."""
    if schema is True:
        return []
    if schema is False:
        return [f"{path} is disallowed by schema"]
    if not isinstance(schema, dict):
        raise SchemaValidationError(f"Schema node at {path} must be a mapping or boolean")

    root = root_schema if root_schema is not None else schema
    errors: list[str] = []

    if "$ref" in schema:
        ref_node, ref_root, ref_base = _resolve_ref(str(schema["$ref"]), root_schema=root, base_dir=base_dir)
        errors.extend(iter_validation_errors(instance, ref_node, root_schema=ref_root, base_dir=ref_base, path=path))

    if "type" in schema:
        raw_types = schema["type"]
        allowed = [raw_types] if isinstance(raw_types, str) else list(raw_types)
        if not any(_matches_type(instance, t) for t in allowed):
            expected = " or ".join(allowed)
            errors.append(f"{path} must be {expected}, got {type(instance).__name__}")
            return errors

    if "const" in schema and not _json_equal(instance, schema["const"]):
        errors.append(f"{path} must equal {schema['const']!r}, got {instance!r}")

    if "enum" in schema and not any(_json_equal(instance, opt) for opt in schema["enum"]):
        errors.append(f"{path} must be one of {schema['enum']!r}, got {instance!r}")

    if isinstance(instance, str):
        if "minLength" in schema and len(instance) < int(schema["minLength"]):
            errors.append(f"{path} must have length >= {schema['minLength']}")
        if "maxLength" in schema and len(instance) > int(schema["maxLength"]):
            errors.append(f"{path} must have length <= {schema['maxLength']}")
        if "pattern" in schema and _compile_regex(str(schema["pattern"])).search(instance) is None:
            errors.append(f"{path} does not match pattern {schema['pattern']!r}, got {instance!r}")
        if "format" in schema:
            fmt_err = _validate_format(instance, str(schema["format"]), path)
            if fmt_err:
                errors.append(fmt_err)

    if is_number(instance):
        num = float(instance)
        if "minimum" in schema and num < float(schema["minimum"]):
            errors.append(f"{path} must be >= {schema['minimum']}, got {instance!r}")
        if "maximum" in schema and num > float(schema["maximum"]):
            errors.append(f"{path} must be <= {schema['maximum']}, got {instance!r}")
        if "exclusiveMinimum" in schema and num <= float(schema["exclusiveMinimum"]):
            errors.append(f"{path} must be > {schema['exclusiveMinimum']}, got {instance!r}")
        if "exclusiveMaximum" in schema and num >= float(schema["exclusiveMaximum"]):
            errors.append(f"{path} must be < {schema['exclusiveMaximum']}, got {instance!r}")

    if isinstance(instance, list):
        if "minItems" in schema and len(instance) < int(schema["minItems"]):
            errors.append(f"{path} must contain at least {schema['minItems']} item(s)")
        if "maxItems" in schema and len(instance) > int(schema["maxItems"]):
            errors.append(f"{path} must contain at most {schema['maxItems']} item(s)")
        if schema.get("uniqueItems"):
            for i in range(len(instance)):
                for j in range(i + 1, len(instance)):
                    if _json_equal(instance[i], instance[j]):
                        errors.append(f"{path} contains duplicate item {instance[j]!r}")
                        break
        if "items" in schema:
            item_schema = schema["items"]
            for idx, item in enumerate(instance):
                errors.extend(
                    iter_validation_errors(
                        item,
                        item_schema,
                        root_schema=root,
                        base_dir=base_dir,
                        path=f"{path}[{idx}]",
                    )
                )

    if isinstance(instance, dict):
        required = schema.get("required")
        if isinstance(required, list):
            missing = [k for k in required if k not in instance]
            if missing:
                errors.append(f"{path} is missing required key(s): {', '.join(missing)}")

        props = schema.get("properties") if isinstance(schema.get("properties"), dict) else {}
        addl = schema.get("additionalProperties", True)
        extra_keys = sorted(k for k in instance.keys() if k not in props)
        if addl is False and extra_keys:
            errors.append(f"{path} contains unsupported key(s): {', '.join(extra_keys)}")
        elif isinstance(addl, dict):
            for key in extra_keys:
                errors.extend(
                    iter_validation_errors(
                        instance[key],
                        addl,
                        root_schema=root,
                        base_dir=base_dir,
                        path=f"{path}.{key}",
                    )
                )

        for key, prop_schema in props.items():
            if key in instance:
                errors.extend(
                    iter_validation_errors(
                        instance[key],
                        prop_schema,
                        root_schema=root,
                        base_dir=base_dir,
                        path=f"{path}.{key}",
                    )
                )

    if "allOf" in schema:
        for sub in schema["allOf"]:
            errors.extend(iter_validation_errors(instance, sub, root_schema=root, base_dir=base_dir, path=path))

    if "anyOf" in schema:
        branch_errors = [
            iter_validation_errors(instance, sub, root_schema=root, base_dir=base_dir, path=path)
            for sub in schema["anyOf"]
        ]
        if not any(len(errs) == 0 for errs in branch_errors):
            summary = "; ".join(errs[0] for errs in branch_errors if errs)
            errors.append(f"{path} failed anyOf constraint ({summary})")

    if "oneOf" in schema:
        branch_errors = [
            iter_validation_errors(instance, sub, root_schema=root, base_dir=base_dir, path=path)
            for sub in schema["oneOf"]
        ]
        matched = sum(1 for errs in branch_errors if len(errs) == 0)
        if matched != 1:
            if matched == 0:
                summary = "; ".join(errs[0] for errs in branch_errors if errs)
                errors.append(f"{path} must match exactly one valid branch ({summary})")
            else:
                errors.append(f"{path} matched {matched} mutually exclusive branches (expected exactly 1)")

    if "not" in schema:
        not_errors = iter_validation_errors(instance, schema["not"], root_schema=root, base_dir=base_dir, path=path)
        if not not_errors:
            errors.append(f"{path} matched forbidden schema constraint")

    return errors


def validate_against_schema(
    instance: Any,
    schema_or_name: str | dict[str, Any],
    *,
    pointer: str | None = None,
    error_cls: type[Exception] = SchemaValidationError,
    schema_dir: Path = SCHEMA_DIR,
    label: str = "$",
) -> None:
    """Validate `instance` against a named Studio JSON Schema file (or inline dict), raising `error_cls` on failure."""
    if isinstance(schema_or_name, str):
        root_schema = load_schema(schema_or_name, schema_dir=schema_dir)
        base_dir = Path(schema_dir).resolve()
    else:
        root_schema = schema_or_name
        base_dir = Path(schema_dir).resolve()

    target_schema = resolve_pointer(root_schema, pointer) if pointer else root_schema
    errors = iter_validation_errors(
        instance,
        target_schema,
        root_schema=root_schema,
        base_dir=base_dir,
        path=label,
    )
    if errors:
        raise error_cls("; ".join(errors))
