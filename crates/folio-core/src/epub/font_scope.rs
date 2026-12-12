//! The fonts of a book's CSS, kept apart from the app's (spec 14, "CSS do
//! livro"): the families the book declares get a prefix, and the rules that
//! style the host are dropped.

use std::collections::HashSet;
use std::ops::Range;

use super::css::{Kind, Token, quoted, tokenize};

/// An edit: the tokens in a range written as a text instead.
type Edit = (Range<usize>, String);

/// `css` with the families its `@font-face`s declare renamed under `prefix`,
/// in the `@font-face`s and in what names them.
pub fn scope_fonts(css: &str, prefix: &str) -> String {
    let tokens = without_host_rules(tokenize(css));
    let found = declarations(&tokens);
    let declared = declared_families(&tokens, &found);
    let edits: Vec<Edit> = found
        .iter()
        .flat_map(|d| declaration_edits(&tokens, d, &declared, prefix))
        .collect();
    apply(&tokens, &edits)
}

/// `tokens` without the rules whose selector names the host.
fn without_host_rules(tokens: Vec<Token>) -> Vec<Token> {
    let spans = host_spans(&tokens);
    tokens
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !spans.iter().any(|span| span.contains(i)))
        .map(|(_, token)| token)
        .collect()
}

/// The ranges of the rules whose selector names the host.
fn host_spans(tokens: &[Token]) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut prelude = 0;
    for (i, token) in tokens.iter().enumerate() {
        if i < prelude || !matches!(token.raw.as_str(), "{" | "}" | ";") {
            continue;
        }
        if token.raw == "{" && names_host(&tokens[prelude..i]) {
            let end = block_end(tokens, i) + 1;
            spans.push(prelude..end);
            prelude = end;
        } else {
            prelude = i + 1;
        }
    }
    spans
}

/// Whether `selector` has `:host` or `:host-context(…)`.
fn names_host(selector: &[Token]) -> bool {
    selector.windows(2).any(|pair| {
        let [colon, name] = pair else { return false };
        let host = name.text.eq_ignore_ascii_case("host");
        let context = name.text.eq_ignore_ascii_case("host-context");
        colon.raw == ":" && name.kind == Kind::Ident && (host || context)
    })
}

/// The `}` that closes the block opened at `open`.
fn block_end(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.raw.as_str() {
            "{" => depth += 1,
            "}" if depth == 1 => return i,
            "}" => depth -= 1,
            _ => {}
        }
    }
    tokens.len() - 1
}

/// The names (lower case) the `@font-face`s declare.
fn declared_families(tokens: &[Token], found: &[Declaration]) -> HashSet<String> {
    found
        .iter()
        .filter(|d| d.in_face && d.name == "font-family")
        .map(|d| family_name(&tokens[d.value.clone()]).to_lowercase())
        .collect()
}

/// What changes in `declaration`.
fn declaration_edits(
    tokens: &[Token],
    declaration: &Declaration,
    declared: &HashSet<String>,
    prefix: &str,
) -> Vec<Edit> {
    let value = trimmed(tokens, declaration.value.clone());
    let name = family_name(&tokens[value.clone()]);
    match (declaration.in_face, declaration.name.as_str()) {
        (true, "font-family") => vec![(value, renamed(prefix, &name))],
        (false, "font-family") => group_edits(tokens, value, declared, prefix, true),
        (false, "font") => group_edits(tokens, value, declared, prefix, false),
        _ => Vec::new(),
    }
}

/// The edits of the families `value` lists, one per comma. In the `font`
/// shorthand the first group also holds the size and the style, so only its
/// end is the family.
fn group_edits(
    tokens: &[Token],
    value: Range<usize>,
    declared: &HashSet<String>,
    prefix: &str,
    only_families: bool,
) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (n, group) in groups(tokens, value).into_iter().enumerate() {
        let whole = only_families || n > 0;
        let Some(family) = find_family(tokens, group, declared, whole) else {
            continue;
        };
        let name = family_name(&tokens[family.clone()]);
        edits.push((family, renamed(prefix, &name)));
    }
    edits
}

/// `value` cut at its commas.
fn groups(tokens: &[Token], value: Range<usize>) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    let mut start = value.start;
    for i in value.clone().filter(|&i| tokens[i].raw == ",") {
        groups.push(start..i);
        start = i + 1;
    }
    groups.push(start..value.end);
    groups
}

