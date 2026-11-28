"""Tests for AppLoop dedicated asyncio thread and non-blocking run_in_thread."""

from __future__ import annotations

import asyncio
import threading
import time

from adon.runtime import AppLoop, run_in_thread


def test_app_loop_thread_and_concurrent_submit() -> None:
    async def work(n: int) -> tuple[int, str]:
        await asyncio.sleep(0.01)
        return n * 2, threading.current_thread().name

    with AppLoop() as loop:
        assert loop.thread_name == "adon-python"
        futs = [loop.submit(work(i)) for i in range(1, 6)]
        results = [f.result(timeout=5) for f in futs]

    assert [val for val, _ in results] == [2, 4, 6, 8, 10]
    assert all(name == "adon-python" for _, name in results)


def test_run_in_thread_does_not_block_app_loop() -> None:
    def blocking_sleep() -> str:
        time.sleep(0.08)
        return threading.current_thread().name

    async def driver() -> tuple[str, list[int]]:
        ticks: list[int] = []

        async def ticker() -> None:
            for i in range(3):
                await asyncio.sleep(0.015)
                ticks.append(i)

        worker_thread, _ = await asyncio.gather(run_in_thread(blocking_sleep), ticker())
        return worker_thread, ticks

    with AppLoop() as loop:
        worker_name, ticks = loop.submit(driver()).result(timeout=5)

    assert worker_name != "adon-python"
    assert ticks == [0, 1, 2]
