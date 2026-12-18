//! Color themes. The categorical colors are a validated, colorblind-safe
//! palette: keep the slot order, it is what keeps neighbors distinguishable.

/// Colors and type for one chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub background: String,
    pub text: String,
    pub muted: String,
    pub grid: String,
    pub axis: String,
    /// Series colors, used in this order.
    pub series: Vec<String>,
    /// Candle color for a close above the open.
    pub up: String,
    /// Candle color for a close below the open.
    pub down: String,
    pub font: String,
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

impl Theme {
    /// Dark navy theme (the default).
    pub fn dark() -> Theme {
        Theme {
            background: "#0b0d1a".into(),
            text: "#e8ebff".into(),
            muted: "#8b91b8".into(),
            grid: "#1d2140".into(),
            axis: "#3a4070".into(),
            series: s(&[
                "#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23", "#9887ef", "#eb6263",
            ]),
            up: "#0aac23".into(),
            down: "#eb6263".into(),
            font: "Inter, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif".into(),
        }
    }

    /// Light theme for documents and print.
    pub fn light() -> Theme {
        Theme {
            background: "#ffffff".into(),
            text: "#191b2e".into(),
            muted: "#5b6183".into(),
            grid: "#eceef5".into(),
            axis: "#c9cde0".into(),
            series: s(&[
                "#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647",
            ]),
            up: "#008a17".into(),
            down: "#dc3c3d".into(),
            font: "Inter, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif".into(),
        }
    }

    /// Looks a theme up by name (`dark` or `light`).
    pub fn by_name(name: &str) -> Option<Theme> {
        match name.to_ascii_lowercase().as_str() {
            "dark" => Some(Theme::dark()),
            "light" => Some(Theme::light()),
            _ => None,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::dark()
    }
}
