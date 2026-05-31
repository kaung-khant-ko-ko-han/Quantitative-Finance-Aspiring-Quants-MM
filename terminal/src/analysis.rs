use qrsdk_core::types::*;
use qrsdk_core::enums::*;
use qrsdk_core::traits::{Indicator, Engine, Scorer};
use qrsdk_core::error::Result;
use qrsdk_indicators::trend::*;
use qrsdk_indicators::trend_strength::*;
use qrsdk_indicators::momentum::*;
use qrsdk_indicators::volatility::*;
use qrsdk_indicators::institutional::*;
use qrsdk_engines::trend::TrendEngine;
use qrsdk_engines::trend_strength::TrendStrengthEngine;
use qrsdk_engines::momentum::MomentumEngine;
use qrsdk_engines::volatility::VolatilityEngine;
use qrsdk_engines::institutional::InstitutionalEngine;
use qrsdk_scoring::QuantScorer;
use qrsdk_decision::DecisionEngine;
use crate::data;

/// Run full quantitative analysis on loaded data
pub fn run_analysis(
    symbol: &str,
    data: &[OHLCV],
) -> Result<QuantAnalysis> {
    let (open, high, low, close, volume) = data::extract_arrays(data);
    let timestamp = data.last().map(|b| b.timestamp).unwrap_or(0);

    // === 1. Calculate ALL indicators for all engines ===
    // Trend
    let ema_20 = Ema::new(20).calculate(&close).unwrap_or_default();
    let ema_50 = Ema::new(50).calculate(&close).unwrap_or_default();
    let ema_200 = Ema::new(200).calculate(&close).unwrap_or_default();
    let st = SuperTrend::new(10, 3.0).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let psar = ParabolicSar::new().calculate(&(high.clone(), low.clone())).ok();
    let aroon = Aroon::new(14).calculate(&(high.clone(), low.clone())).ok();
    let linreg = LinearRegression::new(14).calculate(&close).ok();

    // Trend Strength
    let adx = Adx::new(14).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let dmi = Dmi::new(14).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let vortex = Vortex::new(14).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let chop = ChoppinessIndex::new(14).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let r2 = RSquaredTrendStrength::new(14).calculate(&close).ok();

    // Momentum
    let rsi_val = Rsi::new(14).calculate(&close).unwrap_or_default();
    let macd = Macd::new(12, 26, 9).calculate(&close).ok();
    let stoch = Stochastic::new(14, 3).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let wr = WilliamsR::new(14).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let cci = Cci::new(20).calculate(&(high.clone(), low.clone(), close.clone())).ok();
    let roc = Roc::new(14).calculate(&close).ok();
    let mfi_full = MfiFull::new(14).calculate(&(high.clone(), low.clone(), close.clone(), volume.clone())).ok();

    // Volatility
    let atr = Atr::new(14).calculate(&(high.clone(), low.clone(), close.clone())).unwrap_or_default();
    let bb = BollingerBands::new(20, 2.0).calculate(&close).ok();
    let hv = HistoricalVolatility::new(14).calculate(&close).ok();
    let std_dev = StdDev::new(14).calculate(&close).ok();
    let vr = VolatilityRatio::new(14).calculate(&(high.clone(), low.clone())).ok();

    // Institutional
    let vwap = Vwap::new().calculate(&(high.clone(), low.clone(), close.clone(), volume.clone())).ok();
    let fvg = FairValueGap::new().calculate(&(open.clone(), high.clone(), low.clone())).ok();
    let ob = OrderBlock::new().calculate(&(open.clone(), high.clone(), low.clone())).ok();

    // === 2. Build engine input with ALL indicator values ===
    let price = close.last().copied().unwrap_or(0.0);
    let mut engine_input = serde_json::json!({
        "price": price,
        "symbol": symbol,
    });

    // Trend inputs
    if let Some(&v) = ema_20.last() { engine_input["ema_20"] = serde_json::json!(v); }
    if let Some(&v) = ema_50.last() { engine_input["ema_50"] = serde_json::json!(v); }
    if let Some(&v) = ema_200.last() { engine_input["ema_200"] = serde_json::json!(v); }
    if let Some(st_out) = &st {
        if let Some(&d) = st_out.direction.last() {
            engine_input["supertrend"] = serde_json::json!(if d { "bullish" } else { "bearish" });
        }
    }
    if let Some(psar_out) = &psar {
        if let Some(&v) = psar_out.last() {
            if let Some(&c) = close.last() {
                engine_input["sar"] = serde_json::json!(if c > v { "bullish" } else { "bearish" });
            }
        }
    }
    if let Some(a) = &aroon {
        if let Some(&v) = a.aroon_up.last() {
            engine_input["aroon_up"] = serde_json::json!(v);
        }
        if let Some(&v) = a.aroon_down.last() {
            engine_input["aroon_down"] = serde_json::json!(v);
        }
    }
    if let Some(lr) = &linreg {
        if let Some(&v) = lr.slope.last() { engine_input["regression_slope"] = serde_json::json!(v); }
    }

    // Trend Strength inputs
    if let Some(adx_out) = &adx {
        if let Some(&v) = adx_out.last() { engine_input["adx_14"] = serde_json::json!(v); }
    }
    if let Some(dmi_out) = &dmi {
        if let Some(&v) = dmi_out.plus_di.last() { engine_input["di_plus"] = serde_json::json!(v); }
        if let Some(&v) = dmi_out.minus_di.last() { engine_input["di_minus"] = serde_json::json!(v); }
    }
    if let Some(vt) = &vortex {
        if let Some(&v) = vt.vi_plus.last() { engine_input["vi_plus"] = serde_json::json!(v); }
        if let Some(&v) = vt.vi_minus.last() { engine_input["vi_minus"] = serde_json::json!(v); }
    }
    if let Some(chop_out) = &chop {
        if let Some(&v) = chop_out.last() { engine_input["choppiness"] = serde_json::json!(v); }
    }
    if let Some(r2_out) = &r2 {
        if let Some(&v) = r2_out.last() { engine_input["r_squared"] = serde_json::json!(v); }
    }

    // Momentum inputs
    if let Some(&v) = rsi_val.last() { engine_input["rsi_14"] = serde_json::json!(v); }
    if let Some(macd_out) = &macd {
        if let Some(&v) = macd_out.histogram.last() { engine_input["macd_histogram"] = serde_json::json!(v); }
    }
    if let Some(stoch_out) = &stoch {
        if let Some(&v) = stoch_out.k.last() { engine_input["stoch_k"] = serde_json::json!(v); }
    }
    if let Some(wr_out) = &wr {
        if let Some(&v) = wr_out.last() { engine_input["williams_r"] = serde_json::json!(v); }
    }
    if let Some(cci_out) = &cci {
        if let Some(&v) = cci_out.last() { engine_input["cci_20"] = serde_json::json!(v); }
    }
    if let Some(roc_out) = &roc {
        if let Some(&v) = roc_out.last() { engine_input["roc_14"] = serde_json::json!(v); }
    }
    if let Some(mfi_out) = &mfi_full {
        if let Some(&v) = mfi_out.last() { engine_input["mfi_14"] = serde_json::json!(v); }
    }

    // Volatility inputs
    if let Some(&v) = atr.last() { engine_input["atr_14"] = serde_json::json!(v); }
    if atr.len() >= 2 {
        engine_input["atr_14_prev"] = serde_json::json!(atr[atr.len() - 2]);
    }
    if let Some(bb_out) = &bb {
        if let Some(&v) = bb_out.bandwidth.last() { engine_input["bb_width"] = serde_json::json!(v); }
    }
    if let Some(hv_out) = &hv {
        if let Some(&v) = hv_out.last() { engine_input["hv_14"] = serde_json::json!(v); }
    }
    if let Some(sd_out) = &std_dev {
        if let Some(&v) = sd_out.last() { engine_input["std_dev_14"] = serde_json::json!(v); }
    }
    if let Some(vr_out) = &vr {
        if let Some(&v) = vr_out.last() { engine_input["volatility_ratio"] = serde_json::json!(v); }
    }

    // Institutional inputs
    if let Some(vwap_out) = &vwap {
        if let Some(&v) = vwap_out.vwap.last() {
            engine_input["vwap"] = serde_json::json!(v);
            let prem = if v != 0.0 { (price - v) / v * 100.0 } else { 0.0 };
            engine_input["premium_ratio"] = serde_json::json!(prem);
        }
    }
    if let Some(fvg_out) = &fvg {
        engine_input["fvg_bullish"] = serde_json::json!(fvg_out.bullish.len());
        engine_input["fvg_bearish"] = serde_json::json!(fvg_out.bearish.len());
    }
    if let Some(ob_out) = &ob {
        engine_input["ob_bullish"] = serde_json::json!(ob_out.bullish_blocks.len());
        engine_input["ob_bearish"] = serde_json::json!(ob_out.bearish_blocks.len());
    }

    // === 3. Run engines ===
    let trend_result = TrendEngine::new().analyze(&engine_input)?;
    let trend_strength_result = TrendStrengthEngine::new().analyze(&engine_input)?;
    let momentum_result = MomentumEngine::new().analyze(&engine_input)?;
    let volatility_result = VolatilityEngine::new().analyze(&engine_input)?;
    let institutional_result = InstitutionalEngine::new().analyze(&engine_input)?;

    // === 4. Build QuantAnalysis ===
    let mut analysis = QuantAnalysis {
        timestamp,
        symbol: symbol.to_string(),
        trend: trend_result,
        trend_strength: trend_strength_result,
        momentum: momentum_result,
        volatility: volatility_result,
        institutional: institutional_result,
        quant_score: QuantScore {
            total: 0.0,
            trend_score: 0.0,
            trend_strength_score: 0.0,
            momentum_score: 0.0,
            volatility_score: 0.0,
            institutional_score: 0.0,
        },
        trade_bias: TradeBias::Neutral,
        decision: DecisionOutput {
            decision: Decision::Hold,
            confidence: 0.0,
            quant_score: QuantScore { total: 0.0, trend_score: 0.0, trend_strength_score: 0.0, momentum_score: 0.0, volatility_score: 0.0, institutional_score: 0.0 },
            reasons: vec![],
            contributing_factors: vec![],
        },
        market_regime: MarketRegime::Ranging,
    };

    // === 5. Score & decide ===
    let scorer = QuantScorer::new();
    let quant_score = scorer.score(&analysis)?;
    analysis.quant_score = quant_score;

    let decision_engine = DecisionEngine::new();
    analysis.decision = decision_engine.decide(&analysis)?;

    // Trade bias from quant score
    analysis.trade_bias = if analysis.quant_score.total >= 60.0 {
        TradeBias::Buy
    } else if analysis.quant_score.total <= 40.0 {
        TradeBias::Sell
    } else {
        TradeBias::Neutral
    };

    // Market regime heuristic
    analysis.market_regime = if analysis.trend_strength.score >= 60.0 {
        MarketRegime::Trending
    } else if analysis.volatility.score >= 70.0 {
        MarketRegime::Volatile
    } else if analysis.volatility.score <= 30.0 {
        MarketRegime::Quiet
    } else {
        MarketRegime::Ranging
    };

    Ok(analysis)
}
