use super::*;

#[test]
fn paragraphs_split_at_par_and_empty_ones_are_dropped() {
    assert_eq!(
        blocks(r"{\rtf1 um\par\par dois\par}"),
        [paragraph("um"), paragraph("dois")]
    );
}

#[test]
fn outline_level_makes_a_heading() {
    let rtf = r"{\rtf1\outlinelevel0 Titulo\par\outlinelevel2 Sub\par}";

    assert_eq!(blocks(rtf), [heading(1, "Titulo"), heading(3, "Sub")]);
}

#[test]
fn pard_resets_paragraph_properties() {
    let rtf = r"{\rtf1\outlinelevel0 Titulo\par\pard Texto\par}";

    assert_eq!(blocks(rtf), [heading(1, "Titulo"), paragraph("Texto")]);
}

#[test]
fn stylesheet_heading_name_makes_a_heading() {
    let styles = r"{\stylesheet{\s0 Normal;}{\s1\snext0 heading 1;}{\s2 Heading 2;}}";

    let rtf = format!(r"{{\rtf1{styles}\pard\s1 Um\par\pard\s2 Dois\par\pard\s0 Tres\par}}");

    assert_eq!(
        blocks(&rtf),
        [heading(1, "Um"), heading(2, "Dois"), paragraph("Tres")]
    );
}

#[test]
fn bold_and_italic_toggle_and_neighbor_runs_merge() {
    let rtf = r"{\rtf1 a\b b{\i c}\i0 d\b0 e\par}";

    assert_eq!(
        blocks(rtf),
        [Block::Paragraph(vec![
            Inline::Text("a".into()),
            Inline::Bold(vec![
                Inline::Text("b".into()),
                Inline::Italic(vec![Inline::Text("c".into())]),
                Inline::Text("d".into()),
            ]),
            Inline::Text("e".into()),
        ])]
    );
}

/// A list table with list 10 (levels: bullet, decimal) and list 20 (no
/// number), used by `\ls1` and `\ls2`.
const LISTS: &str = concat!(
    r"{\*\listtable{\list\listtemplateid1{\listlevel\levelnfc23{\leveltext \'01\u-3913 ?;}}",
    r"{\listlevel\levelnfc0{\leveltext \'02\'01.;}}\listid10}",
    r"{\list{\listlevel\levelnfc255}\listid20}}",
    r"{\*\listoverridetable{\listoverride\listid10\listoverridecount0\ls1}",
    r"{\listoverride\listid20\ls2}}",
);

#[test]
fn listtable_paragraphs_become_nested_lists_ordered_unless_bullet_or_none() {
    let body = concat!(
        r"\pard\ls1\ilvl0{\listtext \'95\tab}Um\par",
        r"\pard\ls1\ilvl1{\listtext 1.\tab}Dois\par",
        r"\pard Fim\par\pard\ls2 Tres\par",
    );

    let blocks = blocks(&format!(r"{{\rtf1{LISTS}{body}}}"));

    let nested = list(true, vec![vec![paragraph("Dois")]]);
    let first = list(false, vec![vec![paragraph("Um"), nested]]);
    let second = list(false, vec![vec![paragraph("Tres")]]);
    assert_eq!(blocks, [first, paragraph("Fim"), second]);
}

#[test]
fn old_pn_paragraphs_become_lists() {
    let bullet = blocks(r"{\rtf1 {\pntext\f1 \'b7\tab}{\*\pn\pnlvlblt\pnf1{\pntxtb \'b7}}Um\par}");
    let numbered = blocks(r"{\rtf1 {\pntext 1.\tab}{\*\pn\pnlvlbody\pndec{\pntxta .}}Dois\par}");

    assert_eq!(bullet, [list(false, vec![vec![paragraph("Um")]])]);
    assert_eq!(numbered, [list(true, vec![vec![paragraph("Dois")]])]);
}

