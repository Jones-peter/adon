"""``@action``: the one way to change state or call the outside world.

An action gives every handler, for free:

* ``.running`` and ``.error`` reactive values, so markup can show a spinner
  (``loading='{sign_in.running}'``) or an error with no extra code
* ``once=True`` to ignore taps while the action is already running
* ``retry=N`` with exponential backoff
* ``debounce=seconds`` for async actions such as search-as-you-type

Async actions run on the app's asyncio loop. Blocking work should go through
:func:`adon.runtime.run_in_thread` so it never stalls the loop.
"""

from __future__ import annotations

import asyncio
import functools
import inspect
from collections.abc import Callable
from typing import Any, overload

from adon.reactive import Signal


class BoundAction:
    """An action bound to one screen or store instance."""

    def __init__(self, fn: Callable[..., Any], obj: Any, opts: dict[str, Any]) -> None:
        self._fn = fn
        self._obj = obj
        self._opts = opts
        self._running: Signal[bool] = Signal(False)
        self._error: Signal[BaseException | None] = Signal(None)
        self._calls = 0
        self._active = 0
        functools.update_wrapper(self, fn)

    @property
    def running(self) -> bool:
        """True while a call is in progress (reactive)."""
        return self._running.get()

    @property
    def error(self) -> BaseException | None:
        """The error from the last call, or None (reactive)."""
        return self._error.get()

    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        if inspect.iscoroutinefunction(self._fn):
            return self._run_async(*args, **kwargs)
        return self._run_sync(*args, **kwargs)

    def _begin(self) -> bool:
        if self._opts["once"] and self._active:
            return False
        self._active += 1
        self._running.set(True)
        self._error.set(None)
        return True

    def _end(self) -> None:
        self._active -= 1
        if self._active == 0:
            self._running.set(False)

    def _run_sync(self, *args: Any, **kwargs: Any) -> Any:
        if not self._begin():
            return None
        try:
            return self._fn(self._obj, *args, **kwargs)
        except Exception as exc:  # noqa: BLE001 (actions capture all errors by design)
            self._error.set(exc)
            if self._opts["reraise"]:
                raise
            return None
        finally:
            self._end()

    async def _run_async(self, *args: Any, **kwargs: Any) -> Any:
        self._calls += 1
        ticket = self._calls
        delay = self._opts["debounce"]
        if delay:
            await asyncio.sleep(delay)
            if ticket != self._calls:
                return None  # a newer call superseded this one
        if not self._begin():
            return None
        try:
            attempts = self._opts["retry"] + 1
            for attempt in range(attempts):
                try:
                    return await self._fn(self._obj, *args, **kwargs)
                except Exception as exc:  # noqa: BLE001
                    if attempt + 1 >= attempts:
                        self._error.set(exc)
                        if self._opts["reraise"]:
                            raise
                        return None
                    await asyncio.sleep(0.05 * (2**attempt))
            return None
        finally:
            self._end()


class Action:
    """Descriptor created by :func:`action`."""

    def __init__(self, fn: Callable[..., Any], opts: dict[str, Any]) -> None:
        if opts["debounce"] and not inspect.iscoroutinefunction(fn):
            raise TypeError("debounce is only supported for async actions")
        self._fn = fn
        self._opts = opts
        self._name = fn.__name__
        self.__doc__ = fn.__doc__

    def __set_name__(self, owner: type[Any], name: str) -> None:
        self._name = name

    def __get__(self, obj: Any, owner: type[Any] | None = None) -> Any:
        if obj is None:
            return self
        bound: dict[str, BoundAction] = obj.__dict__.setdefault("_actions", {})
        if self._name not in bound:
            bound[self._name] = BoundAction(self._fn, obj, self._opts)
        return bound[self._name]


@overload
def action(fn: Callable[..., Any]) -> Action: ...
@overload
def action(
    *,
    debounce: float = 0,
    once: bool = False,
    retry: int = 0,
    reraise: bool = False,
) -> Callable[[Callable[..., Any]], Action]: ...


def action(
    fn: Callable[..., Any] | None = None,
    *,
    debounce: float = 0,
    once: bool = False,
    retry: int = 0,
    reraise: bool = False,
) -> Any:
    """Mark a method as an action. Use bare (``@action``) or with options."""
    opts = {"debounce": debounce, "once": once, "retry": retry, "reraise": reraise}
    if fn is not None:
        return Action(fn, opts)
    return lambda f: Action(f, opts)
