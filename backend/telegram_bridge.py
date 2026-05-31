"""
Telegram Bridge — Alert service for the agent platform.
"""
import urllib.request, urllib.parse, json
from datetime import datetime
from core.config import load


class TelegramBridge:
    """Sends alerts and reports to Telegram."""
    
    def __init__(self):
        cfg = load()
        self.token = cfg.telegram_token
        self.chat_id = cfg.telegram_chat_id
    
    def send(self, text: str, parse_mode: str = "HTML") -> bool:
        if not self.token or not self.chat_id:
            return False
        
        data = urllib.parse.urlencode({
            "chat_id": self.chat_id, "text": text,
            "parse_mode": parse_mode, "disable_web_page_preview": "true"
        }).encode()
        
        try:
            url = f"https://api.telegram.org/bot{self.token}/sendMessage"
            req = urllib.request.Request(url, data=data,
                headers={"Content-Type": "application/x-www-form-urlencoded"})
            urllib.request.urlopen(req, timeout=10)
            return True
        except:
            return False
    
    def send_signal(self, pair: str, direction: str, price: float,
                    score: float, sl: float, tp: list) -> bool:
        emoji = "🟢 BUY" if direction == "buy" else "🔴 SELL"
        tps = " | ".join(f"{p:.5f}" for p in tp[:3])
        text = (
            f"<b>🚨 SIGNAL ALERT</b>\n"
            f"{emoji} <b>{pair}</b> @ {price:.5f}\n"
            f"Score: {score:.0f}/100\n"
            f"SL: {sl:.5f}\n"
            f"TPs: {tps}\n"
            f"<i>{datetime.now().strftime('%d %b %H:%M')}</i>"
        )
        return self.send(text)
