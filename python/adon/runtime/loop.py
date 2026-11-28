"""The app event loop and the threading model.

adon runs Python on its own thread with a dedicated asyncio loop. The UI
engine (Rust) runs on other threads and never waits for Python.

Rules (see docs/architecture/concurrency.md):

1. UI event handlers and ``@action`` coroutines run on the app loop.
2. Never block the loop. Wrap blocking calls in :func:`run_in_thread`.
3. State may be changed from any thread; observers are notified safely.
4. CPU-heavy work belongs in Rust helpers or, on Python 3.13+/3.14 free-threaded
   builds, in worker threads that truly run in parallel.
"""

from __future__ import annotations

import asyncio
import concurrent.futures
import threading
from collections.abc import Callable, Coroutine
from typing import Any, TypeVar

T = TypeVar("T")


async def run_in_thread(fn: Callable[..., T], *args: Any, **kwargs: Any) -> T:
    """Run a blocking function on a worker thread and await its result."""
    return await asyncio.to_thread(fn, *args, **kwargs)


class AppLoop:
    """A dedicated asyncio loop running on a daemon thread."""

    def __init__(self) -> None:
        self._loop = asyncio.new_event_loop()
        self._thread = threading.Thread(target=self._run, name="adon-python", daemon=True)
        self._started = threading.Event()

    def _run(self) -> None:
        asyncio.set_event_loop(self._loop)
        self._loop.call_soon(self._started.set)
        self._loop.run_forever()

    def start(self) -> AppLoop:
        """Start the loop thread (idempotent)."""
        if not self._thread.is_alive():
            self._thread.start()
            self._started.wait(timeout=5)
        return self

    def submit(self, coro: Coroutine[Any, Any, T]) -> concurrent.futures.Future[T]:
        """Schedule a coroutine from any thread and get a future for its result."""
        return asyncio.run_coroutine_threadsafe(coro, self._loop)

    def call_soon(self, fn: Callable[..., Any], *args: Any) -> None:
        """Run a plain function on the loop thread, from any thread."""
        self._loop.call_soon_threadsafe(fn, *args)

    @property
    def thread_name(self) -> str:
        """Name of the loop thread, handy for assertions in tests."""
        return self._thread.name

    def stop(self) -> None:
        """Stop the loop and join the thread."""
        if self._thread.is_alive():
            self._loop.call_soon_threadsafe(self._loop.stop)
            self._thread.join(timeout=5)
        if not self._loop.is_closed():
            self._loop.close()

    def __enter__(self) -> AppLoop:
        return self.start()

    def __exit__(self, *exc: object) -> None:
        self.stop()
