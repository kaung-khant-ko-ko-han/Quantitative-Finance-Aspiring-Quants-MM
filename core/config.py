"""Configuration management."""
import json
from pathlib import Path
from dataclasses import dataclass, field, asdict


CONFIG_PATH = Path("config.json")


@dataclass
class Config:
    telegram_token: str = ""
    telegram_chat_id: str = ""
    default_pair: str = "EUR/USD"
    default_timeframe: str = "h1"
    risk_per_trade: float = 1.0
    max_drawdown: float = 20.0
    signal_threshold: float = 70.0
    pairs: list[str] = field(default_factory=lambda: [
        "EUR/USD", "GBP/USD", "USD/JPY", "AUD/USD", "USD/CAD"
    ])


_config = None

def load() -> Config:
    global _config
    if _config:
        return _config
    if CONFIG_PATH.exists():
        with open(CONFIG_PATH) as f:
            _config = Config(**json.load(f))
    else:
        _config = Config()
        save()
    return _config

def save():
    with open(CONFIG_PATH, "w") as f:
        json.dump(asdict(load()), f, indent=2)
