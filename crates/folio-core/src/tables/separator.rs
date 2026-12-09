//! The field separator of a table (spec 12, "Separador").

/// The character that ends a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum TableSeparator {
    Comma,
    Semicolon,
    Tab,
    Pipe,
}

/// The separator of the table whose first characters are `text`. `tsv`
/// fixes it as tab.
pub fn detect(text: &str, tsv: bool) -> TableSeparator {
    if tsv {
        return TableSeparator::Tab;
    }
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty())
        .take(SAMPLE_LINES)
        .collect();
    let mut best = (TableSeparator::Comma, 0);
    for candidate in CANDIDATES {
        let agreeing = agreeing_lines(&lines, candidate.character());
        if agreeing > best.1 {
            best = (candidate, agreeing);
        }
    }
    best.0
}

/// How many lines are looked at.
const SAMPLE_LINES: usize = 100;

/// In order of preference when they tie.
const CANDIDATES: [TableSeparator; 4] = [
    TableSeparator::Comma,
    TableSeparator::Semicolon,
    TableSeparator::Tab,
    TableSeparator::Pipe,
];

impl TableSeparator {
    /// The character it stands for.
    pub fn character(self) -> char {
        match self {
            Self::Comma => ',',
            Self::Semicolon => ';',
            Self::Tab => '\t',
            Self::Pipe => '|',
        }
    }
}

/// The fields of `line`, not counting separators inside double quotes.
fn field_count(line: &str, separator: char) -> usize {
    let mut quoted = false;
    let mut fields = 1;
    for character in line.chars() {
        quoted ^= character == '"';
        fields += usize::from(!quoted && character == separator);
    }
    fields
}

/// How many lines have the most common field count above one.
fn agreeing_lines(lines: &[&str], separator: char) -> usize {
    let mut counts = std::collections::HashMap::new();
    for line in lines {
        let fields = field_count(line, separator);
        if fields > 1 {
            *counts.entry(fields).or_insert(0) += 1;
        }
    }
    counts.into_values().max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_comma() {
        assert_eq!(detect("a,b,c\n1,2,3\n", false), TableSeparator::Comma);
    }

    #[test]
    fn detects_semicolon() {
        assert_eq!(detect("a;b;c\n1;2;3\n", false), TableSeparator::Semicolon);
    }

    #[test]
    fn detects_tab_in_csv() {
        assert_eq!(detect("a\tb\n1\t2\n", false), TableSeparator::Tab);
    }

    #[test]
    fn detects_pipe() {
        assert_eq!(detect("a|b|c\n1|2|3\n", false), TableSeparator::Pipe);
    }

    #[test]
    fn tie_between_separators_prefers_comma() {
        assert_eq!(detect("a,b;c\n1,2;3\n", false), TableSeparator::Comma);
    }

    #[test]
    fn separator_with_most_lines_agreeing_wins() {
        let text = "a;b,c,d\n1;2\n3;4\n5;6,7\n";

        assert_eq!(detect(text, false), TableSeparator::Semicolon);
    }

    #[test]
    fn no_separator_gives_single_column_with_comma() {
        assert_eq!(detect("one\ntwo\n", false), TableSeparator::Comma);
    }

    #[test]
    fn empty_file_has_comma() {
        assert_eq!(detect("", false), TableSeparator::Comma);
    }

    #[test]
    fn tsv_extension_forces_tab_even_if_commas_are_more_common() {
        assert_eq!(detect("a,b,c\n1,2,3\n", true), TableSeparator::Tab);
    }

    #[test]
    fn separator_inside_quotes_is_not_counted() {
        let text = "\"a,b,c\";x\n\"1,2,3\";y\n";

        assert_eq!(detect(text, false), TableSeparator::Semicolon);
    }
}
