//! The tokens of an RTF file (spec 15, "Tokens e grupos"), read from its
//! bytes in a single pass.

use crate::readers::ReadError;

/// A token of an RTF file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    /// `{`: a group starts.
    Open,
    /// `}`: a group ends.
    Close,
    /// A control word, with its parameter.
    Word { name: &'a str, param: Option<i32> },
    /// A control symbol: `\` and a character that is not a letter.
    Symbol(u8),
    /// `\'hh`: a byte in the current codepage.
    Hex(u8),
    /// Text bytes, line breaks left out.
    Text(&'a [u8]),
    /// The bytes after a `\binN`.
    Bin(&'a [u8]),
}

/// The tokens of `rtf`, in order.
pub struct Tokens<'a> {
    rest: &'a [u8],
}

impl<'a> Tokens<'a> {
    pub fn new(rtf: &'a [u8]) -> Self {
        Self { rest: rtf }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Result<Token<'a>, ReadError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_line_breaks();
        let (&first, rest) = self.rest.split_first()?;
        Some(match first {
            b'{' => self.single(rest, Token::Open),
            b'}' => self.single(rest, Token::Close),
            b'\\' => self.control(rest),
            _ => Ok(self.text()),
        })
    }
}

impl<'a> Tokens<'a> {
    fn skip_line_breaks(&mut self) {
        let breaks = self
            .rest
            .iter()
            .take_while(|b| matches!(b, b'\r' | b'\n'))
            .count();
        self.rest = &self.rest[breaks..];
    }

    fn single(&mut self, rest: &'a [u8], token: Token<'a>) -> Result<Token<'a>, ReadError> {
        self.rest = rest;
        Ok(token)
    }

    /// Text up to the next brace, backslash or line break.
    fn text(&mut self) -> Token<'a> {
        let end = self.rest.iter().position(|b| b"{}\\\r\n".contains(b));
        let (text, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        Token::Text(text)
    }

    /// What follows a backslash: a control word or a control symbol.
    fn control(&mut self, after: &'a [u8]) -> Result<Token<'a>, ReadError> {
        self.rest = after;
        match after.first() {
            Some(c) if c.is_ascii_alphabetic() => self.word(),
            Some(b'\'') => Ok(self.hex()),
            Some(&c) => self.single(&after[1..], Token::Symbol(c)),
            None => Ok(Token::Text(b"")),
        }
    }

    /// `\'hh`: the byte of two hex digits; with fewer, the quote alone.
    fn hex(&mut self) -> Token<'a> {
        let digits = self
            .rest
            .get(1..3)
            .and_then(|d| std::str::from_utf8(d).ok());
        let Some(byte) = digits.and_then(|d| u8::from_str_radix(d, 16).ok()) else {
            return self.single_symbol(b'\'');
        };
        self.rest = &self.rest[3..];
        Token::Hex(byte)
    }

    fn single_symbol(&mut self, symbol: u8) -> Token<'a> {
        self.rest = &self.rest[1..];
        Token::Symbol(symbol)
    }

    /// A control word, its parameter and the space after it.
    fn word(&mut self) -> Result<Token<'a>, ReadError> {
        let name = self.take_while(32, |c| c.is_ascii_alphabetic());
        let name = std::str::from_utf8(name).unwrap_or_default();
        let param = self.param();
        if self.rest.first() == Some(&b' ') {
            self.rest = &self.rest[1..];
        }
        if name == "bin" {
            return self.bin(param.unwrap_or(0));
        }
        Ok(Token::Word { name, param })
    }

    /// The `length` bytes after a `\binN`; a negative length, or one past
    /// the end of the file, fails.
    fn bin(&mut self, length: i32) -> Result<Token<'a>, ReadError> {
        let length = usize::try_from(length)
            .ok()
            .filter(|l| *l <= self.rest.len());
        let length = length.ok_or_else(|| ReadError::Failed("\\bin past the end".into()))?;
        let (data, rest) = self.rest.split_at(length);
        self.rest = rest;
        Ok(Token::Bin(data))
    }

    /// The parameter of a control word: a sign and up to 10 digits,
    /// saturated to `i32`.
    fn param(&mut self) -> Option<i32> {
        let negative =
            self.rest.first() == Some(&b'-') && self.rest.get(1).is_some_and(u8::is_ascii_digit);
        if negative {
            self.rest = &self.rest[1..];
        }
        let digits = self.take_while(10, |c| c.is_ascii_digit());
        if digits.is_empty() {
            return None;
        }
        let value = digits
            .iter()
            .fold(0i64, |n, d| n * 10 + i64::from(d - b'0'));
        let value = if negative { -value } else { value };
        Some(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
    }

    fn take_while(&mut self, max: usize, keep: impl Fn(&u8) -> bool) -> &'a [u8] {
        let length = self.rest.iter().take(max).take_while(|c| keep(c)).count();
        let (taken, rest) = self.rest.split_at(length);
        self.rest = rest;
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The control words of `rtf`, with their parameters.
    fn words(rtf: &[u8]) -> Vec<(&str, Option<i32>)> {
        let tokens = Tokens::new(rtf).map(Result::unwrap);
        let words = tokens.filter_map(|token| match token {
            Token::Word { name, param } => Some((name, param)),
            _ => None,
        });
        words.collect()
    }

    #[test]
    fn control_word_parameter_is_signed_and_saturates_outside_i32() {
        let words = words(br"\fs-24\li9999999999\ri-9999999999\b");

        assert_eq!(
            words,
            [
                ("fs", Some(-24)),
                ("li", Some(i32::MAX)),
                ("ri", Some(i32::MIN)),
                ("b", None)
            ]
        );
    }
}
