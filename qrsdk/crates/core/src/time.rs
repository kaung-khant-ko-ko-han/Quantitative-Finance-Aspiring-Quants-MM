//! Timeframe and session utilities.

use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Timeframe {
    M1, M5, M15, M30,
    H1, H4,
    D1, W1, MN,
}

impl Timeframe {
    pub fn to_minutes(&self) -> i64 {
        match self {
            Self::M1 => 1, Self::M5 => 5, Self::M15 => 15, Self::M30 => 30,
            Self::H1 => 60, Self::H4 => 240,
            Self::D1 => 1440, Self::W1 => 10080, Self::MN => 43200,
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "m1" => Some(Self::M1), "m5" => Some(Self::M5),
            "m15" => Some(Self::M15), "m30" => Some(Self::M30),
            "h1" => Some(Self::H1), "h4" => Some(Self::H4),
            "d1" => Some(Self::D1), "w1" => Some(Self::W1),
            _ => None,
        }
    }
}

/// Session definitions (UTC)
pub enum Session {
    Asian,
    London,
    NewYork,
    LondonNyOverlap,
}

impl Session {
    pub fn active_sessions(utc_hour: u32) -> Vec<Session> {
        let mut active = Vec::new();
        if (0..9).contains(&utc_hour) { active.push(Self::Asian); }
        if (8..17).contains(&utc_hour) { active.push(Self::London); }
        if (13..22).contains(&utc_hour) { active.push(Self::NewYork); }
        if (13..17).contains(&utc_hour) { active.push(Self::LondonNyOverlap); }
        active
    }
}
