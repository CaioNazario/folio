use super::*;

#[test]
fn style_is_looked_up_in_automatic_then_named_styles() {
    let named = style("T1", None, ITALIC) + &style("T2", None, BOLD);
    let automatic = style("T1", None, BOLD);

    let body = one_span("T1") + &one_span("T2");
    let expected = [para_of(bold("x")), para_of(bold("x"))].concat();
    assert_eq!(blocks_named(&named, &automatic, &body), expected);
}

#[test]
fn automatic_style_counts_by_its_parent() {
    let named = style("Strong", None, BOLD);
    let automatic = style("T1", Some("Strong"), "");

    assert_eq!(
        blocks_named(&named, &automatic, &one_span("T1")),
        para_of(bold("x"))
    );
}

#[test]
fn nearest_style_in_the_chain_overrides_the_parent() {
    let named = style("Strong", None, BOLD);
    let automatic = style("T1", Some("Strong"), r#"fo:font-weight="normal""#);

    assert_eq!(
        blocks_named(&named, &automatic, &one_span("T1")),
        para_of(text("x"))
    );
}

#[test]
fn internal_style_name_counts_not_display_name() {
    let named = r#"<style:style style:name="Texto_20_forte" style:display-name="Texto forte" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let body = one_span("Texto_20_forte") + &one_span("Texto forte");

    let expected = [para_of(bold("x")), para_of(text("x"))].concat();
    assert_eq!(blocks_named(named, "", &body), expected);
}

/// A chain of `length` text styles, each the parent of the one before,
/// where only the last one (the farthest ancestor) is bold.
fn chain_with_bold_at_the_end(length: usize) -> String {
    (1..=length)
        .map(|n| {
            let parent = (n < length).then(|| format!("C{}", n + 1));
            style(
                &format!("C{n}"),
                parent.as_deref(),
                if n == length { BOLD } else { "" },
            )
        })
        .collect()
}

#[test]
fn style_inheritance_stops_after_sixteen_levels() {
    let at_sixteen = chain_with_bold_at_the_end(16);
    let at_seventeen = chain_with_bold_at_the_end(17);

    assert_eq!(
        blocks_styled(&at_sixteen, &one_span("C1")),
        para_of(bold("x"))
    );
    assert_eq!(
        blocks_styled(&at_seventeen, &one_span("C1")),
        para_of(text("x"))
    );
}

#[test]
fn circular_style_chain_stops_without_hanging() {
    let automatic = style("A", Some("B"), "") + &style("B", Some("A"), BOLD);

    assert_eq!(
        blocks_styled(&automatic, &one_span("A")),
        para_of(bold("x"))
    );
}
