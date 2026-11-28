# Routing

In adon, the directory layout inside `screens/` **is** the routing table. Moving
a file updates its route automatically with zero manual route registries.

## File-to-route mapping

| File path | Resolved URL / Behaviour |
| --- | --- |
| `screens/index.adon` | `/` |
| `screens/orders/index.adon` | `/orders` |
| `screens/orders/[id].adon` | `/orders/:id` (dynamic parameter) |
| `screens/(auth)/login.adon` | `/login` (parenthesized folder groups layouts without adding a URL segment) |
| `screens/[...rest].adon` | Catch-all / 404 fallback route |
| `screens/_layout.adon` | Wraps all screens in its directory (`<Stack>`, `<Tabs>`, `<Drawer>`, or `<Split>`) |
| `screens/_error.adon` | Error boundary fallback for that subtree |

## Navigation, typed params & guards

```python
class OrderDetail(Screen):
    id: int  # automatically parsed & validated from /orders/:id

    def on_enter(self) -> None:
        self.load(self.id)
```

- **Declarative links:** `<Link to='/orders/5'>View</Link>` navigates with no Python needed.
- **Imperative navigation:** `self.go('/orders/5')`, `self.replace('/home')`, `self.back()`, `self.reset('/')`, and `result = await self.pick('/select-city')`.
- **Route guards:** Define `guard()` in `_layout.py` to redirect unauthenticated users before any protected screen code runs:

```python
class AppLayout(Screen):
    async def guard(self, path: str) -> str | None:
        if not auth.session and path != '/login':
            return '/login'
        return None
```

## Native mobile & web guarantees

- **Per-tab preservation:** Each tab inside `<Tabs>` preserves its own navigation stack, scroll offsets, and reactive screen state.
- **Platform back gestures:** Android system back and iOS interactive swipe-back work out of the box (`on_back` can intercept dirty forms).
- **Deep & universal links:** Declaring `[links]` in `adon.toml` generates Android App Links and iOS Associated Domains configs automatically.
- **Real web URLs:** On web, routes map directly to browser URLs and History API navigation (`refresh`-safe).
- **Untrusted link safety:** External deep links are validated against the route table and run through layout `guard()` checks before rendering; links can never directly trigger `@action` handlers.
