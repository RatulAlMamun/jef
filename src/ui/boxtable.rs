//! Bordered tables (the `jef which` dashboard): a header row, a rule, the rows, each cell
//! padded to its column with one space either side. Box-drawing characters for Unicode
//! terminals, `+ - |` otherwise. Widths are measured on the plain text and colour is applied
//! after padding, like [`crate::ui::table`].

use crate::ui::charset::{self, Charset};
use crate::ui::color;
use crate::ui::table::Cell;

/// The characters one border style is drawn with.
struct Glyphs {
    horizontal: &'static str,
    vertical: &'static str,
    top: [&'static str; 3],
    middle: [&'static str; 3],
    bottom: [&'static str; 3],
}

impl Glyphs {
    fn of(charset: Charset) -> Self {
        match charset {
            Charset::Unicode => Glyphs {
                horizontal: "─",
                vertical: "│",
                top: ["┌", "┬", "┐"],
                middle: ["├", "┼", "┤"],
                bottom: ["└", "┴", "┘"],
            },
            Charset::Ascii => Glyphs {
                horizontal: "-",
                vertical: "|",
                top: ["+", "+", "+"],
                middle: ["+", "+", "+"],
                bottom: ["+", "+", "+"],
            },
        }
    }
}

/// A header row and data rows, drawn with borders.
#[derive(Debug, Clone, Default)]
pub struct BoxTable {
    header: Vec<Cell>,
    rows: Vec<Vec<Cell>>,
}

impl BoxTable {
    /// A table with these (plain) headers.
    pub fn new<S: AsRef<str>>(headers: &[S]) -> Self {
        BoxTable {
            header: headers.iter().map(|h| Cell::plain(h.as_ref())).collect(),
            rows: Vec::new(),
        }
    }

    /// Add a row (missing cells are empty).
    pub fn push(&mut self, row: Vec<Cell>) {
        self.rows.push(row);
    }

    /// The table in the charset and colour setting of this run.
    pub fn render(&self) -> String {
        self.render_with(color::enabled(), charset::current())
    }

    /// The table with colour and charset given explicitly, one line per row.
    pub fn render_with(&self, color: bool, charset: Charset) -> String {
        let glyphs = Glyphs::of(charset);
        let widths = self.widths();
        let mut out = String::new();
        out.push_str(&rule(&glyphs, &glyphs.top, &widths));
        out.push_str(&row_line(&glyphs, &self.header, &widths, color));
        out.push_str(&rule(&glyphs, &glyphs.middle, &widths));
        for row in &self.rows {
            out.push_str(&row_line(&glyphs, row, &widths, color));
        }
        out.push_str(&rule(&glyphs, &glyphs.bottom, &widths));
        out
    }

    fn widths(&self) -> Vec<usize> {
        let columns = self.header.len();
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

/// A horizontal line: `left`, `middle` and `right` are the corner or junction characters.
fn rule(glyphs: &Glyphs, corners: &[&str; 3], widths: &[usize]) -> String {
    let [left, junction, right] = corners;
    let segments: Vec<String> = widths
        .iter()
        .map(|w| glyphs.horizontal.repeat(w + 2))
        .collect();
    format!("{left}{}{right}\n", segments.join(junction))
}

fn row_line(glyphs: &Glyphs, row: &[Cell], widths: &[usize], color: bool) -> String {
    let mut line = String::from(glyphs.vertical);
    for (i, width) in widths.iter().enumerate() {
        let (text, cell_width) = match row.get(i) {
            Some(cell) => (cell.render(color), cell.width()),
            None => (String::new(), 0),
        };
        line.push(' ');
        line.push_str(&text);
        line.push_str(&" ".repeat(width - cell_width + 1));
        line.push_str(glyphs.vertical);
    }
    line.push('\n');
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::color::{GREEN, YELLOW};

    fn sample() -> BoxTable {
        let mut t = BoxTable::new(&["PROJECT", "STATUS"]);
        t.push(vec!["api".into(), Cell::styled("Clean", GREEN)]);
        t.push(vec![
            "web-frontend".into(),
            Cell::styled("Modified", YELLOW),
        ]);
        t
    }

    #[test]
    fn ascii_form() {
        assert_eq!(
            sample().render_with(false, Charset::Ascii),
            "+--------------+----------+\n\
             | PROJECT      | STATUS   |\n\
             +--------------+----------+\n\
             | api          | Clean    |\n\
             | web-frontend | Modified |\n\
             +--------------+----------+\n"
        );
    }

    #[test]
    fn unicode_form() {
        assert_eq!(
            sample().render_with(false, Charset::Unicode),
            "┌──────────────┬──────────┐\n\
             │ PROJECT      │ STATUS   │\n\
             ├──────────────┼──────────┤\n\
             │ api          │ Clean    │\n\
             │ web-frontend │ Modified │\n\
             └──────────────┴──────────┘\n"
        );
    }

    #[test]
    fn colour_is_applied_after_padding() {
        let coloured = sample().render_with(true, Charset::Ascii);
        assert!(coloured.contains("| api          | \x1b[32mClean\x1b[0m    |"));
    }

    #[test]
    fn widths_count_characters_and_short_rows_are_padded() {
        let mut t = BoxTable::new(&["A", "B"]);
        t.push(vec!["äöü".into()]);
        assert_eq!(
            t.render_with(false, Charset::Ascii),
            "+-----+---+\n| A   | B |\n+-----+---+\n| äöü |   |\n+-----+---+\n"
        );
    }
}
