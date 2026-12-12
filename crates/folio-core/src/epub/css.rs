//! A CSS tokenizer just large enough for the book's CSS (spec 14, "CSS do
//! livro"): strings, escapes and comments are respected, so a `url(` or an
//! `@import` inside them is never taken for one.

/// A reference from a style sheet to another file.
pub enum Reference {
    /// The address of an `@import`.
    Import(String),
    /// The address of a `url(…)`.
    Url(String),
}

/// `css` with each reference replaced by what `resolve` gives for it: an
/// `@import` by the text, a `url(…)` by the address. An `@import` `resolve`
/// has nothing for goes; such a `url(…)` becomes `none`.
pub fn rewrite_css(css: &str, resolve: &mut dyn FnMut(Reference) -> Option<String>) -> String {
    let mut scanner = Scanner {
        rest: css,
        out: String::with_capacity(css.len()),
    };
    while let Some(c) = scanner.peek() {
        match c {
            '/' if scanner.rest.starts_with("/*") => scanner.copy_comment(),
            '"' | '\'' => scanner.copy_string(),
            '@' => scanner.at_rule(resolve),
            c if c == '\\' || c == '_' || c == '-' || c.is_alphabetic() => scanner.word(resolve),
            _ => scanner.copy_char(),
        }
    }
    scanner.out
}

/// What a [`Token`] is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A name or a number, escapes decoded in `text`.
    Ident,
    /// A string, quotes and escapes taken off in `text`.
    Str,
    /// Whitespace or a comment.
    Space,
    /// Any other character, alone.
    Other,
}

/// A piece of a style sheet: `raw` is how it was written.
pub struct Token {
    pub kind: Kind,
    pub raw: String,
    pub text: String,
}

/// `css` cut into tokens that put back together (`raw`s joined) give it.
pub fn tokenize(css: &str) -> Vec<Token> {
    let mut scanner = Scanner {
        rest: css,
        out: String::new(),
    };
    let mut tokens = Vec::new();
    while scanner.peek().is_some() {
        tokens.push(scanner.token());
    }
    tokens
}

struct Scanner<'s> {
    rest: &'s str,
    out: String,
}

