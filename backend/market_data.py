"""
Market Data Service — Real-time and historical data.
"""
from datetime import datetime
from typing import Optional
from core.types import OHLCV, MarketSnapshot, MarketState
from core.database import Database


class MarketDataService:
    """Central market data provider with live + cache."""
    
    def __init__(self, db: Optional[Database] = None):
        self.db = db or Database()
        self._check_yf()
    
    def _check_yf(self):
        try:
            import yfinance as yf
            self._yf = yf
        except ImportError:
            self._yf = None
    
    def get_snapshot(self, pair: str) -> MarketSnapshot:
        """Get current market snapshot."""
        info = self._get_market_info(pair)
        candles = self.get_candles(pair, "h1", 100)
        
        state = MarketState.REGULAR
        if info.get("market_state") == "CLOSED":
            state = MarketState.CLOSED
        
        return MarketSnapshot(
            pair=pair,
            price=info.get("price", candles[-1].close if candles else 0),
            bid=info.get("bid", 0),
            ask=info.get("ask", 0),
            market_state=state,
            data_age_seconds=info.get("age", 0),
            timestamp=datetime.now(),
            candles=candles
        )
    
    def get_candles(self, pair: str, timeframe: str = "h1", 
                    bars: int = 200) -> list[OHLCV]:
        """Get candles — live first, then DB cache."""
        live = self._fetch_live(pair, timeframe, bars)
        if live and len(live) >= min(bars, 30):
            try:
                self.db.save_ohlcv(live, pair, timeframe)
            except:
                pass
            return live[-bars:]
        return self.db.get_ohlcv(pair, timeframe, bars)
    
    def _get_market_info(self, pair: str) -> dict:
        """Get market info dict."""
        result = {"price": None, "bid": None, "ask": None, 
                  "market_state": "UNKNOWN", "age": 0}
        if not self._yf:
            return result
        try:
            yp = pair.replace("/", "") + "=X"
            t = self._yf.Ticker(yp)
            try:
                fi = t.fast_info
                result["price"] = fi.last_price
            except:
                pass
            try:
                info = t.info
                result["market_state"] = info.get("marketState", "UNKNOWN")
                if not result["price"]:
                    result["price"] = info.get("regularMarketPrice")
                result["bid"] = info.get("bid")
                result["ask"] = info.get("ask")
            except:
                pass
            try:
                d = t.history(period="1d", interval="1m")
                if not d.empty:
                    last = d.index[-1]
                    now = datetime.now(last.tz) if last.tz else datetime.now()
                    result["age"] = int((now - last).total_seconds())
            except:
                pass
        except:
            pass
        return result
    
    def _fetch_live(self, pair: str, tf: str, bars: int) -> list:
        if not self._yf:
            return []
        imap = {"m5": "5m", "m15": "15m", "h1": "1h", "h4": "1h", "d1": "1d"}
        interval = imap.get(tf, "1h")
        yp = pair.replace("/", "") + "=X"
        try:
            period = "5d" if tf in ("m5", "m15", "h1") else "1mo"
            df = self._yf.Ticker(yp).history(period=period, interval=interval)
            if df.empty:
                return []
            return [OHLCV(
                timestamp=idx.to_pydatetime(),
                open=float(r["Open"]), high=float(r["High"]),
                low=float(r["Low"]), close=float(r["Close"]),
                volume=float(r.get("Volume", 0))
            ) for idx, r in df.iterrows()]
        except:
            return []
