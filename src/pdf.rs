//! The approved report as a PDF (K1, K2), in the patient page's design: a
//! short letter from the clinic. Made on request from the [`Letter`] and
//! never stored. Built-in Helvetica keeps it free of embedded fonts; the
//! text is the letter's, word for word.

use printpdf::{
    BuiltinFont, Color, Line, LinePoint, Mm, Op, PaintMode, PdfDocument, PdfFontHandle, PdfPage, PdfSaveOptions, Point,
    Pt, Rect, Rgb, TextItem,
};

use crate::letter::Letter;

const PAGE: (f32, f32) = (210.0, 297.0);
const MARGIN: f32 = 18.0;
const BOTTOM: f32 = 22.0;
/// The columns' left edges and widths, in mm: test, value, range, meaning.
const COLUMNS: [(f32, f32); 4] = [(18.0, 38.0), (58.0, 28.0), (88.0, 32.0), (122.0, 70.0)];

/// The letter as PDF bytes.
pub fn render(letter: &Letter) -> Vec<u8> {
    let mut pen = Pen::new();
    // The demo note, then the clinic's name across the top above a teal rule.
    pen.fill(MARGIN, pen.y - 8.0, PAGE.0 - MARGIN, pen.y, AMBER);
    pen.text(
        "Made-up demo: not a real patient",
        MARGIN + 3.0,
        pen.y - 5.5,
        9.0,
        true,
        INK,
    );
    pen.y -= 15.0;
    pen.text(&letter.clinic, MARGIN, pen.y, 13.0, true, INK);
    let label = "LAB RESULTS";
    pen.text(label, PAGE.0 - MARGIN - width(label, 8.0), pen.y, 8.0, false, MUTED);
    pen.y -= 4.0;
    pen.rule(TEAL, 1.2);
    pen.y -= 11.0;
    pen.text("Your lab report", MARGIN, pen.y, 18.0, true, INK);
    pen.y -= 7.5;
    let who = format!("{} · {} · {}", letter.patient, letter.report, letter.clinic);
    pen.paragraph(&who, MARGIN, PAGE.0 - 2.0 * MARGIN, 10.0, false, INK);
    pen.paragraph(&letter.made, MARGIN, PAGE.0 - 2.0 * MARGIN, 9.0, false, MUTED);
    pen.y -= 4.0;
    header(&mut pen);
    // A later page says whose report it carries on.
    let continued = format!("{} · {}, continued", letter.patient, letter.report);
    for row in &letter.rows {
        let cells = [
            wrap(&row.test, COLUMNS[0].1, 9.5),
            wrap(&row.value, COLUMNS[1].1, 9.5),
            wrap(&row.range, COLUMNS[2].1, 9.5),
            wrap(&row.explanation, COLUMNS[3].1, 9.5),
        ];
        let lines = cells.iter().map(Vec::len).max().unwrap_or(1).max(2);
        let height = lines as f32 * 4.6 + 3.5;
        if pen.y - height < BOTTOM {
            pen.next_page(&continued);
            header(&mut pen);
        }
        let top = pen.y - 4.0;
        for (column, lines) in cells.iter().enumerate() {
            let bold = column == 0 || (column == 1 && row.outside);
            for (n, line) in lines.iter().enumerate() {
                pen.text(line, COLUMNS[column].0, top - n as f32 * 4.6, 9.5, bold, INK);
            }
        }
        let flag_y = top - cells[2].len() as f32 * 4.6;
        pen.text(
            row.flag,
            COLUMNS[2].0,
            flag_y,
            8.0,
            row.outside,
            if row.outside { WARN } else { MUTED },
        );
        pen.y -= height;
        pen.rule(RULE, 0.4);
    }
    pen.y -= 6.0;
    if pen.y < BOTTOM + 10.0 {
        pen.next_page(&continued);
    }
    let close = format!(
        "Questions? Contact {}. This report explains your results; it doesn't diagnose anything.",
        letter.clinic
    );
    pen.paragraph(&close, MARGIN, PAGE.0 - 2.0 * MARGIN, 9.0, false, MUTED);
    pen.finish()
}

/// The table's headings, as on a printed lab report.
fn header(pen: &mut Pen) {
    for (heading, (x, _)) in ["TEST", "YOUR VALUE", "THE LAB'S RANGE", "WHAT IT MEANS"]
        .iter()
        .zip(COLUMNS)
    {
        pen.text(heading, x, pen.y, 7.5, false, MUTED);
    }
    pen.y -= 2.5;
    pen.rule(RULE, 0.6);
}

const INK: (f32, f32, f32) = (0.15, 0.14, 0.12);
const MUTED: (f32, f32, f32) = (0.42, 0.40, 0.36);
const TEAL: (f32, f32, f32) = (0.06, 0.35, 0.36);
const AMBER: (f32, f32, f32) = (0.98, 0.94, 0.85);
const WARN: (f32, f32, f32) = (0.36, 0.22, 0.0);
const RULE: (f32, f32, f32) = (0.89, 0.87, 0.84);

/// Where the next line goes, on which page.
struct Pen {
    /// The finished pages.
    pages: Vec<PdfPage>,
    /// What is drawn on the page being written.
    ops: Vec<Op>,
    /// From the bottom of the page, in mm.
    y: f32,
}

