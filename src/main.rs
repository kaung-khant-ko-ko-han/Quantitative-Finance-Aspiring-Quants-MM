use clap::{Parser, Subcommand};
use qrsdk_terminal::data;
use qrsdk_terminal::analysis;
use qrsdk_core::traits::{Indicator, Engine};
use qrsdk_terminal::output;

/// QRSDK — Quantitative Research SDK & Trading Terminal
#[derive(Parser)]
#[command(name = "qrsdk")]
#[command(version = "0.1.0")]
#[command(about = "Quantitative Research SDK & Trading Terminal", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Full quantitative analysis of a symbol
    Scan {
        /// Symbol to analyze (e.g. EURUSD)
        symbol: String,

        /// Path to CSV data file (OHLCV format: timestamp,open,high,low,close,volume)
        #[arg(short = 'f', long = "file")]
        file: Option<String>,

        /// Number of bars to generate for demo (default: 200)
        #[arg(short = 'n', long = "bars", default_value = "200")]
        bars: usize,

        /// Output format: table (default) or json
        #[arg(short = 'o', long = "output", default_value = "table")]
        output: String,
    },

    /// List available indicators by category
    Indicators {
        /// Filter by category: trend, trend_strength, momentum, volatility, institutional
        #[arg(short = 'c', long = "category")]
        category: Option<String>,
    },

    /// Run a specific analysis engine
    Engine {
        /// Engine type: trend, trend_strength, momentum, volatility, institutional
        engine_type: String,

        /// Path to CSV data file
        #[arg(short = 'f', long = "file")]
        file: Option<String>,
    },

    /// Show version info
    Version,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Scan { symbol, file, bars, output } => {
            // Load or generate data
            let data = if let Some(path) = file {
                match data::load_csv(path) {
                    Ok(d) => {
                        println!("Loaded {} bars from {}", d.len(), path);
                        d
                    }
                    Err(e) => {
                        eprintln!("Error loading data: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                let d = data::generate_synthetic(*bars, 1.1000, 0.01);
                println!("Generated {} synthetic bars for demo", d.len());
                d
            };

            // Run analysis
            match analysis::run_analysis(symbol, &data) {
                Ok(result) => {
                    match output.as_str() {
                        "json" => output::print_json(&result),
                        _ => output::print_table(&result),
                    }
                }
                Err(e) => {
                    eprintln!("Analysis error: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Indicators { category } => {
            print_indicators(category.as_deref());
        }

        Commands::Engine { engine_type, file } => {
            // Simple engine runner
            let data = if let Some(path) = file {
                match data::load_csv(path) {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("Error loading data: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                data::generate_synthetic(200, 1.1000, 0.01)
            };

            let (_, high, low, close, volume) = data::extract_arrays(&data);
            let price = close.last().copied().unwrap_or(0.0);

            let mut engine_input = serde_json::json!({
                "price": price,
                "symbol": "DEMO",
            });

            // Add some indicators
            if let Ok(v) = qrsdk_indicators::trend::Ema::new(20).calculate(&close) {
                if let Some(&val) = v.last() { engine_input["ema_20"] = serde_json::json!(val); }
            }
            if let Ok(v) = qrsdk_indicators::trend::Ema::new(50).calculate(&close) {
                if let Some(&val) = v.last() { engine_input["ema_50"] = serde_json::json!(val); }
            }
            if let Ok(v) = qrsdk_indicators::institutional::Vwap::new().calculate(&(high.clone(), low.clone(), close.clone(), volume.clone())) {
                if let Some(&val) = v.vwap.last() { engine_input["vwap"] = serde_json::json!(val); }
            }

            let result = match engine_type.as_str() {
                "trend" => {
                    let engine = qrsdk_engines::trend::TrendEngine::new();
                    let r = engine.analyze(&engine_input).unwrap();
                    serde_json::to_value(&r).unwrap()
                }
                "trend_strength" => {
                    let engine = qrsdk_engines::trend_strength::TrendStrengthEngine::new();
                    let r = engine.analyze(&engine_input).unwrap();
                    serde_json::to_value(&r).unwrap()
                }
                "momentum" => {
                    let engine = qrsdk_engines::momentum::MomentumEngine::new();
                    let r = engine.analyze(&engine_input).unwrap();
                    serde_json::to_value(&r).unwrap()
                }
                "volatility" => {
                    let engine = qrsdk_engines::volatility::VolatilityEngine::new();
                    let r = engine.analyze(&engine_input).unwrap();
                    serde_json::to_value(&r).unwrap()
                }
                "institutional" => {
                    let engine = qrsdk_engines::institutional::InstitutionalEngine::new();
                    let r = engine.analyze(&engine_input).unwrap();
                    serde_json::to_value(&r).unwrap()
                }
                _ => {
                    eprintln!("Unknown engine: {}. Use: trend, trend_strength, momentum, volatility, institutional", engine_type);
                    std::process::exit(1);
                }
            };

            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }

        Commands::Version => {
            println!("QRSDK v{}", env!("CARGO_PKG_VERSION"));
            println!("Quantitative Research SDK & Trading Terminal");
            println!("Technology: Rust + Tokio + Axum + Serde");
            println!("Indicators: 59 technical indicators across 5 categories");
        }
    }
}

fn print_indicators(category: Option<&str>) {
    let all = [
        ("TREND", vec![
            "SMA", "EMA", "WMA", "VWMA", "HMA", "DEMA", "TEMA",
            "KAMA", "SMMA", "ZLEMA", "Ribbon", "GMMA",
            "Ichimoku Cloud", "SuperTrend", "Parabolic SAR",
            "Donchian Channel", "Aroon", "Linear Regression",
        ]),
        ("TREND STRENGTH", vec![
            "ADX", "DMI (+DI/-DI)", "Vortex Indicator",
            "Choppiness Index", "R-Squared", "Trend Intensity Index",
            "Correlation Coefficient",
        ]),
        ("MOMENTUM", vec![
            "RSI", "Stochastic RSI", "MACD", "Stochastic",
            "Williams %R", "CCI", "TSI", "RMI",
            "MFI", "Force Index", "Elder Ray", "Ease of Movement",
            "ROC", "TRIX", "KST", "Ultimate Oscillator",
        ]),
        ("VOLATILITY", vec![
            "ATR", "NATR", "True Range", "Bollinger Bands",
            "Keltner Channel", "Standard Deviation",
            "Historical Volatility", "Realized Volatility",
            "Chaikin Volatility", "Ulcer Index", "Volatility Ratio",
        ]),
        ("INSTITUTIONAL", vec![
            "VWAP", "Anchored VWAP", "MVWAP", "Volume Profile (POC/VAH/VAL)",
            "Cumulative Delta", "Fair Value Gap", "Order Block",
            "Premium/Discount Arrays", "Liquidity Zones",
        ]),
    ];

    println!();
    println!("  QRSDK Indicator Library");
    println!("  {} indicators across 5 categories", 59);
    println!();

    for (cat, indicators) in &all {
        if let Some(filter) = category {
            if !cat.contains(&filter.to_uppercase()) {
                continue;
            }
        }

        println!("  {}:", cat);
        for (i, ind) in indicators.iter().enumerate() {
            if i % 3 == 0 {
                print!("    ");
            }
            print!("{:22}", ind);
            if (i + 1) % 3 == 0 || i == indicators.len() - 1 {
                println!();
            }
        }
        println!();
    }
}
