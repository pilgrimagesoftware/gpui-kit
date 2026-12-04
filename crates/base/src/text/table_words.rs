//! Where a table cell's text can wrap, for measuring a column's min-content width.

use std::ops::Range;

/// The byte ranges of `line` that a column should keep whole.
///
/// A piece ends at a space, and before any character that is not part of a word
/// ([`is_word_char`]), so a path or URL splits at `/` and `?` while
/// "Short-term" stays one piece. gpui's own line breaker also allows a break
/// after a hyphen; measuring the whole word keeps such a break from being
/// needed.
pub(crate) fn unbreakable_segments(line: &str) -> Vec<Range<usize>> {
    let mut segments = Vec::new();
    let mut start: Option<usize> = None;
    let mut previous = '\0';
    for (ix, ch) in line.char_indices() {
        if ch.is_whitespace() {
            if let Some(segment_start) = start.take() {
                segments.push(segment_start..ix);
            }
        } else {
            let breaks_before = !is_word_char(ch) || previous == ' ';
            if breaks_before && let Some(segment_start) = start.take() {
                segments.push(segment_start..ix);
            }
            start.get_or_insert(ix);
        }
        previous = ch;
    }
    if let Some(segment_start) = start {
        segments.push(segment_start..line.len());
    }
    segments
}

/// Whether `c` belongs to the word around it.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '\u{00C0}'..='\u{00FF}')
        || matches!(c, '\u{0100}'..='\u{017F}')
        || matches!(c, '\u{0180}'..='\u{024F}')
        || matches!(c, '\u{0400}'..='\u{04FF}')
        || matches!(c, '\u{1E00}'..='\u{1EFF}')
        || matches!(c, '\u{0300}'..='\u{036F}')
        || matches!(c, '\u{0980}'..='\u{09FF}')
        || matches!(
            c,
            '-' | '_'
                | '.'
                | '\''
                | '’'
                | '‘'
                | '$'
                | '%'
                | '@'
                | '#'
                | '^'
                | '~'
                | ','
                | '='
                | ':'
                | ';'
        )
        || matches!(c, '!' | ')' | ']' | '}' | '"' | '”' | '»' | '…')
        || matches!(c, '⋯')
        || matches!(c, '\u{202F}' | '\u{00A0}' | '\u{2011}')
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

    /// Characters outside a word start a new piece, so a path
    /// or a URL wraps at its separators.
    #[test]
    fn a_path_or_url_wraps_before_its_separators() {
        assert_eq!(pieces("src/text/node.rs"), ["src", "/text", "/node.rs"]);
        assert_eq!(pieces("foo?b=2"), ["foo", "?b=2"]);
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
}
