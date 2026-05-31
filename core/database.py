"""Database core — thread-safe SQLite."""
import sqlite3, json, threading
from datetime import datetime
from pathlib import Path
from typing import Optional


class Database:
    """Thread-safe SQLite database."""
    
    def __init__(self, db_path: str = "data/quant.db"):
        self.db_path = Path(db_path)
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        self._local = threading.local()
        self._init_db()
    
    def _get_conn(self):
        """Get thread-local connection."""
        if not hasattr(self._local, "conn") or self._local.conn is None:
            self._local.conn = sqlite3.connect(
                str(self.db_path), check_same_thread=False
            )
            self._local.conn.row_factory = sqlite3.Row
        return self._local.conn
    
    def _init_db(self):
        conn = self._get_conn()
        conn.executescript("""
            CREATE TABLE IF NOT EXISTS ohlcv (
                pair TEXT, timestamp TEXT, timeframe TEXT,
                open REAL, high REAL, low REAL, close REAL, volume REAL,
                UNIQUE(pair, timestamp, timeframe)
            );
            CREATE TABLE IF NOT EXISTS signals (
                id TEXT PRIMARY KEY, pair TEXT, direction TEXT,
                score REAL, confidence REAL, timestamp TEXT, data TEXT
            );
            CREATE TABLE IF NOT EXISTS trades (
                id TEXT PRIMARY KEY, pair TEXT, direction TEXT,
                entry_price REAL, sl REAL, tp REAL, lot_size REAL,
                status TEXT, pnl REAL, created_at TEXT
            );
            CREATE TABLE IF NOT EXISTS agent_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                agent TEXT, action TEXT, status TEXT,
                timestamp TEXT, data TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_ohlcv ON ohlcv(pair, timeframe, timestamp);
        """)
        conn.commit()
    
    def save_ohlcv(self, candles: list, pair: str, timeframe: str):
        conn = self._get_conn()
        conn.executemany(
            "INSERT OR REPLACE INTO ohlcv VALUES (?,?,?,?,?,?,?,?)",
            [(pair, c.timestamp.isoformat(), timeframe, c.open, c.high, c.low, c.close, c.volume) for c in candles]
        )
        conn.commit()
    
    def get_ohlcv(self, pair: str, timeframe: str = "h1", limit: int = 500) -> list:
        conn = self._get_conn()
        cur = conn.execute(
            "SELECT * FROM ohlcv WHERE pair=? AND timeframe=? ORDER BY timestamp DESC LIMIT ?",
            (pair, timeframe, limit)
        )
        rows = list(reversed(cur.fetchall()))
        from .types import OHLCV
        return [OHLCV(
            timestamp=datetime.fromisoformat(r["timestamp"]),
            open=r["open"], high=r["high"],
            low=r["low"], close=r["close"],
            volume=r["volume"]
        ) for r in rows]
    
    def save_signal(self, signal):
        conn = self._get_conn()
        conn.execute(
            "INSERT OR REPLACE INTO signals VALUES (?,?,?,?,?,?,?)",
            (signal.id, signal.pair, signal.direction, signal.score,
             signal.confidence, signal.timestamp.isoformat(), json.dumps(signal.metadata))
        )
        conn.commit()
    
    def log_agent(self, agent: str, action: str, status: str, data: dict = None):
        conn = self._get_conn()
        conn.execute(
            "INSERT INTO agent_log (agent, action, status, timestamp, data) VALUES (?,?,?,?,?)",
            (agent, action, status, datetime.now().isoformat(), json.dumps(data or {}))
        )
        conn.commit()
