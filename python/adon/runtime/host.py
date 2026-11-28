"""``ScreenHost``: connects compiled `.adon` blueprints to live Python ``Screen`` reactive state."""

from __future__ import annotations

import contextlib
import importlib.util
import inspect
import json
import sys
import threading
from collections.abc import Iterator
from pathlib import Path
from typing import Any, Protocol

from adon.action import BoundAction
from adon.reactive import Effect, StateRegistry, batch, effect
from adon.runtime.binding import render_template, resolve_expr
from adon.runtime.loop import AppLoop
from adon.screen import RecordingNavigator, Screen


class PatchSink(Protocol):
    """Target receiving coalesced UI patch tuples."""

    def send_patches(self, patches: list[tuple[Any, ...]]) -> None: ...


class InMemorySink:
    """Thread-safe in-memory :class:`PatchSink` used by headless tests."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self.batches: list[list[tuple[Any, ...]]] = []

    @property
    def all_patches(self) -> list[tuple[Any, ...]]:
        with self._lock:
            out: list[tuple[Any, ...]] = []
            for b in self.batches:
                out.extend(b)
            return out

    def send_patches(self, patches: list[tuple[Any, ...]]) -> None:
        if patches:
            with self._lock:
                self.batches.append(list(patches))


def load_screen_class(project_dir: str | Path, screen_name: str = "index") -> type[Screen]:
    """Import ``screens/<screen_name>.py`` (or compiled ``.pyc``) and return its ``Screen`` subclass."""
    import importlib.machinery

    root = Path(project_dir).resolve()
    py_file = root / "screens" / f"{screen_name}.py"
    pyc_file = root / "screens" / f"{screen_name}.pyc"
    if not py_file.is_file() and not pyc_file.is_file():
        raise FileNotFoundError(f"missing screen module `{py_file}`")

    if str(root) not in sys.path:
        sys.path.insert(0, str(root))

    target = py_file if py_file.is_file() else pyc_file
    mod_name = f"_adon_screen_{screen_name}_{abs(hash(str(target)))}"
    if py_file.is_file():
        spec = importlib.util.spec_from_file_location(mod_name, py_file)
    else:
        loader = importlib.machinery.SourcelessFileLoader(mod_name, str(pyc_file))
        spec = importlib.util.spec_from_loader(mod_name, loader)

    if spec is None or spec.loader is None:
        raise ImportError(f"cannot create import spec for `{target}`")
    module = importlib.util.module_from_spec(spec)
    sys.modules[mod_name] = module
    spec.loader.exec_module(module)

    for _, obj in inspect.getmembers(module, inspect.isclass):
        if obj is not Screen and issubclass(obj, Screen) and obj.__module__ == module.__name__:
            return obj

    raise LookupError(f"no `Screen` subclass found in `{target}`")


class ScreenHost:
    """Binds a compiled blueprint JSON and :class:`Screen` subclass to a :class:`PatchSink`."""

    def __init__(
        self,
        screen_cls: type[Screen],
        blueprint_json: str,
        sink: PatchSink,
        loop: AppLoop | None = None,
        registry: StateRegistry | None = None,
    ) -> None:
        self.blueprint: dict[str, Any] = json.loads(blueprint_json)
        self._sink = sink
        self._owns_loop = loop is None
        self._loop = loop if loop is not None else AppLoop().start()
        self._registry = registry

        widget_ids: dict[str, int] = self.blueprint.get("widget_ids", {})
        self.screen = screen_cls(navigator=RecordingNavigator(), ids=list(widget_ids.keys()))
        if self._registry is not None:
            self._registry.bind(self.screen, scope=f"{screen_cls.__module__}.{screen_cls.__qualname__}")

        self._lock = threading.RLock()
        self._flush_depth = 0
        self._pending: dict[tuple[str, int], tuple[Any, ...]] = {}
        self._last_sent: dict[tuple[str, int], Any] = {}
        self._effects: list[Effect] = []
        self._events_by_node: dict[int, dict[str, str]] = {}

        with self.coalescing():
            self._bind_blueprint()
            self._bind_explicit_widgets(widget_ids)

    @contextlib.contextmanager
    def coalescing(self) -> Iterator[None]:
        """Coalesce all patches produced within a reactive turn into a single sink flush."""
        with self._lock:
            self._flush_depth += 1
        try:
            with batch():
                yield
        finally:
            to_send: list[tuple[Any, ...]] = []
            with self._lock:
                self._flush_depth -= 1
                if self._flush_depth == 0 and self._pending:
                    to_send = list(self._pending.values())
                    self._pending.clear()
            if to_send:
                self._sink.send_patches(to_send)

    def _queue_patch(self, kind: str, node_id: int, value: Any) -> None:
        key = (kind, node_id)
        patch = (kind, node_id, value)
        immediate: list[tuple[Any, ...]] | None = None
        with self._lock:
            if key in self._last_sent and self._last_sent[key] == value:
                return
            self._last_sent[key] = value
            if self._flush_depth > 0:
                self._pending[key] = patch
            else:
                immediate = [patch]
        if immediate is not None:
            self._sink.send_patches(immediate)

    def _bind_blueprint(self) -> None:
        for node in self.blueprint.get("nodes", []):
            node_id = int(node["id"])
            events = node.get("events", {})
            if events:
                self._events_by_node[node_id] = dict(events)

            parts = node.get("text_parts", [])
            if any(isinstance(p, dict) and "Binding" in p for p in parts):

                def _watch_text(nid: int = node_id, node_parts: Any = parts) -> None:
                    self._queue_patch("set_text", nid, render_template(self.screen, node_parts))

                self._effects.append(effect(_watch_text))

            attrs = node.get("attrs", {})
            if "visible" in attrs and isinstance(attrs["visible"], dict) and "Binding" in attrs["visible"]:
                expr = attrs["visible"]["Binding"]

                def _watch_vis(nid: int = node_id, b_expr: str = expr) -> None:
                    self._queue_patch("set_visible", nid, bool(resolve_expr(self.screen, b_expr)))

                self._effects.append(effect(_watch_vis))

            if "disabled" in attrs and isinstance(attrs["disabled"], dict) and "Binding" in attrs["disabled"]:
                expr = attrs["disabled"]["Binding"]

                def _watch_dis(nid: int = node_id, b_expr: str = expr) -> None:
                    self._queue_patch("set_enabled", nid, not bool(resolve_expr(self.screen, b_expr)))

                self._effects.append(effect(_watch_dis))

            if "loading" in attrs and isinstance(attrs["loading"], dict) and "Binding" in attrs["loading"]:
                expr = attrs["loading"]["Binding"]

                def _watch_load(nid: int = node_id, b_expr: str = expr) -> None:
                    self._queue_patch("set_enabled", nid, not bool(resolve_expr(self.screen, b_expr)))

                self._effects.append(effect(_watch_load))

    def _bind_explicit_widgets(self, widget_ids: dict[str, int]) -> None:
        for wid, node_id in widget_ids.items():
            widget = getattr(self.screen.ui, wid)
            node_id_int = int(node_id)

            def _watch_w_text(nid: int = node_id_int, w: Any = widget, first: list[bool] = [True]) -> None:
                val = w.text
                if first[0]:
                    first[0] = False
                    if val == "":
                        return
                self._queue_patch("set_text", nid, val)

            def _watch_w_visible(nid: int = node_id_int, w: Any = widget, first: list[bool] = [True]) -> None:
                val = w.visible
                if first[0]:
                    first[0] = False
                    if val is True:
                        return
                self._queue_patch("set_visible", nid, val)

            def _watch_w_enabled(nid: int = node_id_int, w: Any = widget, first: list[bool] = [True]) -> None:
                val = w.enabled
                if first[0]:
                    first[0] = False
                    if val is True:
                        return
                self._queue_patch("set_enabled", nid, val)

            self._effects.append(effect(_watch_w_text))
            self._effects.append(effect(_watch_w_visible))
            self._effects.append(effect(_watch_w_enabled))

    def dispatch_event(self, event_kind: str, node_id: int, payload: str = "") -> bool:
        """Route a Rust ``UiEvent`` (e.g. ``tap`` -> ``on_tap``) to the Python handler on ``AppLoop``."""
        event_key = f"on_{event_kind}" if not event_kind.startswith("on_") else event_kind
        handler_name = self._events_by_node.get(node_id, {}).get(event_key)
        if not handler_name:
            return False
        handler = getattr(self.screen, handler_name, None)
        if handler is None or not callable(handler):
            return False

        is_coro = inspect.iscoroutinefunction(handler) or (
            isinstance(handler, BoundAction) and inspect.iscoroutinefunction(handler._fn)
        )
        if is_coro:
            coro = handler(payload) if payload else handler()
            self._loop.submit(coro)
        else:

            def _invoke() -> None:
                with self.coalescing():
                    if payload:
                        handler(payload)
                    else:
                        handler()

            self._loop.call_soon(_invoke)
        return True

    def close(self) -> None:
        """Dispose reactive observers and stop owned ``AppLoop``."""
        for eff in self._effects:
            eff.dispose()
        self._effects.clear()
        if self._owns_loop:
            self._loop.stop()
