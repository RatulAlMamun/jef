//! Borderless aligned tables (the `jef status` / `jef which` layout): columns separated by two
//! spaces, widths measured on the plain text, colour applied after padding, no trailing spaces.

use crate::ui::color::{self, Style};

/// A run of text in one style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

/// One table cell: one or more styled spans.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cell {
    spans: Vec<Span>,
}

impl Cell {
    /// Unstyled text.
    pub fn plain(text: impl Into<String>) -> Self {
        Cell::styled(text, Style::new())
    }

    /// Text in one style.
    pub fn styled(text: impl Into<String>, style: Style) -> Self {
        Cell {
            spans: vec![Span {
                text: text.into(),
                style,
            }],
        }
    }

    /// Several differently styled pieces, e.g. "1 conflicted" red then ", 2 changed" yellow.
    pub fn spans(parts: impl IntoIterator<Item = (String, Style)>) -> Self {
        Cell {
            spans: parts
                .into_iter()
                .map(|(text, style)| Span { text, style })
                .collect(),
        }
    }

    /// The text without styles.
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    /// The display width (characters of the plain text).
    pub fn width(&self) -> usize {
        self.spans.iter().map(|s| s.text.chars().count()).sum()
    }

    pub(crate) fn render(&self, color: bool) -> String {
        self.spans
            .iter()
            .map(|s| color::paint_if(color, s.style, &s.text))
            .collect()
    }
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        Cell::plain(text)
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        Cell::plain(text)
    }
}

/// A header row and data rows.
#[derive(Debug, Clone, Default)]
pub struct Table {
    header: Vec<Cell>,
    rows: Vec<Vec<Cell>>,
}

impl Table {
    /// A table with these (plain) headers.
    pub fn new<S: AsRef<str>>(headers: &[S]) -> Self {
        Table {
            header: headers.iter().map(|h| Cell::plain(h.as_ref())).collect(),
            rows: Vec::new(),
        }
    }

    /// Add a row (missing cells are empty).
    pub fn push(&mut self, row: Vec<Cell>) {
        self.rows.push(row);
    }

    /// The number of data rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// True without data rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The table, one line per row, coloured when colour is on.
    pub fn render(&self) -> String {
        self.render_with(color::enabled())
    }

    /// The table with colour explicitly on or off.
    pub fn render_with(&self, color: bool) -> String {
        let widths = self.widths();
        std::iter::once(&self.header)
            .chain(&self.rows)
            .map(|row| render_row(row, &widths, color) + "\n")
            .collect()
    }

    fn widths(&self) -> Vec<usize> {
        let columns = std::iter::once(&self.header)
            .chain(&self.rows)
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        (0..columns)
            .map(|c| {
                std::iter::once(&self.header)
                    .chain(&self.rows)
                    .filter_map(|row| row.get(c))
                    .map(Cell::width)
                    .max()
                    .unwrap_or(0)
            })
            .collect()
    }
}

/// One line: each cell padded to its column width plus two spaces, nothing after the last
/// non-empty cell.
fn render_row(row: &[Cell], widths: &[usize], color: bool) -> String {
    let last = row.iter().rposition(|c| c.width() > 0);
    let Some(last) = last else {
        return String::new();
    };
    let mut line = String::new();
    for (i, cell) in row.iter().enumerate().take(last + 1) {
        line.push_str(&cell.render(color));
        if i < last {
            line.push_str(&" ".repeat(widths[i] - cell.width() + 2));
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::color::{GREEN, RED, YELLOW};

    fn sample() -> Table {
        let mut t = Table::new(&["Repository", "Branch", "State"]);
        t.push(vec!["alpha".into(), Cell::styled("main", GREEN), "".into()]);
        t.push(vec![
            "a-much-longer-name".into(),
            Cell::styled("feature/x", GREEN),
            Cell::spans([
                ("1 conflicted".to_string(), RED),
                (", 2 changed".to_string(), YELLOW),
            ]),
        ]);
        t
    }

    #[test]
    fn plain_alignment() {
        assert_eq!(
            sample().render_with(false),
            "Repository          Branch     State\n\
             alpha               main\n\
             a-much-longer-name  feature/x  1 conflicted, 2 changed\n"
        );
    }

    #[test]
    fn colour_does_not_change_alignment() {
        let coloured = sample().render_with(true);
        let stripped = strip_ansi(&coloured);
        assert_eq!(stripped, sample().render_with(false));
        assert!(coloured.contains("\x1b[32mmain\x1b[0m"));
        assert!(coloured.contains("\x1b[31m1 conflicted\x1b[0m\x1b[33m, 2 changed\x1b[0m"));
    }

    #[test]
    fn widths_count_characters() {
        let mut t = Table::new(&["A", "B"]);
        t.push(vec!["äöü".into(), "x".into()]);
        assert_eq!(t.render_with(false), "A    B\näöü  x\n");
        assert_eq!(t.len(), 1);
        assert_eq!(
            Cell::spans([("a".into(), GREEN), ("b".into(), RED)]).text(),
            "ab"
        );
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c in chars.by_ref() {
                    if c == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}
