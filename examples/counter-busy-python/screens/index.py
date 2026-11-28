from adon import Screen, action, batch, state
from adon.runtime import run_in_thread


def _cpu_bound_hash_work(iterations: int) -> int:
    acc = 0
    for i in range(iterations):
        acc = (acc * 1664525 + i + 1013904223) & 0xFFFFFFFF
    return acc


class BusyCounterScreen(Screen):
    count = state(0)
    status = state("Idle")
    jobs_done = state(0)

    @action
    def increment(self) -> None:
        self.count += 1

    @action(once=True)
    async def run_heavy_work(self) -> None:
        self.status = "Running CPU work off-loop..."
        digest = await run_in_thread(_cpu_bound_hash_work, 1_500_000)
        self.jobs_done += 1
        self.status = f"Done #{self.jobs_done} ({digest:#010x})"

    @action
    def patch_storm(self) -> None:
        base = self.count
        with batch():
            for i in range(1, 1001):
                self.count = base + i
        self.status = "Coalesced 1,000 mutations!"
