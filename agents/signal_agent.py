"""
Signal Agent — Monitors markets and generates trade signals.
"""
from datetime import datetime
from core.types import TradeSignal, SignalStrength
from sdk.research import ResearchSDK
from .base import BaseAgent


class SignalAgent(BaseAgent):
    """Continuously scans pairs for trading opportunities."""
    
    def __init__(self, pairs: list[str] = None, threshold: float = 70.0, db=None):
        super().__init__("SignalAgent", db)
        self.pairs = pairs or ["EUR/USD", "GBP/USD", "USD/JPY"]
        self.threshold = threshold
        self.sdk = ResearchSDK(db=self.db)
        self.new_signals: list[TradeSignal] = []
    
    def run(self) -> dict:
        """Scan all pairs and generate signals."""
        signals = []
        for pair in self.pairs:
            try:
                data = self.sdk.get_data(pair, "h1", 200)
                if len(data) < 50:
                    continue
                
                analysis = self.sdk.analyze(data)
                direction = "buy" if analysis.get("trend") == "bullish" else "sell"
                signal = self.sdk.evaluate(analysis, direction)
                signal.pair = pair
                
                if signal.score >= self.threshold:
                    signals.append(signal)
                    self.new_signals.append(signal)
                
            except Exception as e:
                self.log("scan", "error", {"pair": pair, "error": str(e)})
        
        self.log("scan", "complete", {"pairs_scanned": len(self.pairs), "signals": len(signals)})
        self.status = "ready"
        
        return {
            "agent": self.name,
            "status": self.status,
            "signals": len(signals),
            "pairs": len(self.pairs),
            "timestamp": datetime.now().isoformat()
        }
    
    def get_new_signals(self) -> list[TradeSignal]:
        """Get and clear new signal queue."""
        signals = list(self.new_signals)
        self.new_signals.clear()
        return signals
