"""Helpers for testing screens and stores without a device or engine."""

from __future__ import annotations

from typing import Any, TypeVar

from adon.screen import RecordingNavigator, Screen

S = TypeVar("S", bound=Screen)


def mount(cls: type[S], ids: list[str] | None = None, **kwargs: Any) -> S:
    """Create a screen with a recording navigator and fake widgets.

    ``ids`` are the widget ids from the paired ``.adon`` file. The CLI will
    generate this list automatically; for now pass it explicitly.
    """
    return cls(navigator=RecordingNavigator(), ids=ids or [], **kwargs)
