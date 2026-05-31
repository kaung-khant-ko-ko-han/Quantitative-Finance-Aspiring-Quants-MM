use qrsdk_core::types::*;
use qrsdk_core::enums::*;

/// Print analysis as a formatted table
pub fn print_table(analysis: &QuantAnalysis) {
    let line = "─".repeat(60);

    println!();
    println!("  ╔══════════════════════════════════════════════════════════╗");
    println!("  ║              QRSDK QUANTITATIVE ANALYSIS                ║");
    println!("  ╚══════════════════════════════════════════════════════════╝");
    println!();
    println!("  Symbol      : {}", analysis.symbol);
    println!("  Timestamp   : {}", format_ts(analysis.timestamp));
    println!("  {} ", line);

    // Engine outputs
    print_engine_row("Trend", analysis.trend.direction.as_str(), analysis.trend.confidence, &analysis.trend.reasons);
    print_engine_row("Strength", analysis.trend_strength.strength.as_str(), analysis.trend_strength.score, &analysis.trend_strength.reasons);
    print_engine_row("Momentum", analysis.momentum.state.as_str(), analysis.momentum.score, &analysis.momentum.reasons);
    print_engine_row("Volatility", analysis.volatility.level.as_str(), analysis.volatility.score, &analysis.volatility.reasons);
    print_engine_row("Institutional", analysis.institutional.bias.as_str(), analysis.institutional.score, &analysis.institutional.reasons);

    println!("  {} ", line);

    // Quant Score
    println!("  Quant Score  : {:.1}/100", analysis.quant_score.total);
    println!("    Trend          : {:.1}", analysis.quant_score.trend_score);
    println!("    Trend Strength : {:.1}", analysis.quant_score.trend_strength_score);
    println!("    Momentum       : {:.1}", analysis.quant_score.momentum_score);
    println!("    Institutional  : {:.1}", analysis.quant_score.institutional_score);

    println!("  {} ", line);

    // Decision
    let (color_open, color_close) = match analysis.decision.decision {
        Decision::Buy => ("\x1b[32m", "\x1b[0m"),      // green
        Decision::Sell => ("\x1b[31m", "\x1b[0m"),     // red
        Decision::Hold => ("\x1b[33m", "\x1b[0m"),     // yellow
    };
    println!("  Decision     : {}{}{} (conf: {:.0}%)",
        color_open, analysis.decision.decision.as_str(), color_close,
        analysis.decision.confidence);

    println!("  Trade Bias   : {}", analysis.trade_bias.as_str());
    println!("  Market State : {}", format_regime(&analysis.market_regime));

    if !analysis.decision.reasons.is_empty() {
        println!();
        println!("  Reasons:");
        for reason in &analysis.decision.reasons {
            println!("    • {}", reason);
        }
    }

    if !analysis.decision.contributing_factors.is_empty() {
        println!();
        println!("  Contributing Factors:");
        for factor in &analysis.decision.contributing_factors {
            let arrow = if factor.impact > 0.0 { "↑" } else { "↓" };
            println!("    {} {} ({:+.1})", arrow, factor.name, factor.impact);
        }
    }
    println!();
}

fn print_engine_row(label: &str, value: &str, score: f64, _reasons: &[String]) {
    let colored = colorize_by_score(value, score);
    println!("  {:14}: {}  (score: {:5.1})", label, colored, score);
}

fn colorize_by_score(value: &str, score: f64) -> String {
    let (color, reset) = if value.contains("Bullish") || value.contains("Strong") || value.contains("Very Strong") {
        ("\x1b[32m", "\x1b[0m")  // green
    } else if value.contains("Bearish") || value.contains("Weak") {
        ("\x1b[31m", "\x1b[0m")  // red
    } else if value.contains("High") || value.contains("Extreme") {
        ("\x1b[33m", "\x1b[0m")  // yellow
    } else {
        ("\x1b[37m", "\x1b[0m")  // white
    };

    if score >= 70.0 {
        format!("{}{}{}", color, value, reset)
    } else {
        value.to_string()
    }
}

/// Output as JSON
pub fn print_json(analysis: &QuantAnalysis) {
    match serde_json::to_string_pretty(analysis) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("JSON serialization error: {}", e),
    }
}

fn format_ts(ts: i64) -> String {
    
    if ts == 0 { return "N/A".to_string(); }
    let secs = ts as u64;
    if let Some(sys_time) = std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(secs)) {
        if let Ok(dt) = time::OffsetDateTime::from_unix_timestamp(ts) {
            let fmt = time::format_description::parse("[year]-[month]-[day] [hour]:[minute]").unwrap();
            return format!("{}", dt.format(&fmt).unwrap_or_default());
        }
    }
    ts.to_string()
}

fn format_regime(regime: &MarketRegime) -> String {
    match regime {
        MarketRegime::Trending => "\x1b[32mTrending\x1b[0m".to_string(),
        MarketRegime::Ranging => "\x1b[33mRanging\x1b[0m".to_string(),
        MarketRegime::Volatile => "\x1b[31mVolatile\x1b[0m".to_string(),
        MarketRegime::Quiet => "\x1b[36mQuiet\x1b[0m".to_string(),
    }
}
