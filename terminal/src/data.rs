// Market data loading — CSV, JSON, and synthetic data
use qrsdk_core::types::OHLCV;
use qrsdk_core::error::{Result, Error};
use std::path::Path;

/// Load OHLCV data from a CSV file
/// Expected format: timestamp,open,high,low,close,volume
pub fn load_csv(path: &str) -> Result<Vec<OHLCV>> {
    let path = Path::new(path);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path)
        .map_err(|e| Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;

    let mut data = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|e| {
            Error::Data(format!("CSV parse error: {}", e))
        })?;

        if record.len() < 6 {
            continue;
        }

        let s0: &str = &record[0];
        let s1: &str = &record[1];
        let s2: &str = &record[2];
        let s3: &str = &record[3];
        let s4: &str = &record[4];
        let s5: &str = &record[5];

        let timestamp: i64 = s0.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid timestamp '{}': {}", s0, e))
        })?;
        let open: f64 = s1.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid open '{}': {}", s1, e))
        })?;
        let high: f64 = s2.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid high '{}': {}", s2, e))
        })?;
        let low: f64 = s3.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid low '{}': {}", s3, e))
        })?;
        let close: f64 = s4.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid close '{}': {}", s4, e))
        })?;
        let volume: f64 = s5.trim().parse().map_err(|e| {
            Error::Data(format!("Invalid volume '{}': {}", s5, e))
        })?;

        data.push(OHLCV::new(timestamp, open, high, low, close, volume));
    }

    if data.is_empty() {
        return Err(Error::Data("No data loaded from CSV".into()));
    }

    Ok(data)
}

/// Generate synthetic OHLCV data for testing/demo
pub fn generate_synthetic(bars: usize, start_price: f64, volatility: f64) -> Vec<OHLCV> {
    let base_ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let mut data = Vec::with_capacity(bars);
    let mut price = start_price;

    for i in 0..bars {
        let timestamp = base_ts - (bars as i64 - i as i64) * 3600; // hourly bars
        let change = (i as f64 * 0.02).sin() * volatility * 0.5  // trend
            + (i as f64 * 0.1).sin() * volatility * 0.3          // cycle
            + (rand::random::<f64>() - 0.5) * volatility;         // noise

        price += change;
        let high = price + (rand::random::<f64>() * volatility);
        let low = price - (rand::random::<f64>() * volatility);
        let open = price + (rand::random::<f64>() - 0.5) * volatility * 0.3;
        let close = price;
        let volume = 1000.0 + rand::random::<f64>() * 5000.0;

        data.push(OHLCV::new(timestamp, open.max(low), high.max(open), low.min(close), close, volume));
    }

    data
}

/// Extract price arrays from OHLCV data
pub fn extract_arrays(data: &[OHLCV]) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = data.len();
    let mut open = Vec::with_capacity(n);
    let mut high = Vec::with_capacity(n);
    let mut low = Vec::with_capacity(n);
    let mut close = Vec::with_capacity(n);
    let mut volume = Vec::with_capacity(n);

    for bar in data {
        open.push(bar.open);
        high.push(bar.high);
        low.push(bar.low);
        close.push(bar.close);
        volume.push(bar.volume);
    }

    (open, high, low, close, volume)
}
