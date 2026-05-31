"""
Research SDK — Programmatic strategy research environment.
"""
from datetime import datetime
from typing import Optional, Callable
from core.types import OHLCV, AnalysisResult, TradeSignal, SignalStrength
from core.database import Database
from backend.market_data import MarketDataService


class ResearchSDK:
    """
    Research SDK — Build, backtest, and analyze trading strategies.
    
    Usage:
        sdk = ResearchSDK()
        data = sdk.get_data("EUR/USD", "h1", 500)
        result = sdk.analyze(data)
        signal = sdk.evaluate(result)
    """
    
    def __init__(self, db: Optional[Database] = None):
        self.db = db or Database()
        self.market = MarketDataService(db=self.db)
    
    def get_data(self, pair: str, timeframe: str = "h1", 
                 bars: int = 500) -> list[OHLCV]:
        """Get market data for research."""
        return self.market.get_candles(pair, timeframe, bars)
    
    def get_snapshot(self, pair: str):
        """Get live market snapshot."""
        return self.market.get_snapshot(pair)
    
    def analyze(self, candles: list[OHLCV]) -> dict:
        """Run full analysis pipeline on candle data."""
        if len(candles) < 50:
            return {"error": "Insufficient data"}
        
        result = {}
        
        # Market structure (simplified)
        closes = [c.close for c in candles]
        highs = [c.high for c in candles]
        lows = [c.low for c in candles]
        
        # Trend
        sma20 = sum(closes[-20:]) / 20
        sma50 = sum(closes[-50:]) / 50
        result["trend"] = "bullish" if closes[-1] > sma20 > sma50 else \
                         "bearish" if closes[-1] < sma20 < sma50 else "neutral"
        
        # RSI
        gains, losses = [], []
        for i in range(1, len(candles)):
            d = closes[i] - closes[i-1]
            gains.append(max(d, 0))
            losses.append(max(-d, 0))
        avg_g = sum(gains[-14:]) / 14 if gains else 0
        avg_l = sum(losses[-14:]) / 14 if losses else 0
        if avg_l == 0:
            result["rsi"] = 100
        else:
            result["rsi"] = 100 - 100 / (1 + avg_g / avg_l)
        
        # ATR
        trs = [max(h - l, abs(h - closes[i-1]), abs(l - closes[i-1]))
               for i, (h, l) in enumerate(zip(highs, lows)) if i > 0]
        result["atr"] = sum(trs[-14:]) / 14 if len(trs) >= 14 else 0
        
        # Support/Resistance
        result["support"] = min(lows[-30:]) if lows else 0
        result["resistance"] = max(highs[-30:]) if highs else 0
        
        # Score (0-100)
        score = 50
        if result["trend"] == "bullish":
            score += 15
        elif result["trend"] == "bearish":
            score += 15
        rsi = result.get("rsi", 50)
        if 30 <= rsi <= 70:
            score += 10
        result["score"] = min(100, max(0, score))
        
        return result
    
    def evaluate(self, analysis: dict, direction: str = "buy") -> TradeSignal:
        """Evaluate analysis result into a trading signal."""
        score = analysis.get("score", 0)
        
        if score >= 75:
            strength = SignalStrength.STRONG_BUY if direction == "buy" else SignalStrength.STRONG_SELL
        elif score >= 60:
            strength = SignalStrength.BUY if direction == "buy" else SignalStrength.SELL
        else:
            strength = SignalStrength.NEUTRAL
        
        import uuid
        return TradeSignal(
            id=str(uuid.uuid4())[:8],
            direction=direction,
            strength=strength,
            score=score,
            confidence=score / 100,
            timestamp=datetime.now()
        )
    
    def run_strategy(self, pair: str, strategy_fn: Callable,
                     timeframe: str = "h1", bars: int = 1000) -> list:
        """Run a custom strategy function over historical data."""
        data = self.get_data(pair, timeframe, bars)
        results = []
        for i in range(50, len(data)):
            signal = strategy_fn(data[:i])
            if signal:
                results.append({
                    "timestamp": data[i].timestamp,
                    "price": data[i].close,
                    "signal": signal
                })
        return results
