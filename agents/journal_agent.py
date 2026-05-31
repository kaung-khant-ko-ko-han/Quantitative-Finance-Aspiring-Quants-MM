"""
Journal Agent (JRNL) — Trade logging, emotional analysis, ML data collection.
"""
from datetime import datetime
from typing import Optional
from .base import BaseAgent


class JournalAgent(BaseAgent):
    """Records trades, analyzes psychological patterns."""
    
    def __init__(self, db=None):
        super().__init__("JournalAgent", db)
    
    def log_trade(self, pair: str, direction: str, price: float,
                  emotion: str = "", reason: str = "",
                  pnl: float = 0.0, tags: list[str] = None):
        """Log a trade entry or exit."""
        from core.database import Database
        db = Database()
        
        import json
        entry = {
            "pair": pair, "direction": direction, "price": price,
            "emotion": emotion, "reason": reason, "pnl": pnl,
            "tags": tags or [], "timestamp": datetime.now().isoformat()
        }
        
        db.log_agent("journal", "trade_logged", "ok", entry)
    
    def run(self) -> dict:
        """Generate journal statistics."""
        from core.database import Database
        db = Database()
        conn = db._get_conn()
        
        cur = conn.execute(
            "SELECT data FROM agent_log WHERE agent='journal' ORDER BY timestamp DESC LIMIT 20"
        )
        import json
        entries = []
        for r in cur:
            try:
                entries.append(json.loads(r["data"]))
            except:
                pass
        
        self.log("report", "ok", {"entries": len(entries)})
        
        return {
            "total_entries": len(entries),
            "recent": entries[:5]
        }
