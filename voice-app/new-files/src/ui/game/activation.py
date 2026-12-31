"""First time on this computer: the code appears in the game instead of a terminal."""

from src.ui.shared.activation import BaseActivation

from .link import link


class GameActivation(BaseActivation):
    async def run(self) -> bool:
        await link.open()
        return True if not self.needs_activation() else await self._core_activate()

    def _show_code(self, data: dict) -> None:
        link.show(state="code", code=str(data.get("code") or ""), message=str(data.get("message") or ""))

    def _show_result(self, success: bool) -> None:
        link.show(state="connecting" if success else "failed", code="", message="" if success else "the code was not used in time")

    def _show_error(self, msg: str) -> None:
        link.show(state="failed", message=msg)
