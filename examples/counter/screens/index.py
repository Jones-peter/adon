from adon import Screen, action, state


class Index(Screen):
    count = state(0)

    @action
    def increment(self) -> None:
        self.count += 1
