"""Tests for ScreenHost reactive bindings, patch coalescing, async actions, and safe expressions."""

from __future__ import annotations

import asyncio
import json
import time
from pathlib import Path

import pytest
from adon import Screen, action, batch, state
from adon.runtime import InMemorySink, ScreenHost, load_screen_class, resolve_expr, run_in_thread


def _counter_blueprint() -> tuple[str, int, int]:
    """Minimal compiled blueprint matching ``examples/counter/screens/index.adon``."""
    bp = {
        "title": "Counter",
        "root": 1,
        "widget_ids": {"count_label": 3, "inc_btn": 4},
        "tokens": {"$primary": "#4f46e5"},
        "nodes": [
            {
                "id": 1,
                "tag": "Screen",
                "text_parts": [],
                "attrs": {},
                "events": {},
                "children": [2],
            },
            {
                "id": 2,
                "tag": "Column",
                "text_parts": [],
                "attrs": {},
                "events": {},
                "children": [3, 4],
            },
            {
                "id": 3,
                "tag": "Text",
                "widget_id": "count_label",
                "text_parts": [{"Text": "Count: "}, {"Binding": "count"}],
                "attrs": {},
                "events": {},
                "children": [],
            },
            {
                "id": 4,
                "tag": "Button",
                "widget_id": "inc_btn",
                "text_parts": [{"Text": "Add one"}],
                "attrs": {},
                "events": {"on_tap": "increment"},
                "children": [],
            },
        ],
    }
    return json.dumps(bp), 3, 4


def _wait_until(predicate: object, timeout: float = 2.0) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if callable(predicate) and predicate():
            return
        time.sleep(0.005)
    raise AssertionError("timed out waiting for expected patch")


def test_screen_host_mounts_real_counter_and_handles_taps() -> None:
    examples_dir = Path(__file__).resolve().parents[2] / "examples" / "counter"
    counter_cls = load_screen_class(examples_dir, "index")
    bp_json, label_id, btn_id = _counter_blueprint()

    sink = InMemorySink()
    host = ScreenHost(counter_cls, bp_json, sink)
    try:
        assert sink.all_patches == [("set_text", label_id, "Count: 0")]

        assert host.dispatch_event("tap", btn_id) is True
        _wait_until(lambda: ("set_text", label_id, "Count: 1") in sink.all_patches)

        assert host.dispatch_event("tap", btn_id) is True
        _wait_until(lambda: ("set_text", label_id, "Count: 2") in sink.all_patches)
    finally:
        host.close()


def test_patch_storm_coalesces_1000_mutations_to_single_patch() -> None:
    bp_json, label_id, btn_id = _counter_blueprint()

    class StormScreen(Screen):
        count = state(0)

        @action
        def increment(self) -> None:
            with batch():
                for i in range(1, 1001):
                    self.count = i

    sink = InMemorySink()
    host = ScreenHost(StormScreen, bp_json, sink)
    try:
        before_batches = len(sink.batches)
        host.dispatch_event("tap", btn_id)
        _wait_until(lambda: len(sink.batches) > before_batches)
        assert sink.batches[-1] == [("set_text", label_id, "Count: 1000")]
    finally:
        host.close()


def test_async_action_with_run_in_thread_emits_updates() -> None:
    bp_json, label_id, btn_id = _counter_blueprint()

    class AsyncScreen(Screen):
        count = state(0)

        @action
        async def increment(self) -> None:
            val = await run_in_thread(lambda: 42)
            await asyncio.sleep(0.005)
            self.count = val

    sink = InMemorySink()
    host = ScreenHost(AsyncScreen, bp_json, sink)
    try:
        host.dispatch_event("tap", btn_id)
        _wait_until(lambda: ("set_text", label_id, "Count: 42") in sink.all_patches)
    finally:
        host.close()


def test_resolve_expr_rejects_dunders_and_arbitrary_code() -> None:
    class Obj:
        flag = False
        nested = type("Nested", (), {"running": True})()

    obj = Obj()
    assert resolve_expr(obj, "nested.running") is True
    assert resolve_expr(obj, "!flag") is True

    with pytest.raises(ValueError):
        resolve_expr(obj, "__class__.__name__")
    with pytest.raises(ValueError):
        resolve_expr(obj, "1 + 1")
