//! A small CSV reader for chart data: quoted fields, comma, semicolon or tab
//! separators (detected automatically), and forgiving number parsing.

use std::fmt;

/// A parsed table with a header row.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvError(pub String);

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CsvError {}

fn detect_delimiter(first_line: &str) -> char {
    // A comma inside a quoted header such as "Sales, net" separates nothing.
    let outside: String = first_line.split('"').step_by(2).collect();
    [',', ';', '\t']
        .into_iter()
        .max_by_key(|d| outside.matches(*d).count())
        .filter(|d| outside.contains(*d))
        .unwrap_or(',')
}

fn split_records(text: &str, delim: char) -> Result<Vec<Vec<String>>, CsvError> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    let mut line = 1;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                if c == '\n' {
                    line += 1;
                }
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if field.trim().is_empty() => {
                field.clear();
                quoted = true;
            }
            c if c == delim => record.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                record.push(std::mem::take(&mut field));
                if !(record.len() == 1 && record[0].trim().is_empty()) {
                    records.push(std::mem::take(&mut record));
                } else {
                    record.clear();
                }
                line += 1;
            }
            _ => field.push(c),
        }
    }
    if quoted {
        return Err(CsvError(format!("unclosed quote that starts before line {line}")));
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(records)
}

impl Table {
    /// Parses CSV text. The first row is the header.
    pub fn parse(text: &str) -> Result<Table, CsvError> {
        let text = text.trim_start_matches('\u{feff}');
        let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
        let delim = detect_delimiter(first);
        let mut records = split_records(text, delim)?;
        if records.is_empty() {
            return Err(CsvError("the file is empty".into()));
        }
        let headers: Vec<String> = records
            .remove(0)
            .into_iter()
            .map(|h| h.trim().to_string())
            .collect();
        // Spreadsheets often end an export with rows of bare separators.
        while records
            .last()
            .is_some_and(|r| r.iter().all(|f| f.trim().is_empty()))
        {
            records.pop();
        }
        for (i, r) in records.iter_mut().enumerate() {
            if r.len() > headers.len() {
                return Err(CsvError(format!(
                    "row {} has {} fields but the header has {}",
                    i + 2,
                    r.len(),
                    headers.len()
                )));
            }
            r.resize(headers.len(), String::new());
        }
        Ok(Table {
            headers,
            rows: records,
        })
    }

    /// Finds a column by name (case-insensitive) or 1-based number.
    pub fn column(&self, name: &str) -> Result<usize, CsvError> {
        if let Some(i) = self
            .headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case(name.trim()))
        {
            return Ok(i);
        }
        if let Ok(n) = name.trim().parse::<usize>() {
            if n >= 1 && n <= self.headers.len() {
                return Ok(n - 1);
            }
        }
        Err(CsvError(format!(
            "no column named `{name}` (columns: {})",
            self.headers.join(", ")
        )))
    }

    /// The text values of a column.
    pub fn text(&self, col: usize) -> Vec<String> {
        self.rows.iter().map(|r| r[col].trim().to_string()).collect()
    }

    /// The numeric values of a column. Empty cells become `NaN` (a gap).
    pub fn numbers(&self, col: usize) -> Result<Vec<f64>, CsvError> {
        let comma = self.comma_is_decimal(col);
        self.rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let cell = r[col].trim();
                if is_missing(cell) {
                    return Ok(f64::NAN);
                }
                parse_cell(cell, comma).ok_or_else(|| {
                    CsvError(format!(
                        "row {}, column `{}`: `{cell}` is not a number",
                        i + 2,
                        self.headers[col]
                    ))
                })
            })
            .collect()
    }

    /// True when a cell such as `12,50` shows that the comma marks decimals.
    /// `1,234` alone stays a thousands separator.
    fn uses_decimal_comma(&self, col: usize) -> bool {
        self.rows.iter().any(|r| {
            let cell = accounting(&r[col]);
            cell.rsplit_once(',').is_some_and(|(before, after)| {
                // `12,50 €`, `12,5%` and `(12,50)` still end in decimals.
                let after = after.trim_end_matches(|c| ")%$€£¥ \u{a0}".contains(c));
                // Three digits read as thousands, except in `0,125`.
                let zero = before.trim_start_matches(|c| "(-+$€£¥ \u{a0}".contains(c)) == "0";
                !after.is_empty() && (after.len() != 3 || zero) && after.chars().all(|c| c.is_ascii_digit())
            }) && parse_cell(cell, true).is_some()
        })
    }

    /// Decides how to read one column. A column such as `1.250` has no decimals
    /// of its own to go by, so another column with decimal commas settles it.
    fn comma_is_decimal(&self, col: usize) -> bool {
        self.uses_decimal_comma(col)
            || (self.uses_dot_thousands(col)
                && (0..self.headers.len()).any(|c| c != col && self.uses_decimal_comma(c)))
    }

    /// True when every dot in the column separates groups of three digits.
    fn uses_dot_thousands(&self, col: usize) -> bool {
        let mut dotted = false;
        let all = self.rows.iter().all(|r| {
            let cell = accounting(&r[col]);
            let bare = cell.trim_matches(|c| "()-%$€£¥ \u{a0}".contains(c));
            if is_missing(cell) || !bare.contains('.') {
                return !bare.contains(',');
            }
            dotted = true;
            let mut groups = bare.split('.');
            let digits = |g: &str| g.bytes().all(|b| b.is_ascii_digit());
            let first = groups.next().unwrap_or_default();
            (1..=3).contains(&first.len())
                && !first.starts_with('0')
                && digits(first)
                && groups.all(|g| g.len() == 3 && digits(g))
        });
        all && dotted
    }

    /// Columns where every non-empty cell is a number.
    pub fn numeric_columns(&self) -> Vec<usize> {
        (0..self.headers.len())
            .filter(|&c| {
                let comma = self.comma_is_decimal(c);
                let mut any = false;
                let ok = self.rows.iter().all(|r| {
                    let cell = r[c].trim();
                    if is_missing(cell) {
                        return true;
                    }
                    any = true;
                    parse_cell(cell, comma).is_some()
                });
                ok && any
            })
            .collect()
    }
}

