//! Keywords as DOCX, XLSX, PDF and RTF store them: one text, separated by
//! commas or semicolons.

/// The most keywords kept of a document: far past what a person writes, while
/// a text of separators alone would yield tens of millions.
const MAX_KEYWORDS: usize = 1000;

/// The first [`MAX_KEYWORDS`] keywords in `text`, trimmed, without empty ones.
pub fn split_keywords(text: Option<String>) -> Vec<String> {
    let text = text.unwrap_or_default();
    let words = text.split([',', ';']).map(str::trim);
    words
        .filter(|word| !word.is_empty())
        .take(MAX_KEYWORDS)
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::read_rtf_metadata;

    #[test]
    fn only_the_first_thousand_keywords_are_kept() {
        let words: Vec<String> = (1..=1001).map(|n| format!("k{n}")).collect();
        let text = words.join(", ,");
        let rtf = format!(r"{{\rtf1{{\info{{\keywords {text}}}}}x}}");

        let from_text = split_keywords(Some(text.clone()));
        let from_rtf = read_rtf_metadata(rtf.as_bytes()).unwrap().keywords;

        assert_eq!([from_text.len(), from_rtf.len()], [1000, 1000]);
        assert_eq!([from_text, from_rtf], [&words[..1000], &words[..1000]]);
    }
}
