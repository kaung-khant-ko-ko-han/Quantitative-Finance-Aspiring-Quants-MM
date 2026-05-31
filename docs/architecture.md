# QRSDK Architecture

## Crate Dependency Graph

```
qrsdk-terminal (binary)
    │
    ├── qrsdk-api (REST + WebSocket)
    │   ├── qrsdk-research (Orchestrator)
    │   │   ├── qrsdk-indicators (50+ indicators)
    │   │   ├── qrsdk-engines (5 analysis engines)
    │   │   ├── qrsdk-matrix (Cause & Effect)
    │   │   ├── qrsdk-scoring (Quant Score)
    │   │   └── qrsdk-decision (BUY/SELL/HOLD)
    │   └── qrsdk-core (Domain types, traits)
    │
    └── qrsdk-core
```

## Analysis Pipeline

```
Market Data (OHLCV)
    │
    ▼
Indicator Registry (50+ indicators)
    │
    ├── Trend → SMA, EMA, Ichimoku, SuperTrend, VWAP...
    ├── Strength → ADX, DMI, Choppiness Index
    ├── Momentum → RSI, Stochastic, MACD, CCI
    ├── Volatility → ATR, Bollinger Bands, Historical Vol
    └── Institutional → Volume Profile, FVG, Order Block
    │
    ▼
Analysis Engines (Weighted evidence)
    │
    ├── Trend Engine → Bullish/Bearish/Neutral + confidence
    ├── Strength Engine → Weak/Moderate/Strong/Extreme
    ├── Momentum Engine → Bullish/Bearish momentum
    ├── Volatility Engine → Low/Normal/High/Extreme
    └── Institutional Engine → Smart money bias
    │
    ▼
Cause & Effect Matrix (Configurable rules)
    │
    ▼
Quant Score Engine (0-100 weighted)
    │
    ▼
Decision Engine → BUY/SELL/HOLD + reasoning
```

## Key Traits

- `Indicator` — Compute indicator values from OHLCV
- `AnalysisEngine` — Multi-indicator analysis
- `MatrixEngine` — Configurable rule-based evidence
- `ScoringEngine` — Combine analyses into score
- `DecisionMaker` — Produce trade decision
- `MarketDataProvider` — Data source abstraction
- `AnalysisExport` — JSON serialization

## CLI Usage

```bash
# Analyze a pair
qrsdk analyze EUR/USD h1 200

# List indicators
qrsdk indicators

# Matrix analysis
qrsdk matrix EUR/USD

# Start API server
qrsdk serve 8080
```
