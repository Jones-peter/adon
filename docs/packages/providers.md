# Provider contracts

Core defines small, typed Python **`Protocol`** interfaces for authentication,
data access, storage, push notifications, and payments. Screens depend only on
the protocol—allowing you to swap Supabase, Firebase, custom FastAPI/JsWeb, or
in-memory test fakes purely in `adon.toml`.

```toml
[auth]
provider = "adon-auth-supabase"
```

```python
from adon.auth import auth  # wired automatically to the configured provider
```

## Core provider protocols (draft — RFC-0003)

```python
from typing import Any, Protocol


class AuthProvider(Protocol):
    @property
    def session(self) -> Any: ...
    async def sign_in(self, **credentials: Any) -> Any: ...
    async def sign_out(self) -> None: ...
    async def refresh(self) -> Any: ...


class DataAdapter(Protocol):
    async def get(self, resource: str, id: str) -> dict[str, Any]: ...
    async def query(self, resource: str, **filters: Any) -> list[dict[str, Any]]: ...
    async def mutate(self, resource: str, op: str, payload: dict[str, Any]) -> dict[str, Any]: ...


class StorageProvider(Protocol):
    async def upload(self, path: str, data: bytes, *, content_type: str) -> str: ...
    async def download(self, path: str) -> bytes: ...
    async def delete(self, path: str) -> None: ...


class PushProvider(Protocol):
    async def register_token(self) -> str: ...
    def on_message(self, handler: Any) -> None: ...


class PaymentProvider(Protocol):
    async def checkout(self, intent_id: str) -> dict[str, Any]: ...
```

!!! info "Contract stability commitment"
    Provider interfaces will be frozen as **public contracts** prior to opening
    the public package registry in Phase 4, shipped alongside a shared
    `adon-provider-tests` verification suite.
