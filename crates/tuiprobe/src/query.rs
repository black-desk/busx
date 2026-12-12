// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: MIT

use std::ops::Range;

use alacritty_terminal::term::cell::Flags;
use regex::Regex;

use crate::Screen;

/// A terminal attribute required (or excluded) by a text query.
/// Other attributes and colors do not affect the match.
#[derive(Clone, Copy, Debug)]
pub enum Style {
    Inverse,
    Bold,
    Italic,
    Underline,
    Dim,
    Strikeout,
}

impl Style {
    fn matches(self, flags: Flags) -> bool {
        let flag = match self {
            Self::Inverse => Flags::INVERSE,
            Self::Bold => Flags::BOLD,
            Self::Italic => Flags::ITALIC,
            Self::Underline => Flags::ALL_UNDERLINES,
            Self::Dim => Flags::DIM,
            Self::Strikeout => Flags::STRIKEOUT,
        };
        flags.intersects(flag)
    }
}

/// Non-overlapping text matches in a captured visible screen.
///
/// Queries omit wide-character spacer cells, preserve combining characters,
/// trim trailing spaces per row, and separate rows with newlines. Empty
/// matches are ignored. Styles apply to every matched cell, including spaces;
/// row separators have no style. Queries never search terminal scrollback or
/// the history of ANSI output. A query captures the screen when constructed;
/// construct it inside `wait_for_screen` when polling for new output.
pub struct TextMatches {
    text: String,
    cells: Vec<(Range<usize>, Flags)>,
    pattern: Regex,
    styles: Vec<(Style, bool)>,
}

impl TextMatches {
    pub(crate) fn new(screen: &Screen, pattern: Regex) -> Self {
        let mut text = String::new();
        let mut cells = Vec::new();
        for row in 0..screen.rows() {
            let end = (0..screen.cols())
                .rfind(|&col| {
                    let cell = screen.cell(row, col);
                    cell.c != ' ' || cell.zerowidth().is_some_and(|chars| !chars.is_empty())
                })
                .map_or(0, |col| col + 1);
            for col in 0..end {
                let cell = screen.cell(row, col);
                if cell
                    .flags
                    .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                {
                    continue;
                }
                let start = text.len();
                text.push(cell.c);
                if let Some(chars) = cell.zerowidth() {
                    text.extend(chars);
                }
                cells.push((start..text.len(), cell.flags));
            }
            if row + 1 < screen.rows() {
                text.push('\n');
            }
        }
        Self {
            text,
            cells,
            pattern,
            styles: Vec::new(),
        }
    }

    /// Require this attribute on every matched cell. Repeated calls require
    /// all specified attributes; unspecified attributes remain unconstrained.
    pub fn with_style(mut self, style: Style) -> Self {
        self.styles.push((style, true));
        self
    }

    /// Require this attribute to be absent from every matched cell.
    pub fn without_style(mut self, style: Style) -> Self {
        self.styles.push((style, false));
        self
    }

    /// Count non-empty matches satisfying all style conditions.
    pub fn count(&self) -> usize {
        self.pattern
            .find_iter(&self.text)
            .filter(|matched| {
                if matched.is_empty() {
                    return false;
                }
                let mut has_cell = false;
                for (range, flags) in &self.cells {
                    if range.start < matched.end() && range.end > matched.start() {
                        has_cell = true;
                        if !self
                            .styles
                            .iter()
                            .all(|&(style, required)| style.matches(*flags) == required)
                        {
                            return false;
                        }
                    }
                }
                has_cell
            })
            .count()
    }

    /// Assert an exact count, reporting the pattern, style conditions,
    /// unfiltered count, and captured screen on failure.
    #[track_caller]
    pub fn assert_count(&self, expected: usize) {
        let actual = self.count();
        if actual == expected {
            return;
        }
        let candidates: Vec<_> = self
            .pattern
            .find_iter(&self.text)
            .filter(|matched| !matched.is_empty())
            .map(|matched| {
                self.cells
                    .iter()
                    .filter(|(range, _)| range.start < matched.end() && range.end > matched.start())
                    .map(|(range, flags)| format!("{:?}: {flags:?}", &self.text[range.clone()]))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect();
        panic!(
            "expected {expected} matches, found {actual}: pattern {:?}, styles {:?}; \
             {} text matches before style filtering\nCandidate cell attributes: {candidates:#?}\n{}",
            self.pattern.as_str(),
            self.styles,
            candidates.len(),
            self.text,
        );
    }
}
