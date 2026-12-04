//! Where a table cell's text can wrap, for measuring a column's min-content width.

use std::ops::Range;

use icu_segmenter::LineSegmenter;

/// The byte ranges of `line` that a column should keep whole.
///
/// Pieces are cut at the break opportunities of the segmenter gpui wraps text
/// with, so every script and a path or URL split where the drawn text can.
/// The exceptions are breaks after a hyphen or plus: "Short-term" and "C++" stay
/// whole, so their column is wide enough not to need them.
pub(crate) fn unbreakable_segments(line: &str) -> Vec<Range<usize>> {
    let mut segments = Vec::new();
    let mut start = 0;
    for end in LineSegmenter::new_for_non_complex_scripts(Default::default()).segment_str(line) {
        let piece = &line[start..end];
        if piece.ends_with(['-', '+']) && end < line.len() {
            continue;
        }
        let leading = piece.len() - piece.trim_start().len();
        let trimmed = piece.trim();
        if !trimmed.is_empty() {
            segments.push(start + leading..start + leading + trimmed.len());
        }
        start = end;
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(line: &str) -> Vec<&str> {
        unbreakable_segments(line)
            .into_iter()
            .map(|range| &line[range])
            .collect()
    }

    #[test]
    fn a_line_splits_at_spaces() {
        assert_eq!(pieces("Observability"), ["Observability"]);
        assert_eq!(pieces("Separate finding"), ["Separate", "finding"]);
        assert_eq!(pieces("  padded\tline  "), ["padded", "line"]);
        assert_eq!(pieces(""), Vec::<&str>::new());
    }

    /// A hyphenated word is one piece, however it is spelled.
    #[test]
    fn a_hyphenated_word_is_one_piece() {
        assert_eq!(pieces("Short-term plan"), ["Short-term", "plan"]);
        assert_eq!(pieces("--release"), ["--release"]);
        assert_eq!(pieces("x--y"), ["x--y"]);
        assert_eq!(pieces("a - b"), ["a", "-", "b"]);
    }

    /// A path or a URL wraps at its separators.
    #[test]
    fn a_path_or_url_wraps_before_its_separators() {
        assert_eq!(pieces("src/text/node.rs"), ["src/", "text/", "node.rs"]);
        assert_eq!(pieces("foo?b=2"), ["foo?", "b=2"]);
        assert_eq!(
            pieces("see)"),
            ["see)"],
            "closing punctuation stays with its word"
        );
    }

    #[test]
    fn segments_are_byte_ranges_on_multibyte_text() {
        assert_eq!(pieces("café-crème au lait"), ["café-crème", "au", "lait"]);
    }

    #[test]
    fn words_of_any_script_stay_whole() {
        assert_eq!(pieces("Ελληνικά κείμενο"), ["Ελληνικά", "κείμενο"]);
        // Hangul wraps between syllables, as the drawn text does.
        assert_eq!(pieces("한글"), ["한", "글"]);
        assert_eq!(pieces("שלום עולם"), ["שלום", "עולם"]);
        assert_eq!(pieces("C++ code"), ["C++", "code"]);
    }
}
