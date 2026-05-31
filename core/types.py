"""
Core domain types for the Quant Terminal Platform.
"""
from dataclasses import dataclass, field
from datetime import datetime
from typing import Optional, Any
from enum import Enum


class MarketState(Enum):
    REGULAR = "REGULAR"
    PRE = "PRE_MARKET"
    POST = "POST_MARKET" 
    CLOSED = "CLOSED"
    HOLIDAY = "HOLIDAY"


class OrderType(Enum):
    MARKET = "MARKET"
    LIMIT = "LIMIT"
    STOP = "STOP"


class SignalStrength(Enum):
    STRONG_BUY = "STRONG_BUY"
    BUY = "BUY"
    NEUTRAL = "NEUTRAL"
    SELL = "SELL"
    STRONG_SELL = "STRONG_SELL"


@dataclass
class OHLCV:
    timestamp: datetime
    open: float
    high: float
    low: float
    close: float
    volume: float


@dataclass
class MarketSnapshot:
    """Complete market snapshot for analysis."""
    pair: str
    price: float
    bid: float
    ask: float
    market_state: MarketState
    data_age_seconds: int
    timestamp: datetime
    candles: list[OHLCV] = field(default_factory=list)


@dataclass
class AnalysisResult:
    """Result from all analysis layers."""
    pair: str
    timestamp: datetime
    market_structure: dict = field(default_factory=dict)
    indicators: dict = field(default_factory=dict)
    market_state: dict = field(default_factory=dict)
    ai_prediction: dict = field(default_factory=dict)
    probability: dict = field(default_factory=dict)
    filters: dict = field(default_factory=dict)


@dataclass
class TradeSignal:
    """Trading signal with full analysis context."""
    id: str = ""
    pair: str = ""
    direction: str = ""  # buy/sell
    strength: SignalStrength = SignalStrength.NEUTRAL
    score: float = 0.0
    entry_price: float = 0.0
    stop_loss: float = 0.0
    take_profit: list[float] = field(default_factory=list)
    confidence: float = 0.0
    timestamp: datetime = field(default_factory=datetime.now)
    analysis: Optional[AnalysisResult] = None
    metadata: dict = field(default_factory=dict)


@dataclass
class AgentTask:
    """Task for the AI Agent Platform."""
    id: str = ""
    agent_type: str = ""  # research, strategy, risk, signal, portfolio, journal
    action: str = ""
    params: dict = field(default_factory=dict)
    priority: int = 0
    created_at: datetime = field(default_factory=datetime.now)
    status: str = "pending"


FOREX_PAIRS = [
    "EUR/USD", "GBP/USD", "USD/JPY", "USD/CHF",
    "AUD/USD", "USD/CAD", "NZD/USD",
    "EUR/GBP", "EUR/JPY", "GBP/JPY",
]

CRYPTO_PAIRS = ["BTC/USD", "ETH/USD", "XAU/USD"]

ALL_MARKETS = FOREX_PAIRS + CRYPTO_PAIRS
