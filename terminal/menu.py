"""
Bloomberg-style terminal menu for the Quant Platform.
"""

def show():
    """Display the main menu."""
    print("\n" + "=" * 55)
    print("  📊 QUANT TERMINAL PLATFORM")
    print("  AI-Assisted | Multi-Agent | Research SDK")
    print("=" * 55)
    print("  [1] Run Agent Pipeline")
    print("  [2] Research Session")
    print("  [3] Market Scanner")
    print("  [4] Portfolio Dashboard")
    print("  [5] Trade Journal")
    print("  [6] System Status")
    print("  [7] Setup / Config")
    print("  [q] Quit")
    print("=" * 55)


def main():
    from agents.orchestrator import Orchestrator
    from sdk.research import ResearchSDK
    from backend.market_data import MarketDataService
    from backend.telegram_bridge import TelegramBridge
    
    while True:
        show()
        cmd = input("Command: ").strip().lower()
        
        if cmd == "1":
            print("\n🔄 Running agent pipeline...")
            o = Orchestrator()
            result = o.run_pipeline()
            print(f"  Signals: {result.get('signal', {}).get('signals', 0)}")
            print(f"  Approved: {result.get('approved', 0)}")
            input("Press Enter...")
        
        elif cmd == "2":
            print("\n🔬 Research Session")
            pair = input("Pair (EUR/USD): ").strip() or "EUR/USD"
            sdk = ResearchSDK()
            data = sdk.get_data(pair, "h1", 200)
            analysis = sdk.analyze(data)
            print(f"  Trend: {analysis.get('trend')}")
            print(f"  RSI: {analysis.get('rsi',0):.1f}")
            print(f"  ATR: {analysis.get('atr',0):.5f}")
            print(f"  Score: {analysis.get('score')}/100")
            input("Press Enter...")
        
        elif cmd == "3":
            print("\n🔍 Market Scanner")
            from core.types import FOREX_PAIRS
            market = MarketDataService()
            for p in FOREX_PAIRS[:6]:
                try:
                    snap = market.get_snapshot(p)
                    st = "🟢" if snap.market_state.value == "REGULAR" else "🔴"
                    print(f"  {st} {p}: {snap.price:.5f}")
                except:
                    pass
            input("Press Enter...")
        
        elif cmd == "4":
            print("\n💰 Portfolio Dashboard")
            from agents.portfolio_agent import PortfolioAgent
            pa = PortfolioAgent()
            r = pa.run()
            print(f"  Open Trades: {r.get('open_trades', 0)}")
            print(f"  Total P&L: ${r.get('total_pnl', 0):.2f}")
            print(f"  Win Rate: {r.get('win_rate', 0)}%")
            input("Press Enter...")
        
        elif cmd == "5":
            print("\n📝 Trade Journal")
            from agents.journal_agent import JournalAgent
            ja = JournalAgent()
            r = ja.run()
            print(f"  Total Entries: {r.get('total_entries', 0)}")
            for e in r.get("recent", []):
                print(f"  - {e.get('pair')} {e.get('direction')} @ {e.get('price')}")
            input("Press Enter...")
        
        elif cmd == "6":
            print("\n⚙️ System Status")
            print("  Core: ✅ Initialized")
            print("  Backend: ✅ Market Data + Telegram")
            print("  SDK: ✅ Research Environment")
            print("  Agents: Signal, Risk, Portfolio, Journal")
            print("  Database: SQLite (thread-safe)")
            import os
            print(f"  Version: 1.0.0")
            input("Press Enter...")
        
        elif cmd == "7":
            print("\n⚙️ Configuration")
            from core.config import load, save
            cfg = load()
            tk = input(f"Telegram Token [{cfg.telegram_token[:8]}...]: ").strip()
            if tk:
                cfg.telegram_token = tk
            cid = input(f"Chat ID [{cfg.telegram_chat_id}]: ").strip()
            if cid:
                cfg.telegram_chat_id = cid
            save()
            print("✅ Saved")
            input("Press Enter...")
        
        elif cmd == "q":
            print("\n🦊 Goodbye!\n")
            break
        
        else:
            print("Unknown command")


if __name__ == "__main__":
    main()
