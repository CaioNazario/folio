//! The language of a book, told by the common words of its prose.

use std::collections::HashSet;

use crate::model::{Block, Inline};

/// The most common words of each language, leaving out those two of them
/// share (de, a, la, que...), which tell nothing.
const COMMON_WORDS: [(&str, &str); 6] = [
    (
        "pt",
        "não é um uma em com na ao são também você isso pelo pela seu mas",
    ),
    (
        "en",
        "the and of is to that with for this are not you it be",
    ),
    (
        "es",
        "el y los las pero muy más hay sus también cuando fue puede",
    ),
    (
        "fr",
        "le les est et une dans pour pas avec sont cette vous au ce du",
    ),
    (
        "de",
        "der und ist nicht ein eine mit von zu auf den dem sich auch wird",
    ),
    (
        "it",
        "il che non sono della di gli nel è anche questo delle alla più",
    ),
];

/// Fewer common words than this say nothing about a text.
const MIN_HITS: usize = 4;

/// Under this share of common words, the text is in a language not listed,
/// which a long book would otherwise pass for one of them by sheer size.
const MIN_PERCENT: usize = 7;

/// The BCP 47 tag of the language the prose is written in, or `und`.
pub fn language_of(blocks: &[Block]) -> &'static str {
    let mut prose = String::new();
    add_blocks(blocks, &mut prose);
    let prose = prose.to_lowercase();
    let split = prose.split(|c: char| !c.is_alphabetic());
    let words: Vec<&str> = split.filter(|word| !word.is_empty()).collect();
    predominant(&words)
}

/// The language with the most hits, when it has enough of them, they are
/// a large enough share of the words and no other has as many.
fn predominant(words: &[&str]) -> &'static str {
    let mut scores = COMMON_WORDS.map(|(tag, common)| (hits(words, common), tag));
    scores.sort_unstable_by(|a, b| b.cmp(a));
    let [(best, tag), (second, _), ..] = scores;
    let rare = best * 100 < words.len() * MIN_PERCENT;
    if best < MIN_HITS || rare || best == second {
        return "und";
    }
    tag
}

fn hits(words: &[&str], common: &str) -> usize {
    let common: HashSet<&str> = common.split(' ').collect();
    words.iter().filter(|word| common.contains(*word)).count()
}

fn add_blocks(blocks: &[Block], prose: &mut String) {
    for block in blocks {
        add_block(block, prose);
    }
}

fn add_block(block: &Block, prose: &mut String) {
    match block {
        Block::Heading { content, .. } | Block::Paragraph(content) => add_inlines(content, prose),
        Block::List { items, .. } => items.iter().for_each(|item| add_blocks(item, prose)),
        Block::Quote(blocks) => add_blocks(blocks, prose),
        Block::Table { rows } => rows.iter().flatten().for_each(|c| add_inlines(c, prose)),
        Block::Code { .. } | Block::Image { .. } | Block::Separator | Block::PageBreak => {}
    }
}

fn add_inlines(content: &[Inline], prose: &mut String) {
    for inline in content {
        add_inline(inline, prose);
    }
    prose.push(' ');
}

fn add_inline(inline: &Inline, prose: &mut String) {
    match inline {
        Inline::Text(text) => prose.push_str(text),
        Inline::Code(_) => prose.push(' '),
        Inline::Bold(content) | Inline::Italic(content) => add_words(content, prose),
        Inline::Link { content, .. } => add_words(content, prose),
        Inline::LineBreak => prose.push(' '),
    }
}

/// The text of an inline container, which does not end a word.
fn add_words(content: &[Inline], prose: &mut String) {
    for inline in content {
        add_inline(inline, prose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    const SAMPLES: [(&str, &str); 6] = [
        (
            "pt",
            "Você não sabe, mas é um livro com uma história em que os heróis também são maus.",
        ),
        (
            "en",
            "The book of the house is not for you, and this is what it says to them.",
        ),
        (
            "es",
            "El libro y los cuentos son muy buenos, pero hay más en las otras páginas.",
        ),
        (
            "fr",
            "Le livre est dans la maison et les enfants sont avec une amie pour ce soir.",
        ),
        (
            "de",
            "Der Hund ist nicht mit dem Kind, und ein Mann geht auch von hier zu uns.",
        ),
        (
            "it",
            "Il libro che non è della casa sono anche gli altri nel giardino di Marco.",
        ),
    ];

    #[test]
    fn language_of_prose_is_told_by_its_common_words() {
        for (language, prose) in SAMPLES {
            assert_eq!(language_of(&[para(prose)]), language, "{prose}");
        }
    }

    #[test]
    fn language_tells_portuguese_from_spanish() {
        let portuguese = "A casa de Ana é a que fica na rua com um jardim de flores, não a de lá.";
        let spanish = "La casa de Ana es la que está en los campos y las flores de el lago.";

        assert_eq!(language_of(&[para(portuguese)]), "pt");
        assert_eq!(language_of(&[para(spanish)]), "es");
    }

    #[test]
    fn language_of_short_text_is_undetermined() {
        let tie = "the and of to with le les est et une";

        assert_eq!(language_of(&[para("The end of it")]), "und");
        assert_eq!(language_of(&[para(tie)]), "und");
    }

    #[test]
    fn language_ignores_code() {
        let english = "the and of to with that";
        let code = Block::Code {
            language: None,
            text: english.to_string(),
        };
        let inline = Block::Paragraph(vec![Inline::Code(english.to_string())]);
        let quoted = Block::Quote(vec![code, inline]);

        assert_eq!(language_of(&[quoted]), "und");
    }

    const DUTCH: &str = "Het huis aan de rand van het dorp is al jaren leeg, maar niemand \
        weet of de eigenaar nog terugkomt. De tuin is verwilderd en het hek hangt scheef, \
        zodat kinderen er vaak naar binnen kruipen om te spelen. Volgens de buurvrouw is \
        er vroeger een bakker geweest die elke ochtend vers brood verkocht aan voorbijgangers. \
        Of dat werkelijk waar is, kan niemand meer zeggen, want de oude registers zijn bij \
        een brand verloren gegaan. Sindsdien vertelt iedereen zijn eigen verhaal over het \
        huis, en elk verhaal klinkt weer een beetje anders dan het vorige.";

    #[test]
    fn language_it_does_not_know_is_undetermined() {
        assert_eq!(language_of(&[para(DUTCH)]), "und");
    }
}
