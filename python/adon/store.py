"""``@store``: shared state and business rules, free of any UI code."""

from __future__ import annotations

from typing import Any, TypeVar

C = TypeVar("C", bound=type[Any])


def store(cls: C | None = None, *, persist: str = "memory") -> Any:
    """Mark a class as a store.

    ``persist`` is one of ``'memory'``, ``'disk'`` or ``'secure'``. Phase 0
    records the choice on the class; disk and secure storage backends arrive
    in Phase 3.
    """
    if persist not in ("memory", "disk", "secure"):
        raise ValueError("persist must be 'memory', 'disk' or 'secure'")

    def wrap(c: C) -> C:
        c.__adon_store__ = {"persist": persist}  # type: ignore[attr-defined]
        return c

    return wrap(cls) if cls is not None else wrap
