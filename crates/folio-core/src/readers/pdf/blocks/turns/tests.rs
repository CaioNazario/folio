use crate::model::{Block, Inline};
use crate::readers::pdf::test_pdf::{Text, Writer, content, pdf, text};
use crate::readers::pdf::{read_pdf, read_pdf_book};

const BOTTOM: f64 = 80.0;
const TOP: f64 = 700.0;
/// Where the text of an item at 72 points starts, after its bullet.
const ITEM_TEXT: f64 = 79.5;
/// A line that fills the width of the text.
const FULL: &str = "Aos dez dias do mes de marco reuniram-se os socios na sede da";

fn blocks_of(bytes: &[u8]) -> Vec<Block> {
    let book = read_pdf_book(bytes, None, &mut |_, _| true).unwrap();
    book.model.blocks
}

fn book(pages: &[Vec<Text>]) -> Vec<Block> {
    blocks_of(&pdf(pages))
}

fn para(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.to_string())])
}

fn code_of(text: &str) -> Block {
    Block::Code {
        language: None,
        text: text.to_string(),
    }
}

fn list(items: Vec<Block>) -> Block {
    Block::List {
        ordered: false,
        items: items.into_iter().map(|item| vec![item]).collect(),
    }
}

/// A PDF of pages with these `contents`, which may draw the image `/Im1`.
fn with_image(contents: &[Vec<u8>]) -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 \
        /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(contents, &resources, "<< >>");
    writer.finish()
}

