# Python API reference (planned)

The `adon` Python package provides a compact, fully typed (`mypy --strict`)
API designed to fit in one mental model.

## Top-level exports (`adon`)

| Symbol | Purpose |
| --- | --- |
| `state(initial)` | Reactive descriptor/signal; reading inside bindings/effects subscribes automatically; lists & dicts track in-place mutations |
| `computed(fn)` | Lazy derived reactive property (`@computed`) cached until dependencies change |
| `effect(fn)` | Side-effect observer re-run automatically when subscribed reactive values change |
| `batch()` | Context manager coalescing multiple mutations into a single notification flush |
| `action(...)` | `@action` decorator for sync/async handlers with `.running`, `.error`, `once`, `retry`, `debounce`, and `reraise` |
| `store(...)` | `@store(persist='memory' \| 'disk' \| 'secure')` class decorator for UI-free shared state |
| `Screen` | Base class for route screens providing `self.ui.<id>` and `go` / `replace` / `back` / `reset` / `pick` |

## Runtime helpers (`adon.runtime`)

| Symbol | Purpose |
| --- | --- |
| `AppLoop` | Dedicated daemon thread running the app's single `asyncio` event loop (`start()`, `submit()`, `call_soon()`, `stop()`) |
| `run_in_thread(fn, *args, **kwargs)` | Async wrapper dispatching blocking I/O or sync calls to a worker thread so `AppLoop` never stalls |

## Testing helpers (`adon.testing`)

```python
from adon.testing import mount

def test_login_navigation() -> None:
    screen = mount(Login, ids=["email", "password", "sign_in"])
    screen.ui.email.text = "user@example.com"
    ...
```

`mount(ScreenCls, ids=[...])` instantiates a screen headlessly with reactive
fake `Widget` handles and a `RecordingNavigator` (`screen._navigator.history`),
allowing fast unit tests in pure `pytest` without starting a GPU window or
device.
