"""Tests for thread-safe reactivity, computed values, effects, batching, and StateRegistry."""

from __future__ import annotations

import threading

from adon import Signal, StateRegistry, batch, computed, effect, state


def test_signal_computed_and_batch() -> None:
    a = Signal(2)
    b = Signal(3)
    runs = 0
    seen: list[int] = []

    effect_handle = effect(lambda: seen.append(a.get() + b.get()))

    class Counter:
        x = state(10)

        @computed
        def doubled(self) -> int:
            nonlocal runs
            runs += 1
            return self.x * 2

    c = Counter()
    assert c.doubled == 20
    assert c.doubled == 20
    assert runs == 1

    c.x = 15
    assert c.doubled == 30
    assert runs == 2

    with batch():
        a.set(10)
        b.set(20)
    assert seen == [5, 30]
    effect_handle.dispose()


def test_effect_cleans_stale_dependencies() -> None:
    use_a = Signal(True)
    a = Signal(1)
    b = Signal(100)
    log: list[int] = []

    eff = effect(lambda: log.append(a.get() if use_a.get() else b.get()))
    assert log == [1]

    use_a.set(False)
    assert log == [1, 100]

    # Changing `a` must no longer trigger the effect after branch switch.
    a.set(999)
    assert log == [1, 100]

    b.set(200)
    assert log == [1, 100, 200]
    eff.dispose()


def test_reactive_containers_notify_in_place() -> None:
    class Bag:
        items: list[str] = state([])  # type: ignore[assignment]
        meta: dict[str, int] = state({})  # type: ignore[assignment]

    bag = Bag()
    hits = 0
    eff = effect(lambda: (len(bag.items), len(bag.meta)))

    def counter() -> None:
        nonlocal hits
        _ = (len(bag.items), len(bag.meta))
        hits += 1

    eff2 = effect(counter)
    assert hits == 1
    bag.items.append("order-1")
    bag.meta["count"] = 1
    assert hits == 3
    eff.dispose()
    eff2.dispose()


def test_eight_concurrent_writers() -> None:
    signals = [Signal(0) for _ in range(8)]
    barrier = threading.Barrier(8)

    def worker(idx: int) -> None:
        barrier.wait(timeout=5)
        for step in range(1, 201):
            signals[idx].set(step)

    threads = [threading.Thread(target=worker, args=(i,)) for i in range(8)]
    for t in threads:
        t.start()
    for t in threads:
        t.join(timeout=5)
        assert not t.is_alive()

    assert [s.get() for s in signals] == [200] * 8


def test_state_registry_preserves_state_across_reload() -> None:
    reg = StateRegistry()

    class LoginV1:
        email = state("")

    s1 = reg.bind(LoginV1(), scope="screens/login.Login")
    s1.email = "alice@example.com"

    class LoginV1Reloaded:
        email = state("")

    s2 = reg.bind(LoginV1Reloaded(), scope="screens/login.Login")
    assert s2.email == "alice@example.com"
