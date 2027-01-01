"""Permite `python -m wyd_ops` com o mesmo contrato do executável `wyd-ops`."""

from __future__ import annotations

from .cli import app

if __name__ == "__main__":
    app()
