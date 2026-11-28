# State and actions

Reactivity in adon is automatic and thread-safe—requiring no manual reducer
boilerplate or external state-management libraries.

## Reactive state (`state`, `computed`, `effect`, `batch`)

```python
from adon import Screen, computed, state

class Cart(Screen):
    items = state([])
    tax_rate = state(0.18)

    @computed
    def total(self) -> float:
        subtotal = sum(item.price for item in self.items)
        return subtotal * (1 + self.tax_rate)
```

- **Fine-grained subscriptions:** Reading `self.items` inside a markup binding, `@computed`, or `effect` subscribes only to what was read.
- **In-place collection tracking:** Reactive `list` and `dict` values trigger observers when mutated in place (`self.items.append(x)`).
- **`batch()`:** Group multiple mutations into a single notification pass before patches flush to the Rust engine.

## Actions (`@action`)

`@action` is the single blessed pattern for mutating state or calling external
services. Every `@action` automatically exposes reactive `.running` and `.error`
signals:

```python
from adon import Screen, action, state
from adon.runtime import run_in_thread

class Orders(Screen):
    orders = state([])

    @action(once=True, retry=2)
    async def load(self) -> None:
        self.orders = await run_in_thread(fetch_orders_blocking)
```

| Option | Effect |
| --- | --- |
| `once=True` | Ignores duplicate taps/calls while the action is already `.running`. |
| `retry=N` | Automatically retries failed async calls with exponential backoff. |
| `debounce=seconds` | Async only (e.g. search-as-you-type): cancels superseded calls and runs only the final call after the delay. |
| `reraise=True` | Re-raises exceptions after storing them in `.error` (by default errors are captured cleanly in `fn.error`). |

## Shared stores (`@store`)

Share domain state and business rules across screens in UI-free store modules:

```python
from adon import action, state, store

@store(persist='secure')
class SessionStore:
    token = state('')

    @action
    def clear(self) -> None:
        self.token = ''
```

Persistence backends (`'memory'`, `'disk'` local storage, and `'secure'` platform
keystore/keychain) arrive alongside Phase 3 storage layers.

## Thread safety & `run_in_thread`

State signals may be updated safely from any worker thread without blocking the
UI. Any blocking Python call (file I/O, synchronous HTTP, CPU parsing) must use
`await run_in_thread(fn)` so the Python `AppLoop` stays responsive. See
[Concurrency and speed](../architecture/concurrency.md).
