# QRSDK — Quantitative Research SDK

A professional-grade Quantitative Research SDK and Trading Terminal Backend Framework built in Rust.

## Architecture

```
qrsdk/
├── core/          Domain model, enums, traits, error types
├── indicators/    59 technical indicators across 5 categories
├── engines/       5 analysis engines with matrix-based scoring
├── matrix/        Configurable cause-effect matrix engine
├── scoring/       Unified quant scoring (0-100)
├── decision/      Decision engine (Buy/Sell/Hold)
├── api/           REST API server (Axum)
├── terminal/      CLI + data loading + analysis pipeline
├── tui/           Terminal UI dashboard (Ratatui)
├── dashboard/     Web dashboard (HTML/JS)
├── agents/        AI agent integration interfaces
├── backtesting/   Backtesting engine
├── portfolio/     Portfolio & risk management
├── research/      Research & statistics module
├── ml/            ML integration module
└── risk/          Risk management
```

## Quick Start

### CLI
```bash
cargo run -- scan EURUSD --bars 200
cargo run -- scan EURUSD --bars 500 --output json
cargo run -- indicators --category trend
cargo run -- engine trend
```

### API Server
```bash
cargo run -p qrsdk-api --bin server
# Server at http://localhost:8080
# Dashboard at http://localhost:8080/
```

### TUI Dashboard
```bash
cargo run -p qrsdk-tui
# Controls: [q] quit, [r] refresh, [→] symbol
```

## Indicator Library (59 total)

| Category | Count | Key Indicators |
|---|---|---|
| Trend | 17 | SMA, EMA, WMA, VWMA, HMA, DEMA, TEMA, KAMA, SMMA, ZLEMA, Ichimoku, SuperTrend, Parabolic SAR, Donchian, Aroon, Linear Regression, GMMA |
| Trend Strength | 7 | ADX, DMI, Vortex, Choppiness, R-Squared, TII, Correlation |
| Momentum | 15 | RSI, MACD, Stochastic, Williams %R, CCI, TSI, RMI, MFI, Force Index, Elder Ray, EOM, ROC, TRIX, KST, Ultimate Oscillator |
| Volatility | 11 | ATR, NATR, True Range, Bollinger, Keltner, Std Dev, HV, RV, Chaikin, Ulcer, Vol Ratio |
| Institutional | 9 | VWAP, Anchored VWAP, MVWAP, Volume Profile, Cum. Delta, FVG, Order Block, Premium/Discount, Liquidity Zones |

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/` | Web Dashboard |
| GET | `/health` | Health check |
| POST | `/analyze` | Run full quant analysis |
| POST | `/analyze/csv` | Analyze with inline CSV data |
| GET | `/indicators` | List all indicators |
| POST | `/engine` | Run specific engine |

## Technology Stack

- **Language**: Rust (edition 2021)
- **Async Runtime**: Tokio
- **Web Framework**: Axum
- **CLI**: Clap
- **TUI**: Ratatui + Crossterm
- **Serialization**: Serde + Serde JSON
- **Database-ready**: PostgreSQL/TimescaleDB schema included
- **Messaging-ready**: NATS/Kafka interfaces stubbed

## License

MIT