/// Ways exports write "no value here".
fn is_missing(cell: &str) -> bool {
    cell.is_empty()
        || cell == "-"
        || ["na", "n/a", "#n/a", "nan", "null"]
            .iter()
            .any(|w| cell.eq_ignore_ascii_case(w))
}

fn parse_cell(cell: &str, decimal_comma: bool) -> Option<f64> {
    if decimal_comma {
        parse_number(&cell.replace('.', "").replace(',', "."))
    } else {
        parse_number(cell)
    }
}

/// Bank exports write the currency as a code: `EUR 12.50` or `12.50 CHF`.
fn without_code(cell: &str) -> &str {
    const CODES: [&str; 12] = [
        "EUR", "USD", "GBP", "CHF", "JPY", "SEK", "NOK", "DKK", "PLN", "CZK", "CAD", "AUD",
    ];
    let space = |c: char| c == ' ' || c == '\u{a0}';
    CODES
        .iter()
        .find_map(|code| {
            cell.strip_prefix(code)
                .and_then(|r| r.strip_prefix(space))
                .or_else(|| cell.strip_suffix(code)?.strip_suffix(space))
        })
        .map_or(cell, str::trim)
}

/// Spreadsheet accounting formats put the currency sign in its own column
/// edge: `$ (1,200)` is a loss and `$ -` is zero.
fn accounting(cell: &str) -> &str {
    let cell = without_code(cell.trim());
    match cell.strip_prefix(['$', '€', '£', '¥']).map(str::trim) {
        Some("-") => "0",
        Some(rest) if rest.starts_with('(') => rest,
        _ => cell,
    }
}

/// Parses numbers like `1234.5`, `1,234.5`, `$99`, `-3%`, `1_000`.
pub fn parse_number(s: &str) -> Option<f64> {
    let trimmed = accounting(s);
    // Accountants write a negative amount in brackets: `(1,200)` is -1200.
    if let Some(inner) = trimmed.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        return parse_number(inner).filter(|v| *v >= 0.0).map(|v| -v);
    }
    // Web pages copy a minus sign, not a hyphen.
    let mut t = trimmed.replace('_', "").replace('\u{2212}', "-");
    for prefix in ['$', '€', '£', '¥'] {
        if let Some(rest) = t.strip_prefix(prefix) {
            t = rest.to_string();
        }
        if let Some(rest) = t.strip_prefix(&format!("-{prefix}")) {
            t = format!("-{rest}");
        }
        t = t.trim().to_string();
    }
    // The sign may also follow the amount, as in `12,50 €`.
    if let Some(rest) = t.strip_suffix(['%', '$', '€', '£', '¥']) {
        t = rest.trim().to_string();
    }
    // Swiss exports group with an apostrophe: `1'234'567.50`.
    let apostrophe = |c| matches!(c, '\'' | '\u{2019}');
    if is_thousands(&t, apostrophe) {
        t.retain(|c| !apostrophe(c));
    }
    if is_thousands(&t, |c| c == ',') {
        t = t.replace(',', "");
    }
    // French and Nordic exports write `12 345`, often with a no-break space.
    let space = |c| matches!(c, ' ' | '\u{a0}' | '\u{202f}');
    if is_thousands(&t, space) && !t.trim_start_matches('-').starts_with('0') {
        t.retain(|c| !space(c));
    }
    t.trim().parse::<f64>().ok().filter(|v| v.abs() <= 1e300)
}

/// True for `1,234` or `-12,345,678.9` style grouping.
fn is_thousands(t: &str, separator: impl Fn(char) -> bool) -> bool {
    let body = t.strip_prefix('-').unwrap_or(t);
    let int = body.split('.').next().unwrap_or("");
    let groups: Vec<&str> = int.split(separator).collect();
    groups.len() > 1
        && !groups[0].is_empty()
        && groups[0].len() <= 3
        && groups[1..].iter().all(|g| g.len() == 3)
        && groups.iter().all(|g| g.chars().all(|c| c.is_ascii_digit()))
}
