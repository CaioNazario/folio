//! XLSX parts, matched by raw ZIP name with ASCII case folding and forward
//! slashes, like `calamine` (spec 12, "Aparência (XLSX)").

use std::collections::HashMap;
use std::io::{BufReader, Read, Seek};

use quick_xml::escape::unescape;
use quick_xml::events::BytesStart;
use zip::ZipArchive;
use zip::read::ZipFile;

use super::xlsx_xml::{Broken, Visitor, attribute, walk};

const OFFICE_DOCUMENT: &str = "/relationships/officeDocument";

/// ZIP entry names are compared without decoding their raw bytes.
pub fn normalized(name: &[u8]) -> Vec<u8> {
    name.iter()
        .map(|&byte| match byte {
            b'\\' => b'/',
            _ => byte.to_ascii_lowercase(),
        })
        .collect()
}

/// The ZIP of a package with its parts found by normalized name, which is
/// built once.
pub struct Package<'a, R: Read + Seek> {
    archive: &'a mut ZipArchive<R>,
    indexes: HashMap<Vec<u8>, usize>,
}

impl<'a, R: Read + Seek> Package<'a, R> {
    pub fn new(archive: &'a mut ZipArchive<R>) -> Self {
        let indexes = archive
            .file_names_raw()
            .enumerate()
            .map(|(index, name)| (normalized(name), index))
            .collect();
        Self { archive, indexes }
    }

    /// The part `name`, read forward.
    pub fn part(&mut self, name: &str) -> Option<BufReader<ZipFile<'_, R>>> {
        self.part_at(self.index(name)?)
    }

    /// The archive index of a part, shared by equivalent target names.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.indexes.get(&normalized(name.as_bytes())).copied()
    }

    pub fn part_at(&mut self, index: usize) -> Option<BufReader<ZipFile<'_, R>>> {
        self.archive.by_index(index).ok().map(BufReader::new)
    }

    /// The path of the workbook part, as the package relationships give it.
    pub fn workbook_path(&mut self) -> Option<String> {
        let mut target = OfficeDocument::default();
        walk(self.part("_rels/.rels")?, &mut target).ok()?;
        Some(calamine_path(&target.path?))
    }
}

/// The workbook path as `calamine` interprets it, with the default file name
/// for a directory target.
fn calamine_path(target: &str) -> String {
    let (folder, name) = target.split_at(target.rfind('/').map_or(0, |at| at + 1));
    let name = if name.is_empty() {
        "workbook.xml"
    } else {
        name
    };
    format!("{}{name}", folder.strip_prefix('/').unwrap_or(folder))
}

/// The path in the package of `target`, a target of the part at `source`:
/// `.` and `..` resolved, and `/` at the start meaning the package root.
pub fn path_of(source: &str, target: &str) -> String {
    let mut path: Vec<&str> = match target.starts_with('/') {
        true => Vec::new(),
        false => source.split('/').collect(),
    };
    path.pop();
    for step in target.split('/') {
        match step {
            ".." => {
                path.pop();
            }
            "" | "." => {}
            name => path.push(name),
        }
    }
    path.join("/")
}

/// The folder of `path`, with its closing `/`; empty for a part at the root.
pub fn folder_of(path: &str) -> &str {
    path.rfind('/').map_or("", |at| &path[..=at])
}

/// The path of the styles part of the workbook in `folder`: beside it, as
/// `calamine` reads it.
pub fn styles_path(folder: &str) -> String {
    format!("{folder}styles.xml")
}

#[derive(Default)]
struct OfficeDocument {
    path: Option<String>,
}

impl Visitor for OfficeDocument {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        let kind = attribute(element, "Type").unwrap_or_default();
        if element.local_name().as_ref() == "Relationship"
            && kind.ends_with(OFFICE_DOCUMENT)
            && let Some(target) = attribute(element, "Target")
        {
            self.path = Some(unescape(&target).map_err(|_| Broken)?.into_owned());
        }
        Ok(())
    }

    fn close(&mut self, _: &str) {}
}
