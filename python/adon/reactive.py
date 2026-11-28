"""Thread-safe fine-grained reactive state, computed values, effects, and StateRegistry."""

from __future__ import annotations

import contextlib
import copy
import threading
from collections.abc import Callable, Iterator
from typing import Any, Generic, TypeVar, overload

T = TypeVar("T")
K = TypeVar("K")
V = TypeVar("V")

Observer = Callable[[], None]

_lock = threading.RLock()
_tls = threading.local()


def _observer_stack() -> list[tuple[Observer, set[Signal[Any]] | None]]:
    stack: list[tuple[Observer, set[Signal[Any]] | None]] | None = getattr(_tls, "obs_stack", None)
    if stack is None:
        stack = []
        _tls.obs_stack = stack
    return stack


def _batch_state() -> tuple[int, list[Observer]]:
    depth: int = getattr(_tls, "batch_depth", 0)
    pending: list[Observer] | None = getattr(_tls, "batch_pending", None)
    if pending is None:
        pending = []
        _tls.batch_pending = pending
    return depth, pending


@contextlib.contextmanager
def _observing(
    observer: Observer,
    tracked_signals: set[Signal[Any]] | None = None,
) -> Iterator[None]:
    stack = _observer_stack()
    stack.append((observer, tracked_signals))
    try:
        yield
    finally:
        stack.pop()


def _notify(observers: list[Observer]) -> None:
    depth, pending = _batch_state()
    if depth > 0:
        for obs in observers:
            if obs not in pending:
                pending.append(obs)
        return
    for obs in observers:
        obs()


@contextlib.contextmanager
def batch() -> Iterator[None]:
    """Coalesce multiple reactive mutations into one notification flush."""
    depth, pending = _batch_state()
    _tls.batch_depth = depth + 1
    try:
        yield
    finally:
        _tls.batch_depth = depth
        if depth == 0 and pending:
            to_run = list(pending)
            pending.clear()
            for obs in to_run:
                obs()


def _wrap_reactive(value: Any, signal: Signal[Any]) -> Any:
    if isinstance(value, list) and not isinstance(value, ReactiveList):
        return ReactiveList(value, signal)
    if isinstance(value, dict) and not isinstance(value, ReactiveDict):
        return ReactiveDict(value, signal)
    return value


class ReactiveList(list[T]):
    """A ``list`` that notifies its owning :class:`Signal` on in-place mutations."""

    def __init__(self, initial: list[T], signal: Signal[Any]) -> None:
        super().__init__(initial)
        self._signal = signal

    def _changed(self) -> None:
        self._signal._notify_observers()

    def append(self, item: T) -> None:
        super().append(item)
        self._changed()

    def extend(self, iterable: Any) -> None:
        super().extend(iterable)
        self._changed()

    def insert(self, index: Any, item: T) -> None:
        super().insert(index, item)
        self._changed()

    def pop(self, index: Any = -1) -> T:
        res = super().pop(index)
        self._changed()
        return res

    def remove(self, value: T) -> None:
        super().remove(value)
        self._changed()

    def clear(self) -> None:
        super().clear()
        self._changed()

    def sort(self, *args: Any, **kwargs: Any) -> None:
        super().sort(*args, **kwargs)
        self._changed()

    def reverse(self) -> None:
        super().reverse()
        self._changed()

    def __setitem__(self, index: Any, value: Any) -> None:
        super().__setitem__(index, value)
        self._changed()

    def __delitem__(self, index: Any) -> None:
        super().__delitem__(index)
        self._changed()


class ReactiveDict(dict[K, V]):
    """A ``dict`` that notifies its owning :class:`Signal` on in-place mutations."""

    def __init__(self, initial: dict[K, V], signal: Signal[Any]) -> None:
        super().__init__(initial)
        self._signal = signal

    def _changed(self) -> None:
        self._signal._notify_observers()

    def __setitem__(self, key: K, value: V) -> None:
        super().__setitem__(key, value)
        self._changed()

    def __delitem__(self, key: K) -> None:
        super().__delitem__(key)
        self._changed()

    def clear(self) -> None:
        super().clear()
        self._changed()

    def update(self, *args: Any, **kwargs: Any) -> None:
        super().update(*args, **kwargs)
        self._changed()

    def pop(self, *args: Any) -> Any:
        res = super().pop(*args)
        self._changed()
        return res


class Signal(Generic[T]):
    """Thread-safe reactive value cell."""

    def __init__(self, initial: T) -> None:
        self._value: T = _wrap_reactive(initial, self)
        self._observers: list[Observer] = []

    def get(self) -> T:
        """Read current value and subscribe any active observer."""
        stack = _observer_stack()
        with _lock:
            if stack:
                obs, tracked = stack[-1]
                if obs not in self._observers:
                    self._observers.append(obs)
                if tracked is not None:
                    tracked.add(self)
            return self._value

    def set(self, value: T) -> None:
        """Update value and notify observers outside the lock."""
        wrapped: T = _wrap_reactive(value, self)
        with _lock:
            if wrapped == self._value and not isinstance(wrapped, (ReactiveList, ReactiveDict)):
                return
            self._value = wrapped
            observers = list(self._observers)
        _notify(observers)

    def _unsubscribe(self, obs: Observer) -> None:
        with _lock:
            if obs in self._observers:
                self._observers.remove(obs)

    def _notify_observers(self) -> None:
        with _lock:
            observers = list(self._observers)
        _notify(observers)


