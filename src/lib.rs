//! Analytics library — statistical helpers for time-series data.

pub mod stats;
pub mod series;

/// A single observation on a time series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    pub timestamp: i64,
    pub value: f64,
}

impl Observation {
    pub fn new(timestamp: i64, value: f64) -> Self {
        Self { timestamp, value }
    }
}
