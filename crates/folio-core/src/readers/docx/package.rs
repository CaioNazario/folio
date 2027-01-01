//! The parts of a DOCX package (a ZIP), read as XML trees.

use std::io::{BufReader, Cursor, Read};

use zip::ZipArchive;
use zip::read::ZipFile;
use zip::result::ZipError;

use super::xml::{self, Element};
use crate::readers::ReadError;

pub struct Package<'a> {
    zip: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> Package<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self, ReadError> {
        let zip = ZipArchive::new(Cursor::new(bytes)).map_err(failed)?;
        Ok(Self { zip })
    }

    /// The part `name` as an XML tree; failing when it is missing.
    #[cfg(test)]
    pub fn xml(&mut self, name: &str) -> Result<Element, ReadError> {
        self.xml_within(name, usize::MAX)
    }

    /// The part `name` as an XML tree, failing when it is missing or has more
    /// than `max_nodes` nodes.
    pub fn xml_within(&mut self, name: &str, max_nodes: usize) -> Result<Element, ReadError> {
        self.optional_xml_within(name, max_nodes)?
            .ok_or_else(|| ReadError::Failed(format!("missing part {name}")))
    }

    /// The part `name` to read in sequence, without holding it whole; failing
    /// when it is missing.
    pub fn stream(
        &mut self,
        name: &str,
    ) -> Result<BufReader<ZipFile<'_, Cursor<&'a [u8]>>>, ReadError> {
        let file = self.zip.by_name(name).map_err(failed)?;
        Ok(BufReader::new(file))
    }

    /// The part `name` as an XML tree, or `None` when it is missing.
    #[cfg(test)]
    pub fn optional_xml(&mut self, name: &str) -> Result<Option<Element>, ReadError> {
        self.optional_xml_within(name, usize::MAX)
    }

    /// The part `name` as an XML tree, or `None` when it is missing; failing
    /// past `max_nodes` nodes.
    pub fn optional_xml_within(
        &mut self,
        name: &str,
        max_nodes: usize,
    ) -> Result<Option<Element>, ReadError> {
        let text = self.optional_text(name)?;
        text.map(|text| xml::parse_within(&text, max_nodes))
            .transpose()
    }

    /// [`Self::optional_xml_within`], cut short at the limit instead of
    /// failing ([`xml::parse_head`]).
    pub fn optional_xml_head(
        &mut self,
        name: &str,
        max_nodes: usize,
    ) -> Result<Option<Element>, ReadError> {
        let text = self.optional_text(name)?;
        text.map(|text| xml::parse_head(&text, max_nodes))
            .transpose()
    }

    fn optional_text(&mut self, name: &str) -> Result<Option<String>, ReadError> {
        let bytes = self.bytes(name)?;
        bytes.map(String::from_utf8).transpose().map_err(failed)
    }

    /// The raw bytes of the part `name`, or `None` when it is missing.
    pub fn bytes(&mut self, name: &str) -> Result<Option<Vec<u8>>, ReadError> {
        let mut file = match self.zip.by_name(name) {
            Ok(file) => file,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(failed(error)),
        };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(failed)?;
        Ok(Some(bytes))
    }
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}
