//! Market pair definitions and metadata.

pub struct PairInfo {
    pub name: &'static str,
    pub pip_size: f64,
    pub lot_value: f64,
    pub spread_avg: f64,
    pub category: PairCategory,
}

#[derive(Debug, Clone)]
pub enum PairCategory {
    Major,
    Minor,
    Exotic,
    Crypto,
    Commodity,
    Index,
}

pub fn get_pair_info(pair: &str) -> Option<PairInfo> {
    match pair {
        "EUR/USD" => Some(PairInfo { name: "EUR/USD", pip_size: 0.0001, lot_value: 100_000.0, spread_avg: 0.0001, category: PairCategory::Major }),
        "GBP/USD" => Some(PairInfo { name: "GBP/USD", pip_size: 0.0001, lot_value: 100_000.0, spread_avg: 0.00015, category: PairCategory::Major }),
        "USD/JPY" => Some(PairInfo { name: "USD/JPY", pip_size: 0.01, lot_value: 100_000.0, spread_avg: 0.01, category: PairCategory::Major }),
        "USD/CHF" => Some(PairInfo { name: "USD/CHF", pip_size: 0.0001, lot_value: 100_000.0, spread_avg: 0.00015, category: PairCategory::Major }),
        "AUD/USD" => Some(PairInfo { name: "AUD/USD", pip_size: 0.0001, lot_value: 100_000.0, spread_avg: 0.00012, category: PairCategory::Major }),
        "USD/CAD" => Some(PairInfo { name: "USD/CAD", pip_size: 0.0001, lot_value: 100_000.0, spread_avg: 0.00012, category: PairCategory::Major }),
        _ => None,
    }
}
