"""
Agent Orchestrator — Coordinates all agents in a pipeline.
"""
from datetime import datetime
from typing import Optional
from .signal_agent import SignalAgent
from .risk_agent import RiskAgent
from .portfolio_agent import PortfolioAgent
from .journal_agent import JournalAgent
from backend.telegram_bridge import TelegramBridge
from core.database import Database


class Orchestrator:
    """Coordinates agents in the pipeline: Signal → Risk → Portfolio → Journal."""
    
    def __init__(self, db: Optional[Database] = None):
        self.db = db or Database()
        self.signal_agent = SignalAgent(db=self.db)
        self.risk_agent = RiskAgent(db=self.db)
        self.portfolio_agent = PortfolioAgent(db=self.db)
        self.journal_agent = JournalAgent(db=self.db)
        self.telegram = TelegramBridge()
    
    def run_pipeline(self) -> dict:
        """Run the full agent pipeline once."""
        results = {}
        
        # 1. Signal Agent — scan for opportunities
        results["signal"] = self.signal_agent.run()
        
        # 2. For each signal, check risk
        approved_signals = []
        for signal in self.signal_agent.get_new_signals():
            approved, reason = self.risk_agent.approve(signal)
            if approved:
                approved_signals.append(signal)
                self.telegram.send_signal(
                    signal.pair, signal.direction, signal.entry_price,
                    signal.score, signal.stop_loss, signal.take_profit
                )
                self.db.save_signal(signal)
        
        # 3. Portfolio update
        results["portfolio"] = self.portfolio_agent.run()
        
        results["approved"] = len(approved_signals)
        results["timestamp"] = datetime.now().isoformat()
        
        self.db.log_agent("orchestrator", "pipeline", "ok", results)
        return results