/// The tokens of `group` that name a family the book declares: all of them
/// when `whole`, else the longest end of the group that does.
fn find_family(
    tokens: &[Token],
    group: Range<usize>,
    declared: &HashSet<String>,
    whole: bool,
) -> Option<Range<usize>> {
    let items: Vec<usize> = group.filter(|&i| tokens[i].kind != Kind::Space).collect();
    let run = trailing_name(tokens, &items);
    if whole && run.len() != items.len() {
        return None;
    }
    let last = *run.last()?;
    let ours = |first: usize| {
        let range = first..last + 1;
        let name = family_name(&tokens[range.clone()]);
        let generic = first == last && tokens[last].kind == Kind::Ident && is_generic(&name);
        (!generic && declared.contains(&name.to_lowercase())).then_some(range)
    };
    let starts = if whole { 1 } else { run.len() };
    run.iter().take(starts).copied().find_map(ours)
}

/// The end of `items` that can be a family name: a string, or the names
/// before the last token.
fn trailing_name(tokens: &[Token], items: &[usize]) -> Vec<usize> {
    let Some(&last) = items.last() else {
        return Vec::new();
    };
    if tokens[last].kind == Kind::Str {
        return vec![last];
    }
    let mut run: Vec<usize> = items
        .iter()
        .rev()
        .take_while(|&&i| tokens[i].kind == Kind::Ident)
        .copied()
        .collect();
    run.reverse();
    run
}

/// Whether `name`, unquoted, is a generic family.
fn is_generic(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let generic = [
        "serif",
        "sans-serif",
        "monospace",
        "cursive",
        "fantasy",
        "system-ui",
        "math",
        "emoji",
        "fangsong",
    ];
    generic.contains(&name.as_str()) || name.starts_with("ui-")
}

/// A `name: value` inside a block; `value` is a range of tokens.
struct Declaration {
    name: String,
    value: Range<usize>,
    in_face: bool,
}

/// Every declaration of `tokens`, in order.
fn declarations(tokens: &[Token]) -> Vec<Declaration> {
    let mut found = Vec::new();
    let mut blocks: Vec<bool> = Vec::new();
    let mut start = 0;
    for (i, token) in tokens.iter().enumerate() {
        if token.kind != Kind::Other || !matches!(token.raw.as_str(), "{" | "}" | ";") {
            continue;
        }
        let in_face = blocks.last().copied().unwrap_or(false);
        if token.raw != "{" && !blocks.is_empty() {
            found.extend(declaration(tokens, start..i, in_face));
        }
        match token.raw.as_str() {
            "{" => blocks.push(is_font_face(&tokens[start..i])),
            "}" => _ = blocks.pop(),
            _ => {}
        }
        start = i + 1;
    }
    found
}

/// The declaration written in `span`, if it is one.
fn declaration(tokens: &[Token], span: Range<usize>, in_face: bool) -> Option<Declaration> {
    let mut parts = span.clone().filter(|&i| tokens[i].kind != Kind::Space);
    let name = parts.next().filter(|&i| tokens[i].kind == Kind::Ident)?;
    let colon = parts.next().filter(|&i| tokens[i].raw == ":")?;
    let end = (colon..span.end)
        .find(|&i| tokens[i].raw == "!")
        .unwrap_or(span.end);
    Some(Declaration {
        name: tokens[name].text.to_ascii_lowercase(),
        value: colon + 1..end,
        in_face,
    })
}

/// Whether `prelude` is the head of an `@font-face`.
fn is_font_face(prelude: &[Token]) -> bool {
    let mut parts = prelude.iter().filter(|t| t.kind != Kind::Space);
    let at = parts.next().is_some_and(|t| t.raw == "@");
    at && parts
        .next()
        .is_some_and(|t| t.text.eq_ignore_ascii_case("font-face"))
}

/// The family `value` names: a string, or names joined by a space.
fn family_name(value: &[Token]) -> String {
    let names: Vec<&str> = value
        .iter()
        .filter(|t| matches!(t.kind, Kind::Ident | Kind::Str))
        .map(|t| t.text.as_str())
        .collect();
    names.join(" ")
}

/// `range` without the space at its ends.
fn trimmed(tokens: &[Token], range: Range<usize>) -> Range<usize> {
    let is_space = |i: &usize| tokens[*i].kind == Kind::Space;
    let start = range.clone().find(|i| !is_space(i)).unwrap_or(range.end);
    let end = range
        .clone()
        .rfind(|i| !is_space(i))
        .map_or(start, |i| i + 1);
    start..end
}

/// The family `name` as the book's, quoted.
fn renamed(prefix: &str, name: &str) -> String {
    format!("\"{}\"", quoted(&format!("{prefix}-{name}")))
}

/// `tokens` written back, each range of `edits` (in order) by its text.
fn apply(tokens: &[Token], edits: &[(Range<usize>, String)]) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (range, text) in edits {
        out.extend(tokens[at..range.start].iter().map(|t| t.raw.as_str()));
        out.push_str(text);
        at = range.end;
    }
    out.extend(tokens[at..].iter().map(|t| t.raw.as_str()));
    out
}

#[cfg(test)]
#[path = "font_scope_tests.rs"]
mod tests;
