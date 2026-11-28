"""Safe expression evaluation and template rendering for `.adon` bindings (zero ``eval``)."""

from __future__ import annotations

import re
from typing import Any

_IDENT_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")


def resolve_expr(root: Any, expr: str) -> Any:
    """Safely evaluate a dotted attribute expression (e.g. ``sign_in.running``, ``!busy``).

    Never calls ``eval`` or ``exec``; denies dunder attributes.
    """
    text = expr.strip()
    if not text:
        return ""

    negate = False
    if text.startswith("!"):
        negate = True
        text = text[1:].strip()
    elif text.startswith("not "):
        negate = True
        text = text[4:].strip()

    parts = text.split(".")
    if not all(_IDENT_RE.match(p) and not (p.startswith("__") and p.endswith("__")) for p in parts):
        raise ValueError(f"unsupported binding expression `{expr}`")

    cur = root
    for part in parts:
        cur = getattr(cur, part)
    return (not bool(cur)) if negate else cur


def _format_value(val: Any) -> str:
    if val is None:
        return ""
    if isinstance(val, bool):
        return "true" if val else "false"
    return str(val)


def render_template(root: Any, parts: list[dict[str, str] | tuple[str, str]]) -> str:
    """Render compiled ``TemplatePart`` entries against ``root``."""
    out: list[str] = []
    for part in parts:
        if isinstance(part, tuple):
            kind, val = part
            if kind == "text":
                out.append(val)
            else:
                out.append(_format_value(resolve_expr(root, val)))
        elif "Text" in part:
            out.append(part["Text"])
        elif "Binding" in part:
            out.append(_format_value(resolve_expr(root, part["Binding"])))
    return "".join(out)
