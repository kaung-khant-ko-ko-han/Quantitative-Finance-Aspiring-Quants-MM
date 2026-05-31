//! Indicator registry — discover and access all indicators by name.

use qrsdk_core::traits::Indicator;
use qrsdk_core::types::IndicatorResult;
use crate::*;

/// A registry of all available indicators that can be looked up by name.
pub struct IndicatorRegistry {
    indicators: Vec<Box<dyn Indicator>>,
}

impl IndicatorRegistry {
    pub fn new() -> Self {
        let mut reg = Self { indicators: Vec::new() };

        // ─── Trend (Complete) ──────────────────────────
        reg.register(Box::new(VWMA::new(20)));
        reg.register(Box::new(TEMA::new(20)));
        reg.register(Box::new(SMMA::new(20)));
        reg.register(Box::new(AnchoredVWAP::new()));
        reg.register(Box::new(SMA::new(10)));
        reg.register(Box::new(SMA::new(20)));
        reg.register(Box::new(SMA::new(50)));
        reg.register(Box::new(SMA::new(200)));
        reg.register(Box::new(EMA::new(12)));
        reg.register(Box::new(EMA::new(20)));
        reg.register(Box::new(EMA::new(50)));
        reg.register(Box::new(EMA::new(200)));
        reg.register(Box::new(WMA::new(20)));
        reg.register(Box::new(HMA::new(20)));
        reg.register(Box::new(DEMA::new(20)));
        reg.register(Box::new(ZLEMA::new(20)));
        reg.register(Box::new(KAMA::new(10)));
        reg.register(Box::new(GMMA::new()));
        reg.register(Box::new(LinearRegression::new(20)));
        reg.register(Box::new(VWAP::new()));
        reg.register(Box::new(Ichimoku::new()));
        reg.register(Box::new(SuperTrend::new(14, 2.0)));
        reg.register(Box::new(Donchian::new(20)));
        reg.register(Box::new(ParabolicSAR::new()));
        reg.register(Box::new(Aroon::new(25)));

        // ─── Trend Strength (Complete) ──────────────────
        reg.register(Box::new(ADX::new(14)));
        reg.register(Box::new(ChoppinessIndex::new(14)));
        reg.register(Box::new(Vortex::new(14)));

        // ─── Momentum (Complete) ────────────────────────
        reg.register(Box::new(RSI::new(14)));
        reg.register(Box::new(StochRSI::new(14)));
        reg.register(Box::new(Stochastic::new(14)));
        reg.register(Box::new(WilliamsPR::new(14)));
        reg.register(Box::new(CCI::new(20)));
        reg.register(Box::new(MACD::new(12, 26, 9)));
        reg.register(Box::new(MFI::new(14)));
        reg.register(Box::new(ROC::new(12)));
        reg.register(Box::new(TRIX::new(15)));
        reg.register(Box::new(KST::new()));
        reg.register(Box::new(UltimateOscillator::new()));
        reg.register(Box::new(TSI::new(25, 13)));
        reg.register(Box::new(RMI::new(14)));
        reg.register(Box::new(PPO::new(12, 26, 9)));
        reg.register(Box::new(APO::new(12, 26)));
        reg.register(Box::new(ForceIndex::new(13)));
        reg.register(Box::new(ElderRay::new(13)));
        reg.register(Box::new(EaseOfMovement::new(14)));

        // ─── Volatility (Complete) ───────────────────────
        reg.register(Box::new(TrueRange::new()));
        reg.register(Box::new(ATR::new(14)));
        reg.register(Box::new(NATR::new(14)));
        reg.register(Box::new(BollingerBands::new(20, 2.0)));
        reg.register(Box::new(KeltnerChannel::new(20, 14, 2.0)));
        reg.register(Box::new(HistoricalVolatility::new(21)));
        reg.register(Box::new(ChaikinVolatility::new(10)));
        reg.register(Box::new(UlcerIndex::new(14)));
        reg.register(Box::new(VolatilityRatio::new(14)));

        // ─── Institutional (Complete) ────────────────────
        reg.register(Box::new(VolumeProfile::new(10)));
        reg.register(Box::new(FairValueGap::new()));
        reg.register(Box::new(OrderBlock::new()));
        reg.register(Box::new(PremiumDiscount::new(20)));

        reg
    }

    pub fn register(&mut self, indicator: Box<dyn Indicator>) {
        self.indicators.push(indicator);
    }

    pub fn get(&self, name: &str) -> Option<&Box<dyn Indicator>> {
        self.indicators.iter().find(|i| i.name() == name)
    }

    pub fn list(&self) -> Vec<&'static str> {
        self.indicators.iter().map(|i| i.name()).collect()
    }

    pub fn count(&self) -> usize {
        self.indicators.len()
    }

    pub fn compute_all(&self, data: &[qrsdk_core::types::OHLCV]) -> Vec<(&'static str, Vec<IndicatorResult>)> {
        self.indicators.iter().map(|ind| (ind.name(), ind.compute(data))).collect()
    }

    pub fn compute_by_category(&self, data: &[qrsdk_core::types::OHLCV], category: &str) -> Vec<(&'static str, Vec<IndicatorResult>)> {
        self.indicators.iter().filter(|ind| {
            let n = ind.name();
            match category {
                "trend" => matches!(n, "SMA"|"EMA"|"WMA"|"VWMA"|"HMA"|"DEMA"|"TEMA"|"ZLEMA"|"KAMA"|"SMMA"|"GMMA"|"LR"|"VWAP"|"AVWAP"|"ICHIMOKU"|"SUPERTREND"|"DONCHIAN"|"PSAR"|"AROON"),
                "strength" => matches!(n, "ADX"|"CHOP"|"VORTEX"),
                "momentum" => matches!(n, "RSI"|"STOCHRSI"|"STOCH"|"WILLIAMS_R"|"CCI"|"MACD"|"MFI"|"ROC"|"TRIX"|"KST"|"UO"|"TSI"|"RMI"|"PPO"|"APO"|"FORCE_IDX"|"ELDER_RAY"|"EOM"),
                "volatility" => matches!(n, "ATR"|"NATR"|"TRUE_RANGE"|"BB"|"KELTNER"|"HV"|"CHAIKIN_VOL"|"ULCER"|"VOL_RATIO"),
                "institutional" => matches!(n, "VOLUME_PROFILE"|"FVG"|"OB"|"PD"),
                _ => true,
            }
        }).map(|ind| (ind.name(), ind.compute(data))).collect()
    }
}
