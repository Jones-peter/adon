from adon import Screen, action, computed, state


class Orders(Screen):
    query = state("")
    orders: list[dict[str, str]] = state([])  # type: ignore[assignment]

    @computed
    def visible(self) -> list[dict[str, str]]:
        q = self.query.lower()
        return [o for o in self.orders if q in o.get("customer", "").lower()]

    @action(debounce=0.2)
    async def search(self, value: str) -> None:
        self.query = value

    @action(once=True, retry=2)
    async def load(self) -> None:
        self.orders = [{"id": "101", "customer": "Ananya", "total": "₹420"}]
