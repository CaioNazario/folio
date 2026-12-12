//! The RTF interpreter (spec 15, "Leitura"): walks the tokens once, with a
//! stack of group states, and sends the text of each destination where it
//! belongs.

use std::collections::HashMap;

use encoding_rs::{Encoding, WINDOWS_1252};

use super::document::Builder;
use super::fields::Field;
use super::info::Info;
use super::lists::Lists;
use super::pict::Picture;
use super::state::{Destination, State};
use super::tokens::{Token, Tokens};
use crate::model::{DocumentModel, Metadata};
use crate::readers::ReadError;

/// How deep groups nest, as XML elements do (spec 07).
const MAX_DEPTH: usize = 256;

pub struct Reader<'a> {
    tokens: Tokens<'a>,
    pub(super) stack: Vec<State>,
    pub(super) state: State,
    /// Text bytes not decoded yet.
    pub(super) pending: Vec<u8>,
    /// Whether the last token was `\*`: an unknown destination after it
    /// is left out.
    pub(super) starred: bool,
    /// Fallback characters of a `\uN` still to drop.
    pub(super) skip: usize,
    /// The high half of a surrogate pair, waiting for its low half.
    pub(super) high: Option<u32>,
    /// The codepage of the document.
    pub(super) encoding: &'static Encoding,
    /// The codepage of each font that has its own.
    pub(super) fonts: HashMap<i32, &'static Encoding>,
    /// The name of each style of the style sheet.
    pub(super) styles: HashMap<i32, String>,
    pub(super) lists: Lists,
    pub(super) picture: Picture,
    /// The fields being read, the innermost last.
    pub(super) fields: Vec<Field>,
    pub(super) info: Info,
    /// Whether the `\info` group was read to its end.
    info_read: bool,
    /// The `\lsN` and `\ilvlN` of the paragraph.
    pub(super) list_item: (Option<i32>, u8),
    pub(super) document: Builder,
}

impl<'a> Reader<'a> {
    pub fn new(rtf: &'a [u8]) -> Self {
        Self {
            tokens: Tokens::new(rtf),
            stack: Vec::new(),
            state: State::default(),
            pending: Vec::new(),
            starred: false,
            skip: 0,
            high: None,
            encoding: WINDOWS_1252,
            fonts: HashMap::new(),
            styles: HashMap::new(),
            lists: Lists::default(),
            picture: Picture::default(),
            fields: Vec::new(),
            info: Info::default(),
            info_read: false,
            list_item: (None, 0),
            document: Builder::default(),
        }
    }

    /// The document model of the whole file.
    pub fn read(mut self) -> Result<DocumentModel, ReadError> {
        self.read_while(|_| true)?;
        Ok(DocumentModel {
            blocks: self.document.finish(),
            metadata: self.info.metadata(),
            ..DocumentModel::default()
        })
    }

    /// The metadata, read up to the end of the `\info` group.
    pub fn metadata(mut self) -> Result<Metadata, ReadError> {
        self.read_while(|reader| !reader.info_read)?;
        Ok(self.info.metadata())
    }

    fn read_while(&mut self, go_on: impl Fn(&Self) -> bool) -> Result<(), ReadError> {
        while let Some(token) = self.tokens.next().filter(|_| go_on(self)) {
            self.token(token?)?;
        }
        self.flush();
        Ok(())
    }

    fn token(&mut self, token: Token) -> Result<(), ReadError> {
        match token {
            Token::Text(bytes) => self.text(bytes),
            Token::Bin(data) if self.state.destination == Destination::Picture => {
                self.picture.binary(data)
            }
            Token::Hex(byte) => self.text(&[byte]),
            Token::Symbol(byte @ (b'{' | b'}' | b'\\')) => self.pending.push(byte),
            _ => return self.control(token),
        }
        Ok(())
    }

    /// A token that ends the text before it.
    fn control(&mut self, token: Token) -> Result<(), ReadError> {
        self.flush();
        match token {
            Token::Open => return self.open(),
            Token::Close => self.close(),
            Token::Word { name, param } => self.word(name, param),
            Token::Symbol(symbol) => self.word(&char::from(symbol).to_string(), None),
            _ => {}
        }
        Ok(())
    }

    /// Text bytes, past the fallback of a `\uN`.
    fn text(&mut self, bytes: &[u8]) {
        if self.state.destination == Destination::Picture {
            return self.picture.hex(bytes);
        }
        let skipped = self.skip.min(bytes.len());
        self.skip -= skipped;
        self.pending.extend_from_slice(&bytes[skipped..]);
    }

    /// A group starts: past [`MAX_DEPTH`] levels, the file is not read.
    fn open(&mut self) -> Result<(), ReadError> {
        if self.stack.len() == MAX_DEPTH {
            return Err(ReadError::Failed("groups nested too deep".into()));
        }
        self.stack.push(self.state.clone());
        Ok(())
    }

    /// Sends decoded `text` to the destination of the group.
    pub(super) fn emit(&mut self, text: &str) {
        match self.state.destination {
            Destination::StyleSheet => return self.style_name(text),
            Destination::PropertyName => return self.picture.property.push_str(text),
            Destination::PropertyValue => return self.property_value(text),
            Destination::FieldInstruction => return self.instruction(text),
            Destination::InfoText(field) => return self.info.text(field, text),
            _ => {}
        }
        let lone_high = self.high.take().map(|_| '\u{FFFD}');
        let text = &format!("{}{text}", lone_high.map(String::from).unwrap_or_default());
        if text.is_empty() {
            return;
        }
        if self.state.destination == Destination::Body {
            self.document.text(text, self.state.emphasis);
        }
    }

    fn close(&mut self) {
        self.skip = 0;
        let Some(state) = self.stack.pop() else {
            return;
        };
        let picture_ends = self.state.destination == Destination::Picture
            && state.destination != Destination::Picture;
        let field_ends = self.state.fields > state.fields;
        self.info_read |=
            self.state.destination == Destination::Info && state.destination != Destination::Info;
        self.state = state;
        if field_ends {
            self.end_field();
        }
        if !picture_ends {
            return;
        }
        if let Some(image) = self.picture.take() {
            self.document.image(image);
        }
    }

    fn instruction(&mut self, text: &str) {
        if let Some(field) = self.fields.last_mut() {
            field.instruction.push_str(text);
        }
    }

    fn end_field(&mut self) {
        if self.fields.pop().is_some_and(|field| field.link) {
            self.document.end_link();
        }
    }

    /// The value of a picture property: `wzDescription` is its alt text.
    fn property_value(&mut self, text: &str) {
        if self.picture.property.trim() == "wzDescription" {
            self.picture.alt.push_str(text);
        }
    }

    /// Decodes the pending bytes and sends their text on.
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let font = self.state.font.and_then(|font| self.fonts.get(&font));
        let encoding = font.copied().unwrap_or(self.encoding);
        let (text, _) = encoding.decode_without_bom_handling(&self.pending);
        let text = text.into_owned();
        self.emit(&text);
        self.pending.clear();
    }
}