class _StateDescriptor(Generic[T]):
    """Descriptor backing ``field = state(default)`` on Screen and Store classes."""

    def __init__(self, default: T) -> None:
        self._default = default
        self._name = ""

    def __set_name__(self, owner: type[Any], name: str) -> None:
        self._name = name

    def _signal_for(self, obj: Any) -> Signal[T]:
        signals: dict[str, Signal[Any]] = obj.__dict__.setdefault("_signals", {})
        sig = signals.get(self._name)
        if sig is None:
            registry: StateRegistry | None = obj.__dict__.get("_state_registry")
            if registry is not None:
                scope: str = obj.__dict__.get("_state_scope") or type(obj).__qualname__
                key = f"{scope}.{self._name}"
                sig = registry.cell(key, copy.deepcopy(self._default))
            else:
                sig = Signal(copy.deepcopy(self._default))
            signals[self._name] = sig
        return sig

    @overload
    def __get__(self, obj: None, owner: type[Any]) -> _StateDescriptor[T]: ...
    @overload
    def __get__(self, obj: Any, owner: type[Any]) -> T: ...

    def __get__(self, obj: Any, owner: type[Any] | None = None) -> Any:
        if obj is None:
            return self
        return self._signal_for(obj).get()

    def __set__(self, obj: Any, value: T) -> None:
        self._signal_for(obj).set(value)


def state(default: T) -> T:
    """Declare reactive state on a ``Screen`` or ``@store`` class."""
    return _StateDescriptor(default)  # type: ignore[return-value]


class ComputedValue(Generic[T]):
    """Lazy derived value that recomputes only when its read signals change."""

    def __init__(self, fn: Callable[[], T]) -> None:
        self._fn = fn
        self._dirty = True
        self._value: T | None = None
        self._signal: Signal[int] = Signal(0)
        self._version = 0

    def _invalidate(self) -> None:
        with _lock:
            if self._dirty:
                return
            self._dirty = True
            self._version += 1
            ver = self._version
        self._signal.set(ver)

    def get(self) -> T:
        """Return cached value or recompute outside the lock if dirty."""
        self._signal.get()
        with _lock:
            dirty = self._dirty
        if dirty:
            # Compute outside the lock so slow functions never stall other threads.
            with _observing(self._invalidate):
                value = self._fn()
            with _lock:
                self._value = value
                self._dirty = False
        return self._value  # type: ignore[return-value]


class _ComputedDescriptor(Generic[T]):
    def __init__(self, fn: Callable[[Any], T]) -> None:
        self._fn = fn
        self._name = fn.__name__

    def __set_name__(self, owner: type[Any], name: str) -> None:
        self._name = name

    def __get__(self, obj: Any, owner: type[Any] | None = None) -> Any:
        if obj is None:
            return self
        cache: dict[str, ComputedValue[T]] = obj.__dict__.setdefault("_computed", {})
        comp = cache.get(self._name)
        if comp is None:
            comp = ComputedValue(lambda: self._fn(obj))
            cache[self._name] = comp
        return comp.get()


def computed(fn: Callable[[Any], T]) -> Any:
    """Decorator marking a derived reactive property."""
    return _ComputedDescriptor(fn)


class Effect:
    """Side-effect observer that tracks dependencies dynamically and cleans stale ones."""

    def __init__(self, fn: Callable[[], None]) -> None:
        self._fn = fn
        self._disposed = False
        self._deps: set[Signal[Any]] = set()
        self._run()

    def _run(self) -> None:
        if self._disposed:
            return
        for sig in self._deps:
            sig._unsubscribe(self._run)
        new_deps: set[Signal[Any]] = set()
        with _observing(self._run, new_deps):
            self._fn()
        self._deps = new_deps

    def dispose(self) -> None:
        """Stop listening to all reactive dependencies."""
        self._disposed = True
        for sig in self._deps:
            sig._unsubscribe(self._run)
        self._deps.clear()


def effect(fn: Callable[[], None]) -> Effect:
    """Run ``fn`` immediately and re-run whenever reactive values it reads change."""
    return Effect(fn)


class StateRegistry:
    """Persistent runtime state store preserving reactive cells across hot reloads (ADR-0011)."""

    def __init__(self) -> None:
        self._cells: dict[str, Signal[Any]] = {}

    def cell(self, key: str, default: T) -> Signal[T]:
        """Return existing signal cell for ``key`` or create one with ``default``."""
        with _lock:
            existing = self._cells.get(key)
            if existing is None:
                existing = Signal(default)
                self._cells[key] = existing
            return existing

    def bind(self, instance: Any, scope: str | None = None) -> Any:
        """Attach this registry to a screen or store instance before accessing state."""
        instance.__dict__["_state_registry"] = self
        if scope is not None:
            instance.__dict__["_state_scope"] = scope
        return instance

    def keys(self) -> list[str]:
        """Return currently preserved cell keys."""
        with _lock:
            return list(self._cells.keys())
