"""Relogio real com horario UTC e espera bloqueante."""

from __future__ import annotations

import time
from datetime import UTC, datetime


class RelogioSistema:
    """Implementacao de `Relogio` para a CLI e os adaptadores."""

    def dormir(self, segundos: float) -> None:
        time.sleep(segundos)

    def agora_utc(self) -> str:
        return datetime.now(UTC).isoformat(timespec="milliseconds").replace("+00:00", "Z")
