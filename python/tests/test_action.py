"""Tests for @action: running, error, once, retry, async debounce, reraise."""

from __future__ import annotations

import asyncio

import pytest
from adon import action, state


def test_sync_action_captures_error_and_reraise() -> None:
    class Demo:
        @action
        def fail_soft(self) -> None:
            raise ValueError("boom")

        @action(reraise=True)
        def fail_hard(self) -> None:
            raise RuntimeError("hard")

    d = Demo()
    assert d.fail_soft() is None
    assert isinstance(d.fail_soft.error, ValueError)
    assert d.fail_soft.running is False

    with pytest.raises(RuntimeError, match="hard"):
        d.fail_hard()
    assert isinstance(d.fail_hard.error, RuntimeError)


def test_sync_debounce_raises_type_error() -> None:
    with pytest.raises(TypeError, match="async"):

        class Bad:
            @action(debounce=0.1)
            def sync_fn(self) -> None:
                pass


def test_async_action_once_retry_and_debounce() -> None:
    async def run() -> None:
        class Worker:
            attempts = 0
            search_val = state("")
            ran_once = 0

            @action(once=True)
            async def slow_once(self) -> str:
                self.ran_once += 1
                await asyncio.sleep(0.05)
                return "done"

            @action(retry=2)
            async def flaky(self) -> str:
                self.attempts += 1
                if self.attempts < 3:
                    raise ConnectionError("try again")
                return "ok"

            @action(debounce=0.04)
            async def search(self, term: str) -> None:
                self.search_val = term

        w = Worker()
        r1, r2 = await asyncio.gather(w.slow_once(), w.slow_once())
        assert {r1, r2} == {"done", None}
        assert w.ran_once == 1

        assert await w.flaky() == "ok"
        assert w.attempts == 3

        t1 = asyncio.create_task(w.search("a"))
        t2 = asyncio.create_task(w.search("ab"))
        t3 = asyncio.create_task(w.search("abc"))
        await asyncio.gather(t1, t2, t3)
        assert w.search_val == "abc"

    asyncio.run(run())