#[test]
fn book_joins_a_sentence_across_a_page_turn() {
    let pages = [
        vec![text("A frase segue para", 72.0, BOTTOM)],
        vec![text("a pagina seguinte.", 72.0, TOP)],
    ];

    let expected = [
        Block::PageBreak,
        para("A frase segue para a pagina seguinte."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_keeps_paragraphs_apart_after_a_closed_sentence() {
    let pages = [
        vec![text("A frase termina aqui.", 72.0, BOTTOM)],
        vec![text("eBay abre a seguinte.", 72.0, TOP)],
    ];

    let expected = [
        para("A frase termina aqui."),
        Block::PageBreak,
        para("eBay abre a seguinte."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_joins_a_full_line_followed_by_a_capital() {
    let pages = [
        vec![text(FULL, 72.0, BOTTOM)],
        vec![text("Empresa.", 72.0, TOP)],
    ];

    let expected = [Block::PageBreak, para(&format!("{FULL} Empresa."))];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_keeps_a_short_open_line_apart_from_a_capital() {
    let pages = [
        vec![text(FULL, 72.0, TOP), text("Lista de nomes", 72.0, BOTTOM)],
        vec![text("Empresa.", 72.0, TOP)],
    ];

    let expected = [
        para(FULL),
        para("Lista de nomes"),
        Block::PageBreak,
        para("Empresa."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_keeps_a_short_title_apart_from_the_next_page() {
    let pages = [
        vec![text("Lista de nomes", 72.0, BOTTOM)],
        vec![text("Ana.", 72.0, TOP)],
    ];

    let expected = [para("Lista de nomes"), Block::PageBreak, para("Ana.")];
    assert_eq!(book(&pages), expected);
}

#[test]
fn another_size_at_a_page_turn_is_not_joined() {
    let pages = [
        vec![text(FULL, 72.0, BOTTOM)],
        vec![text("nota de rodape.", 72.0, TOP).size(8.0)],
    ];

    let expected = [para(FULL), Block::PageBreak, para("nota de rodape.")];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_joins_code_across_a_page_turn_with_its_indentation() {
    let pages = [
        vec![
            text(FULL, 72.0, TOP),
            text("for x in itens:", 72.0, 94.0).mono(),
            text("    soma(x)", 72.0, BOTTOM).mono(),
        ],
        vec![
            text("    conta(x)", 72.0, TOP).mono(),
            text("fim()", 72.0, 686.0).mono(),
        ],
    ];

    let code = "for x in itens:\n    soma(x)\n    conta(x)\nfim()";
    let expected = [para(FULL), Block::PageBreak, code_of(code)];
    assert_eq!(book(&pages), expected);
}

#[test]
fn code_across_pages_with_mirrored_margins_keeps_its_indentation() {
    // Odd pages start at 130 points and even ones at 86, as in print.
    let prose = |x: f64| vec![text(FULL, x, TOP)];
    let mut pages = [130.0, 86.0, 130.0, 86.0, 130.0, 86.0].map(prose);
    pages[2].push(text("for x in itens:", 130.0, 94.0).mono());
    pages[2].push(text("    soma(x)", 130.0, BOTTOM).mono());
    pages[3].insert(0, text("    conta(x)", 86.0, 720.0).mono());

    let code = "for x in itens:\n    soma(x)\n    conta(x)";
    assert!(book(&pages).contains(&code_of(code)));
}

#[test]
fn book_joins_a_word_cut_at_a_page_turn() {
    // The book writes the word whole elsewhere.
    let pages = [
        vec![
            text("Tudo aprovado.", 72.0, TOP),
            text("A ata foi apro-", 72.0, BOTTOM),
        ],
        vec![text("vado ontem.", 72.0, TOP)],
    ];

    let expected = [
        para("Tudo aprovado."),
        Block::PageBreak,
        para("A ata foi aprovado ontem."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn book_joins_a_list_item_across_a_page_turn() {
    let pages = [
        vec![text("• Segunda parcela, paga na", 72.0, BOTTOM)],
        vec![text("entrega das chaves.", ITEM_TEXT, TOP)],
    ];

    let item = para("Segunda parcela, paga na entrega das chaves.");
    assert_eq!(book(&pages), [Block::PageBreak, list(vec![item])]);
}

#[test]
fn item_on_the_next_page_stays_an_item_of_its_own() {
    let pages = [
        vec![text(&format!("• {FULL}"), 72.0, BOTTOM)],
        vec![text("• terceira parcela.", 72.0, TOP)],
    ];

    let expected = [
        list(vec![para(FULL)]),
        Block::PageBreak,
        list(vec![para("terceira parcela.")]),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn prose_off_the_item_text_stays_out_of_the_item() {
    let pages = [
        vec![text("• Segunda parcela, paga na", 72.0, BOTTOM)],
        vec![text("entrega das chaves.", 72.0, TOP)],
    ];

    let expected = [
        list(vec![para("Segunda parcela, paga na")]),
        Block::PageBreak,
        para("entrega das chaves."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn paragraph_across_three_pages_is_one() {
    let pages = [
        vec![text("A frase segue", 72.0, BOTTOM)],
        vec![text("por outra pagina e", 72.0, TOP)],
        vec![text("termina nesta.", 72.0, TOP)],
    ];

    let joined = para("A frase segue por outra pagina e termina nesta.");
    assert_eq!(book(&pages), [Block::PageBreak, Block::PageBreak, joined]);
}

#[test]
fn page_breaks_come_before_the_joined_block() {
    let pages = [
        vec![
            text("Capa.", 72.0, TOP),
            text("A frase segue", 72.0, BOTTOM),
        ],
        vec![text("por outra pagina e", 72.0, TOP)],
        vec![
            text("termina nesta.", 72.0, TOP),
            text("Fim.", 72.0, BOTTOM),
        ],
    ];

    let expected = [
        para("Capa."),
        Block::PageBreak,
        Block::PageBreak,
        para("A frase segue por outra pagina e termina nesta."),
        para("Fim."),
    ];
    assert_eq!(book(&pages), expected);
}

#[test]
fn image_between_two_pages_keeps_them_apart() {
    let open = [text("A frase segue", 72.0, BOTTOM)];
    let rest = [text("por outra pagina.", 72.0, TOP)];
    let image = || b"q 100 0 0 100 100 400 cm /Im1 Do Q\n".to_vec();
    let after_the_text = [[content(&open), image()].concat(), content(&rest)];
    let before_the_text = [content(&open), [image(), content(&rest)].concat()];

    for contents in [after_the_text, before_the_text] {
        let found = blocks_of(&with_image(&contents));

        let paragraphs = found.iter().filter(|b| matches!(b, Block::Paragraph(_)));
        assert_eq!(paragraphs.count(), 2, "{found:?}");
    }
}

#[test]
fn images_of_the_next_page_stay_after_the_joined_text() {
    let open = content(&[text("A frase segue", 72.0, BOTTOM)]);
    let mut next = content(&[text("por outra pagina.", 72.0, TOP)]);
    next.extend(b"q 100 0 0 100 100 400 cm /Im1 Do Q\n");
    next.extend(content(&[text("Fim.", 72.0, BOTTOM)]));

    let found = blocks_of(&with_image(&[open, next]));

    let joined = para("A frase segue por outra pagina.");
    assert_eq!(found[..2], [Block::PageBreak, joined]);
    assert!(matches!(found[2], Block::Image { .. }), "{found:?}");
    assert_eq!(found[3..], [para("Fim.")]);
}

#[test]
fn book_keeps_printed_contents_apart_across_pages() {
    let entry = "Capitulo um e a sua historia . . . . . . . . . . . . . . . . 3";
    let open = "Capitulo dois e tudo o que veio depois dele na historia da casa";
    for pages in [[entry, "de outra pagina"], [open, "de outra . . . . . 9"]] {
        let [first, second] = pages;
        let pages = [
            vec![text(first, 72.0, BOTTOM)],
            vec![text(second, 72.0, TOP)],
        ];

        let expected = [para(first), Block::PageBreak, para(second)];
        assert_eq!(book(&pages), expected);
    }
}

#[test]
fn heading_at_a_page_turn_is_not_joined() {
    let title = |line: &str, y: f64| text(line, 72.0, y).size(20.0);
    let pages = [
        vec![text(FULL, 72.0, TOP), title("Um titulo", BOTTOM)],
        vec![title("que segue", TOP), text(FULL, 72.0, 650.0)],
    ];

    let headings = book(&pages)
        .into_iter()
        .filter(|block| matches!(block, Block::Heading { .. }));
    assert_eq!(headings.count(), 2);
}

#[test]
fn book_joins_a_code_word_that_carries_a_sentence_across_pages() {
    let pages = [
        vec![text(FULL, 72.0, BOTTOM)],
        vec![
            text("total_geral", 72.0, TOP).mono(),
            text("e fecha a conta.", 72.0, 686.0),
        ],
    ];

    let joined = Block::Paragraph(vec![
        Inline::Text(format!("{FULL} ")),
        Inline::Code("total_geral".to_string()),
        Inline::Text(" e fecha a conta.".to_string()),
    ]);
    assert_eq!(book(&pages), [Block::PageBreak, joined]);
}

#[test]
fn read_pdf_keeps_pages_apart() {
    let pages = [
        vec![text("A frase segue para", 72.0, BOTTOM)],
        vec![text("a pagina seguinte.", 72.0, TOP)],
    ];

    let model = read_pdf(&pdf(&pages), None).unwrap();

    let expected = [
        para("A frase segue para"),
        Block::PageBreak,
        para("a pagina seguinte."),
    ];
    assert_eq!(model.blocks, expected);
}

#[test]
fn code_word_after_a_title_is_not_joined_across_pages() {
    let prose = |y: f64| text(FULL, 72.0, y);
    let pages = [
        vec![prose(TOP), text(FULL, 72.0, BOTTOM).size(20.0)],
        vec![text("total_geral", 72.0, TOP).mono(), prose(650.0)],
    ];

    let word = Block::Paragraph(vec![Inline::Code("total_geral".to_string())]);
    assert!(book(&pages).contains(&word));
}

#[test]
fn printed_contents_after_a_joined_code_word_stay_apart() {
    let entry = "e a sua historia . . . . . . . . . 3";
    let pages = [
        vec![text(FULL, 72.0, BOTTOM)],
        vec![
            text("total_geral", 72.0, TOP).mono(),
            text(entry, 72.0, 686.0),
        ],
    ];

    let joined = Block::Paragraph(vec![
        Inline::Text(format!("{FULL} ")),
        Inline::Code("total_geral".to_string()),
    ]);
    assert_eq!(book(&pages), [Block::PageBreak, joined, para(entry)]);
}