/// The inlines of a cell of plain text.
fn cell(text: &str) -> Vec<Inline> {
    vec![Inline::Text(text.into())]
}

#[test]
fn table_rows_and_cells_become_a_table() {
    let row =
        |a: &str, b: &str| format!(r"\trowd\cellx1000\cellx2000\pard\intbl {a}\cell {b}\cell\row");
    let rtf = format!(
        r"{{\rtf1 {}{}\pard Fim\par}}",
        row(r"a1\par a2", "b1"),
        row("c", "d")
    );

    let two_lines = vec![
        Inline::Text("a1".into()),
        Inline::LineBreak,
        Inline::Text("a2".into()),
    ];
    let rows = vec![vec![two_lines, cell("b1")], vec![cell("c"), cell("d")]];
    assert_eq!(blocks(&rtf), [Block::Table { rows }, paragraph("Fim")]);
}

#[test]
fn nested_table_becomes_text_of_the_outer_cell() {
    let inner = concat!(
        r"\pard\intbl\itap2 x\nestcell y\nestcell",
        r"{\*\nesttableprops\trowd\cellx500\cellx900\nestrow}{\nonesttables\par}",
    );
    let rtf = format!(r"{{\rtf1\trowd\cellx1000{inner}\pard\intbl\itap1 \cell\row}}");

    let outer = vec![
        Inline::Text("x".into()),
        Inline::LineBreak,
        Inline::Text("y".into()),
    ];
    assert_eq!(
        blocks(&rtf),
        [Block::Table {
            rows: vec![vec![outer]]
        }]
    );
}

