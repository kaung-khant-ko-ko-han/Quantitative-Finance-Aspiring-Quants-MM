"""
Risk Management Agent (RMA) — Portfolio-level risk control.
"""
from datetime import datetime
from core.types import TradeSignal, SignalStrength, FOREX_PAIRS
from .base import BaseAgent


class RiskAgent(BaseAgent):
    """Evaluates trades against portfolio risk parameters."""
    
    def __init__(self, max_daily_loss: float = 5.0, 
                 max_drawdown: float = 20.0,
                 max_positions: int = 5, db=None):
        super().__init__("RiskAgent", db)
        self.max_daily_loss = max_daily_loss
        self.max_drawdown = max_drawdown
        self.max_positions = max_positions
    
    def run(self) -> dict:
        """Check current risk status."""
        from core.database import Database
        db = Database()
        
        # Get open trades
        cur = db._get_conn().execute("SELECT COUNT(*) as c FROM trades WHERE status='open'")
        row = cur.fetchone()
        open_positions = row[0] if row else 0
        
        # Get today's P&L
        today = datetime.now().date().isoformat()
        cur = db._get_conn().execute(
            "SELECT COALESCE(SUM(pnl), 0) FROM trades WHERE status='closed' AND created_at >= ?",
            (today,)
        )
        row = cur.fetchone()
        daily_pnl = row[0] if row else 0
        
        limit_hit = False
        reasons = []
        
        if open_positions >= self.max_positions:
            limit_hit = True
            reasons.append(f"Max positions ({open_positions}/{self.max_positions})")
        
        self.log("check", "ok" if not limit_hit else "limited", {
            "open_positions": open_positions,
            "daily_pnl": daily_pnl,
            "limits_hit": reasons
        })
        
        return {
            "agent": self.name,
            "can_trade": not limit_hit,
            "open_positions": open_positions,
            "daily_pnl": daily_pnl,
            "reasons": reasons
        }
    
    def approve(self, signal: TradeSignal) -> tuple[bool, str]:
        """Approve or reject a trade signal."""
        status = self.run()
        if not status["can_trade"]:
            return False, "; ".join(status["reasons"])
        return True, "Approved"
