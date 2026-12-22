//! # atlas-chart
//!
//! Clean, accessible SVG charts with no dependencies: line, area, grouped bar,
//! horizontal bar, scatter, candlestick and sparklines. Every chart gets "nice" axis ticks, a colorblind-safe
//! palette, a legend when it needs one, hover tooltips, and a text description
//! for screen readers.
//!
//! ```
//! use atlas_chart::{Chart, Theme};
//!
//! let svg = Chart::new()
//!     .title("Weekly active users")
//!     .theme(Theme::light())
//!     .labels(["W1", "W2", "W3", "W4"])
//!     .line("Web", [1200.0, 1350.0, 1600.0, 1580.0])
//!     .line("Mobile", [800.0, 990.0, 1210.0, 1500.0])
//!     .to_svg()
//!     .unwrap();
//! std::fs::write(std::env::temp_dir().join("users.svg"), svg).unwrap();
//! ```

#![forbid(unsafe_code)]

mod chart;
pub mod csv;
mod hbar;
pub mod scale;
mod spark;
mod theme;

pub use chart::{Candle, Chart, ChartError, Mark};
pub use hbar::{BarList, Order};
pub use spark::Sparkline;
pub use theme::Theme;
