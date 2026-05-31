//! QRSDK Terminal — CLI interface for the Quantitative Research SDK.
//!
//! Usage:
//!     qrsdk analyze EUR/USD
//!     qrsdk indicators
//!     qrsdk serve
//!     qrsdk matrix

use clap::{Parser, Subcommand};
use qrsdk_research::QuantResearch;
use qrsdk_core::types::OHLCV;

#[derive(Parser)]
#[command(name = "qrsdk", version = "0.1.0", about = "Quantitative Research SDK")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run full analysis on a pair
    Analyze {
        pair: String,
        #[arg(default_value = "h1")]
        timeframe: String,
        #[arg(default_value_t = 200)]
        bars: usize,
    },
    /// List all available indicators
    Indicators,
    /// Run cause & effect matrix analysis
    Matrix {
        pair: String,
    },
    /// Start the REST API server
    Serve {
        #[arg(default_value_t = 8080)]
        port: u16,
    },
}

fn generate_demo_data(pair: &str, bars: usize) -> Vec<OHLCV> {
    use rand::Rng;
    let now = chrono::Utc::now();
    let mut rng = rand::thread_rng();
    let mut price = match pair {
        "EUR/USD" => 1.08, "GBP/USD" => 1.27, "USD/JPY" => 149.0,
        _ => 1.0,
    };
    let mut data = Vec::with_capacity(bars);
    for i in 0..bars {
        price += rng.gen_range(-0.002..0.002);
        data.push(OHLCV {
            timestamp: now - chrono::Duration::hours((bars - i) as i64),
            open: price,
            high: price + rng.gen_range(0.0..0.003),
            low: price - rng.gen_range(0.0..0.003),
            close: price,
            volume: rng.gen_range(100.0..10000.0),
        });
    }
    data
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { pair, timeframe, bars } => {
            println!("🔬 Analyzing {pair} ({timeframe})...");
            let research = QuantResearch::new();
            let data = generate_demo_data(&pair, bars);
            let result = research.analyze(&data, &pair, &timeframe);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }

        Commands::Indicators => {
            let research = QuantResearch::new();
            let indicators = research.indicators_list();
            println!("📊 Available Indicators ({}):", indicators.len());
            for ind in indicators.chunks(4) {
                println!("  {}", ind.join(", "));
            }
        }

        Commands::Matrix { pair } => {
            println!("🧮 Matrix Analysis for {pair}");
            let data = generate_demo_data(&pair, 200);
            let research = QuantResearch::new();
            let result = research.analyze(&data, &pair, "h1");
            let decision = &result["decision"];
            println!("Action: {}", decision["action"].as_str().unwrap_or("HOLD"));
            println!("Confidence: {:.1}%", decision["confidence"].as_f64().unwrap_or(0.0) * 100.0);
            if let Some(reasons) = decision["reasoning"].as_array() {
                println!("Reasoning:");
                for r in reasons {
                    println!("  • {}", r.as_str().unwrap_or(""));
                }
            }
        }

        Commands::Serve { port } => {
            println!("🚀 Starting QRSDK API server on port {port}...");
            qrsdk_api::server::start(port).await;
        }
    }
}