#[test]
fn merged_cells_are_empty() {
    let row1 = r"\trowd\clmgf\cellx1000\clmrg\cellx2000\clvmgf\cellx3000\pard\intbl a\cell b\cell c\cell\row";
    let row2 = r"\trowd\cellx1000\cellx2000\clvmrg\cellx3000\pard\intbl d\cell e\cell f\cell\row";

    let blocks = blocks(&format!(r"{{\rtf1 {row1}{row2}}}"));

    let rows = vec![
        vec![cell("a"), vec![], cell("c")],
        vec![cell("d"), cell("e"), vec![]],
    ];
    assert_eq!(blocks, [Block::Table { rows }]);
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nIHDR";
const JPEG: &[u8] = b"\xff\xd8\xff\xe0JFIF";

/// An image block of `bytes` with `mime` and `alt`.
fn image(bytes: &[u8], mime: &str, alt: &str) -> Block {
    Block::Image {
        bytes: bytes.to_vec(),
        mime: mime.into(),
        alt: alt.into(),
    }
}

/// `bytes` as RTF hex digits, broken into lines as writers do.
fn hex(bytes: &[u8]) -> String {
    let digits: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    digits
        .chunks(4)
        .map(|c| c.concat())
        .collect::<Vec<_>>()
        .join("\r\n")
}

#[test]
fn png_and_jpeg_pict_become_images_with_alt() {
    let alt = r"{\*\picprop{\sp{\sn wzDescription}{\sv Um gato}}{\sp{\sn posh}{\sv 2}}}";
    let png = format!(r"{{\pict{alt}\pngblip\picw10\pich10 {}}}", hex(PNG));
    let mut rtf = format!(r"{{\rtf1 a{png}{{\pict\jpegblip\bin{} ", JPEG.len()).into_bytes();
    rtf.extend_from_slice(JPEG);
    rtf.extend_from_slice(b"}b}");

    let blocks = read_rtf(&rtf).unwrap().blocks;

    assert_eq!(
        blocks,
        [
            paragraph("a"),
            image(PNG, "image/png", "Um gato"),
            image(JPEG, "image/jpeg", ""),
            paragraph("b"),
        ]
    );
}

#[test]
fn other_pict_formats_are_ignored() {
    let picts: Vec<String> = ["emfblip", "wmetafile8", "macpict", "dibitmap0", "pngblip"]
        .iter()
        .map(|kind| format!(r"{{\pict\{kind} {}}}", hex(JPEG)))
        .collect();

    let rtf = format!(r"{{\rtf1 a{}b}}", picts.concat());

    assert_eq!(blocks(&rtf), [paragraph("ab")]);
}

#[test]
fn shppict_image_is_used_and_nonshppict_ignored() {
    let png = format!(r"{{\pict\pngblip {}}}", hex(PNG));
    let jpeg = format!(r"{{\pict\jpegblip {}}}", hex(JPEG));
    let rtf = format!(r"{{\rtf1 {{\*\shppict{png}}}{{\nonshppict{jpeg}}}}}");

    assert_eq!(blocks(&rtf), [image(PNG, "image/png", "")]);
}

#[test]
fn pict_over_10_mb_is_dropped_without_being_kept() {
    let mut large = PNG.to_vec();
    large.resize(10 * 1024 * 1024 + 1, 0);
    let mut rtf = format!(r"{{\rtf1 a{{\pict\pngblip\bin{} ", large.len()).into_bytes();
    rtf.extend_from_slice(&large);
    rtf.extend_from_slice(b"}b}");

    assert_eq!(read_rtf(&rtf).unwrap().blocks, [paragraph("ab")]);
}

#[test]
fn hyperlink_field_becomes_a_link_with_its_result() {
    let field =
        r#"{\field{\*\fldinst{HYPERLINK "https://exemplo.com/a"}}{\fldrslt{\ul\cf1 o site}}}"#;

    let blocks = blocks(&format!(r"{{\rtf1 veja {field} agora}}"));

    let link = Inline::Link {
        target: "https://exemplo.com/a".into(),
        content: vec![Inline::Text("o site".into())],
    };
    let text = |t: &str| Inline::Text(t.into());
    assert_eq!(
        blocks,
        [Block::Paragraph(vec![text("veja "), link, text(" agora")])]
    );
}

#[test]
fn internal_link_and_other_fields_keep_only_the_result() {
    let fields = [
        r#"{\field{\*\fldinst HYPERLINK \\l "marca"}{\fldrslt ali}}"#,
        r"{\field{\*\fldinst PAGE}{\fldrslt 3}}",
        r#"{\field{\*\fldinst DATE \\@ "dd/MM"}{\fldrslt 11/12}}"#,
    ];

    let blocks = blocks(&format!(r"{{\rtf1 {} }}", fields.join(" ")));

    assert_eq!(blocks, [paragraph("ali 3 11/12 ")]);
}

#[test]
fn page_line_and_tab_become_page_break_line_break_and_space() {
    let blocks = blocks(r"{\rtf1 a\tab b\line c\page d\par}");

    let first = vec![
        Inline::Text("a b".into()),
        Inline::LineBreak,
        Inline::Text("c".into()),
    ];
    assert_eq!(
        blocks,
        [Block::Paragraph(first), Block::PageBreak, paragraph("d")]
    );
}

#[test]
fn rtf_without_text_is_an_empty_document() {
    let rtf = r"{\rtf1\ansi{\fonttbl{\f0 Arial;}}{\info{\title T}}\pard\par\par}";

    assert_eq!(blocks(rtf), []);
}

#[test]
fn plain_resets_character_formatting() {
    let rtf = r"{\rtf1\b\i forte\par\pard\plain normal\par}";

    let bold_italic = Inline::Bold(vec![Inline::Italic(vec![Inline::Text("forte".into())])]);
    assert_eq!(
        blocks(rtf),
        [Block::Paragraph(vec![bold_italic]), paragraph("normal")]
    );
}

#[test]
fn numbered_heading_is_a_heading_not_a_list_item() {
    let rtf = format!(r"{{\rtf1{LISTS}\pard\outlinelevel0\ls1 Capitulo\par\pard Texto\par}}");

    assert_eq!(blocks(&rtf), [heading(1, "Capitulo"), paragraph("Texto")]);
}
