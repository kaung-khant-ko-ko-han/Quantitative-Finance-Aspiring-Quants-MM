"""
Portfolio Agent — Multi-asset portfolio management.
"""
from datetime import datetime
from .base import BaseAgent


class PortfolioAgent(BaseAgent):
    """Manages portfolio exposure and rebalancing."""
    
    def __init__(self, db=None):
        super().__init__("PortfolioAgent", db)
    
    def run(self) -> dict:
        """Calculate portfolio metrics."""
        from core.database import Database
        db = Database()
        conn = db._get_conn()
        
        cur = conn.execute("SELECT COUNT(*) FROM trades WHERE status='open'")
        open_trades = cur.fetchone()[0]
        
        cur = conn.execute("SELECT COALESCE(SUM(pnl), 0) FROM trades WHERE status='closed'")
        total_pnl = cur.fetchone()[0]
        
        cur = conn.execute("SELECT COUNT(*) FROM trades WHERE status='closed' AND pnl > 0")
        wins = cur.fetchone()[0]
        
        cur = conn.execute("SELECT COUNT(*) FROM trades WHERE status='closed'")
        total = cur.fetchone()[0]
        win_rate = (wins / total * 100) if total > 0 else 0
        
        self.log("report", "ok", {
            "open": open_trades, "pnl": total_pnl, "win_rate": win_rate
        })
        
        return {
            "open_trades": open_trades,
            "total_pnl": total_pnl,
            "win_rate": round(win_rate, 1),
            "total_closed": total
        }
