use super::*;

#[test]
fn read_odt_maps_plain_paragraphs() {
    let body = "<text:p>Primeiro.</text:p><text:p>Segundo parágrafo.</text:p>";

    assert_eq!(
        blocks(body),
        [para("Primeiro."), para("Segundo parágrafo.")]
    );
}

#[test]
fn empty_paragraphs_are_dropped() {
    let body = "<text:p/><text:p>Fica.</text:p><text:p>  </text:p><text:p></text:p>";

    assert_eq!(blocks(body), [para("Fica.")]);
}

#[test]
fn odt_without_text_is_an_empty_document() {
    let bytes = odt("");

    assert_eq!(read_odt(&bytes).unwrap().blocks, []);
}
