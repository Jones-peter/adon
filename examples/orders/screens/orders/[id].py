from adon import Screen, action


class OrderDetail(Screen):
    id: str = ""

    @action
    def go_back(self) -> None:
        self.back()
