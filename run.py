"""
📊 Quant Terminal Platform — Entry Point

Usage:
    python run.py              # Interactive menu
    python run.py --pipeline   # Run agent pipeline once
    python run.py --research   # Interactive research session
"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def main():
    args = sys.argv[1:]
    
    if "--pipeline" in args:
        from agents.orchestrator import Orchestrator
        print("Running agent pipeline...")
        o = Orchestrator()
        result = o.run_pipeline()
        print(f"  Signals: {result.get('signal', {}).get('signals', 0)}")
        print(f"  Approved: {result.get('approved', 0)}")
    
    elif "--research" in args:
        from sdk.research import ResearchSDK
        pair = args[args.index("--research") + 1] if "--research" in args and len(args) > args.index("--research") + 1 else "EUR/USD"
        sdk = ResearchSDK()
        data = sdk.get_data(pair, "h1", 200)
        analysis = sdk.analyze(data)
        print(f"\n🔬 Research: {pair}")
        print(f"  Trend: {analysis.get('trend')}")
        print(f"  RSI: {analysis.get('rsi',0):.1f}")
        print(f"  Score: {analysis.get('score')}/100")
    
    else:
        from terminal.menu import main as menu
        menu()


if __name__ == "__main__":
    main()