impl Pen {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            ops: Vec::new(),
            y: PAGE.1 - MARGIN,
        }
    }

    /// Ends the page and starts a new one, headed by `heading`.
    fn next_page(&mut self, heading: &str) {
        self.end_page();
        self.y = PAGE.1 - MARGIN;
        self.text(heading, MARGIN, self.y, 8.0, false, MUTED);
        self.y -= 8.0;
    }

    fn end_page(&mut self) {
        let ops = std::mem::take(&mut self.ops);
        self.pages.push(PdfPage::new(Mm(PAGE.0), Mm(PAGE.1), ops));
    }

    /// The document's bytes. The built-in fonts can't fail to save, and the
    /// text is already in their encoding, so there are no warnings to act on.
    fn finish(mut self) -> Vec<u8> {
        self.end_page();
        let mut doc = PdfDocument::new("Your lab report");
        doc.with_pages(self.pages);
        doc.save(&PdfSaveOptions::default(), &mut Vec::new())
    }

    fn text(&mut self, text: &str, x: f32, y: f32, size: f32, bold: bool, color: (f32, f32, f32)) {
        let font = if bold {
            BuiltinFont::HelveticaBold
        } else {
            BuiltinFont::Helvetica
        };
        self.ops.extend([
            Op::StartTextSection,
            Op::SetFillColor { col: rgb(color) },
            Op::SetFont {
                font: PdfFontHandle::Builtin(font),
                size: Pt(size),
            },
            Op::SetTextCursor {
                pos: Point::new(Mm(x), Mm(y)),
            },
            Op::ShowText {
                items: vec![TextItem::Text(printable(text))],
            },
            Op::EndTextSection,
        ]);
    }

    /// `text` wrapped to `width`, from the pen down.
    fn paragraph(&mut self, text: &str, x: f32, width: f32, size: f32, bold: bool, color: (f32, f32, f32)) {
        for line in wrap(text, width, size) {
            self.text(&line, x, self.y, size, bold, color);
            self.y -= size * 0.5;
        }
        self.y -= 1.5;
    }

    fn rule(&mut self, color: (f32, f32, f32), thickness: f32) {
        let point = |x: f32| LinePoint {
            p: Point::new(Mm(x), Mm(self.y)),
            bezier: false,
        };
        let line = Line {
            points: vec![point(MARGIN), point(PAGE.0 - MARGIN)],
            is_closed: false,
        };
        self.ops.extend([
            Op::SetOutlineColor { col: rgb(color) },
            Op::SetOutlineThickness { pt: Pt(thickness) },
            Op::DrawLine { line },
        ]);
    }

    fn fill(&mut self, left: f32, bottom: f32, right: f32, top: f32, color: (f32, f32, f32)) {
        let mut rectangle = Rect::from_xywh(
            Mm(left).into(),
            Mm(bottom).into(),
            Mm(right - left).into(),
            Mm(top - bottom).into(),
        );
        rectangle.mode = Some(PaintMode::Fill);
        self.ops
            .extend([Op::SetFillColor { col: rgb(color) }, Op::DrawRectangle { rectangle }]);
    }
}

fn rgb((r, g, b): (f32, f32, f32)) -> Color {
    Color::Rgb(Rgb::new(r, g, b, None))
}

/// `text` as the built-in font can draw it. It speaks WinAnsi only, and
/// printpdf would write any character outside it as "?", which would change
/// the approved text (K2); so a missing character becomes its nearest
/// equivalent first, and only then a visible "?", never nothing.
fn printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if (0x20..=0xFF).any(|code| printpdf::win_ansi_char(code) == c) {
            out.push(c);
            continue;
        }
        out.push_str(match c {
            'μ' => "µ",
            '≤' => "<=",
            '≥' => ">=",
            '−' | '‐' | '‑' | '‒' => "-",
            c if c.is_whitespace() => " ",
            _ => "?",
        });
    }
    out
}

/// About how wide `text` is in Helvetica at `size` points, in mm.
fn width(text: &str, size: f32) -> f32 {
    let em: f32 = text
        .chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | '.' | ',' | '\'' | '|' | '!' | ':' | ';' | ' ' => 0.28,
            'f' | 't' | 'r' | '(' | ')' | '-' => 0.36,
            'm' | 'w' | 'M' | 'W' => 0.85,
            c if c.is_ascii_uppercase() => 0.68,
            c if c.is_ascii_digit() => 0.56,
            _ => 0.53,
        })
        .sum();
    em * size * 0.3528
}

/// `text` broken into lines no wider than `max` mm, at word boundaries
/// where it can be.
fn wrap(text: &str, max: f32, size: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if width(&candidate, size) <= max {
            line = candidate;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        // A word too wide for the column on its own is broken where it must
        // be, so it never runs into the next column.
        for c in word.chars() {
            line.push(c);
            if width(&line, size) > max && line.chars().count() > 1 {
                line.pop();
                lines.push(std::mem::replace(&mut line, c.to_string()));
            }
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{COLUMNS, width, wrap};

    #[test]
    fn k2_a_word_wider_than_its_column_is_broken_to_fit_and_keeps_every_letter() {
        let word = "Thyroperoxidase-antibodies(TPOAb)";

        let lines = wrap(word, COLUMNS[0].1, 9.5);

        assert!(lines.len() > 1, "{lines:?}");
        assert!(lines.iter().all(|line| width(line, 9.5) <= COLUMNS[0].1), "{lines:?}");
        assert_eq!(lines.concat(), word);
    }
}
