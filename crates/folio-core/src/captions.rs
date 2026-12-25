//! What the caption of a figure or of a table looks like.

const LABELS: [&str; 6] = ["Figure", "Fig.", "Figura", "FIGURE", "FIG.", "FIGURA"];

const TABLE_LABELS: [&str; 4] = ["Table", "Tabela", "TABLE", "TABELA"];

/// Whether `text` opens as the caption of a figure does: the label, a number,
/// then punctuation, nothing or a capital.
pub fn is_caption(text: &str) -> bool {
    is_labelled(text, &LABELS)
}

/// [`is_caption`] for the caption of a table.
pub fn is_table_caption(text: &str) -> bool {
    is_labelled(text, &TABLE_LABELS)
}

fn is_labelled(text: &str, labels: &[&str]) -> bool {
    let rest = labels.iter().find_map(|label| text.strip_prefix(label));
    rest.and_then(after_number).is_some_and(ends_a_number)
}

/// What follows the number (`3`, `5.1`, `2-4`) that `text` opens with.
fn after_number(text: &str) -> Option<&str> {
    let digits = |c: char| c.is_ascii_digit();
    let mut rest = text
        .trim_start()
        .strip_prefix(digits)?
        .trim_start_matches(digits);
    while let Some(next) = rest
        .strip_prefix(['.', '-', '–'])
        .and_then(|r| r.strip_prefix(digits))
    {
        rest = next.trim_start_matches(digits);
    }
    Some(rest)
}

fn ends_a_number(rest: &str) -> bool {
    let after = rest.trim_start();
    let spaced = after.len() < rest.len();
    let capital = after.starts_with(char::is_uppercase);
    after.is_empty() || after.starts_with(['.', ':']) || spaced && capital
}
