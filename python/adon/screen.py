"""``Screen``: the Python half of a ``.adon`` file.

A screen class pairs with the ``.adon`` file of the same name. Widgets with
an ``id`` in the markup appear as ``self.ui.<id>``; ``on_tap='sign_in'`` in
markup calls ``self.sign_in()``.
"""

from __future__ import annotations

from typing import Any, Protocol

from adon.reactive import Signal


class Navigator(Protocol):
    """What a screen needs from the router. The runtime provides the real one."""

    def go(self, path: str, **params: Any) -> None: ...
    def replace(self, path: str, **params: Any) -> None: ...
    def back(self) -> None: ...
    def reset(self, path: str) -> None: ...


class RecordingNavigator:
    """A navigator that only records calls. Used in tests and before the router exists."""

    def __init__(self) -> None:
        self.history: list[tuple[str, str, dict[str, Any]]] = []

    def go(self, path: str, **params: Any) -> None:
        self.history.append(("go", path, params))

    def replace(self, path: str, **params: Any) -> None:
        self.history.append(("replace", path, params))

    def back(self) -> None:
        self.history.append(("back", "", {}))

    def reset(self, path: str) -> None:
        self.history.append(("reset", path, {}))


class Widget:
    """A reactive handle to a widget declared in markup."""

    def __init__(self, text: str = "") -> None:
        self._text: Signal[str] = Signal(text)
        self._visible: Signal[bool] = Signal(True)
        self._enabled: Signal[bool] = Signal(True)

    @property
    def text(self) -> str:
        return self._text.get()

    @text.setter
    def text(self, value: str) -> None:
        self._text.set(value)

    @property
    def visible(self) -> bool:
        return self._visible.get()

    @visible.setter
    def visible(self, value: bool) -> None:
        self._visible.set(value)

    @property
    def enabled(self) -> bool:
        return self._enabled.get()

    @enabled.setter
    def enabled(self, value: bool) -> None:
        self._enabled.set(value)


class Ui:
    """``self.ui``: access to widgets by their markup ``id``."""

    def __init__(self, ids: list[str] | None = None) -> None:
        self._widgets: dict[str, Widget] = {i: Widget() for i in ids or []}

    def __getattr__(self, name: str) -> Widget:
        try:
            return self._widgets[name]
        except KeyError:
            raise AttributeError(f"no widget with id '{name}' in this screen's markup") from None


class Screen:
    """Base class for screens."""

    def __init__(self, navigator: Navigator | None = None, ids: list[str] | None = None) -> None:
        self._navigator: Navigator = navigator or RecordingNavigator()
        self.ui = Ui(ids)

    def go(self, path: str, **params: Any) -> None:
        """Navigate to a route."""
        self._navigator.go(path, **params)

    def replace(self, path: str, **params: Any) -> None:
        """Replace the current route."""
        self._navigator.replace(path, **params)

    def back(self) -> None:
        """Go back."""
        self._navigator.back()

    def reset(self, path: str) -> None:
        """Clear history and go to a route."""
        self._navigator.reset(path)