impl<'s> Scanner<'s> {
    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }

    /// The text consumed since `start`, a former `rest`.
    fn since(&self, start: &'s str) -> &'s str {
        &start[..start.len() - self.rest.len()]
    }

    /// The token starting here.
    fn token(&mut self) -> Token {
        let start = self.rest;
        let (kind, text) = self.token_parts();
        Token {
            kind,
            raw: self.since(start).to_string(),
            text,
        }
    }

    fn token_parts(&mut self) -> (Kind, String) {
        let c = self.peek().unwrap_or_default();
        let escape = c == '\\' && !self.rest[1..].starts_with('\n');
        match c {
            c if c.is_whitespace() => (Kind::Space, self.space()),
            '/' if self.rest.starts_with("/*") => (Kind::Space, self.comment()),
            '"' | '\'' => (Kind::Str, self.string()),
            c if escape || c == '_' || c == '-' || c.is_alphanumeric() => {
                (Kind::Ident, self.ident())
            }
            _ => (
                Kind::Other,
                self.bump().map(String::from).unwrap_or_default(),
            ),
        }
    }

    fn space(&mut self) -> String {
        self.rest = self.rest.trim_start();
        String::new()
    }

    fn comment(&mut self) -> String {
        let end = self.rest[2..].find("*/").map_or(self.rest.len(), |i| i + 4);
        self.rest = &self.rest[end..];
        String::new()
    }

    fn copy_char(&mut self) {
        if let Some(c) = self.bump() {
            self.out.push(c);
        }
    }

    fn copy_comment(&mut self) {
        let end = self.rest[2..].find("*/").map_or(self.rest.len(), |i| i + 4);
        self.out.push_str(&self.rest[..end]);
        self.rest = &self.rest[end..];
    }

    fn copy_string(&mut self) {
        let start = self.rest;
        self.string();
        self.out.push_str(self.since(start));
    }

    /// The value of the string starting here, escapes decoded.
    fn string(&mut self) -> String {
        let quote = self.bump();
        let mut value = String::new();
        while let Some(c) = self.bump() {
            match c {
                '\\' if self.peek() == Some('\n') => _ = self.bump(),
                '\\' => value.push(self.escape()),
                c if Some(c) == quote => break,
                c => value.push(c),
            }
        }
        value
    }

    /// The character an escape stands for, after its backslash.
    fn escape(&mut self) -> char {
        let hex: String = self
            .rest
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .take(6)
            .collect();
        if hex.is_empty() {
            return self.bump().unwrap_or('\u{FFFD}');
        }
        self.rest = &self.rest[hex.len()..];
        if self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
        let code = u32::from_str_radix(&hex, 16).unwrap_or(0);
        char::from_u32(code)
            .filter(|_| code != 0)
            .unwrap_or('\u{FFFD}')
    }

    /// The name starting here, escapes decoded.
    fn ident(&mut self) -> String {
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c == '\\' && !self.rest[1..].starts_with('\n') {
                self.bump();
                name.push(self.escape());
            } else if c.is_alphanumeric() || c == '-' || c == '_' {
                name.push(c);
                self.bump();
            } else {
                break;
            }
        }
        name
    }

    fn skip_whitespace(&mut self) {
        self.rest = self.rest.trim_start();
    }

    /// A name; a `url(…)` is replaced.
    fn word(&mut self, resolve: &mut dyn FnMut(Reference) -> Option<String>) {
        let start = self.rest;
        let is_url = self.ident().eq_ignore_ascii_case("url") && self.peek() == Some('(');
        if !is_url {
            return self.copy_since(start);
        }
        let url = self.url();
        match resolve(Reference::Url(url)) {
            Some(url) => self.out.push_str(&format!(r#"url("{}")"#, quoted(&url))),
            None => self.out.push_str("none"),
        }
    }

    /// Copies the text consumed since `start`; at least one character.
    fn copy_since(&mut self, start: &'s str) {
        if self.rest.len() == start.len() {
            return self.copy_char();
        }
        self.out.push_str(self.since(start));
    }

    /// An at-rule: an `@import` is replaced, any other is copied.
    fn at_rule(&mut self, resolve: &mut dyn FnMut(Reference) -> Option<String>) {
        let start = self.rest;
        self.bump();
        if !self.ident().eq_ignore_ascii_case("import") {
            return self.out.push_str(self.since(start));
        }
        let target = self.import_target();
        self.skip_rule();
        if let Some(text) = target.and_then(|t| resolve(Reference::Import(t))) {
            self.out.push_str(&text);
        }
    }

    /// The address of an `@import`: a string or a `url(…)`.
    fn import_target(&mut self) -> Option<String> {
        self.skip_whitespace();
        if matches!(self.peek(), Some('"' | '\'')) {
            return Some(self.string());
        }
        let is_url = self.ident().eq_ignore_ascii_case("url") && self.peek() == Some('(');
        is_url.then(|| self.url())
    }

    /// The address of a `url(…)`, from its `(` to its `)`.
    fn url(&mut self) -> String {
        self.bump();
        self.skip_whitespace();
        let quoted = matches!(self.peek(), Some('"' | '\''));
        let mut value = if quoted { self.string() } else { String::new() };
        while let Some(c) = self.bump() {
            match c {
                ')' => break,
                '\\' => value.push(self.escape()),
                c if !quoted => value.push(c),
                _ => {}
            }
        }
        value.trim_end().to_string()
    }

    /// Skips to the end of the rule, its `;` included.
    fn skip_rule(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                '"' | '\'' => _ = self.string(),
                ';' => {
                    self.bump();
                    return;
                }
                _ => _ = self.bump(),
            }
        }
    }
}

/// `text` safe inside a double-quoted CSS string.
pub fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `css` with every `url(…)` resolved to `found` and every `@import`
    /// to nothing.
    fn rewritten(css: &str, found: Option<&str>) -> String {
        rewrite_css(css, &mut |reference| match reference {
            Reference::Url(_) => found.map(str::to_string),
            Reference::Import(_) => None,
        })
    }

    #[test]
    fn css_url_inside_string_or_comment_is_not_rewritten() {
        let css = r#"a{content:"url(x)"}/* url(y) */b{background:url(z)}"#;

        let css = rewritten(css, Some("X"));

        assert_eq!(
            css,
            r#"a{content:"url(x)"}/* url(y) */b{background:url("X")}"#
        );
    }

    #[test]
    fn escaped_url_function_is_still_rewritten() {
        let css = r"a{background:u\72l(http://x)}b{background:URL(../i.png)}";

        let css = rewritten(css, None);

        assert_eq!(css, "a{background:none}b{background:none}");
    }
}
