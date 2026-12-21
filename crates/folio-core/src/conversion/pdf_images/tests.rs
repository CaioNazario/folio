use std::fs;

use super::super::{Control, Converted, Stage};
use super::render;
use crate::Error;
use crate::Result;
use crate::documents::Format;
use crate::documents::test_docs::write_doc;
use crate::readers::test_pdf::{pdf, pdf_with_info, pdf_with_page_sizes, pdf_with_password, text};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn convert(workspace: &Workspace, name: &str, bytes: &[u8], target: Format) -> Result<Converted> {
    let path = write_doc(workspace, name, bytes);
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    workspace.convert_output(id, target, None, &Control::silent())
}

fn names_in(workspace: &Workspace, dir: &str) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(workspace.root().join(dir))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn pages(count: usize) -> Vec<Vec<crate::readers::test_pdf::Text>> {
    (1..=count)
        .map(|n| vec![text(&format!("Pagina {n}"), 72.0, 700.0)])
        .collect()
}

#[test]
fn one_page_pdf_creates_folder_with_one_image() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    let converted = convert(&workspace, "Trabalho.pdf", &pdf(&pages(1)), Format::Png).unwrap();

    assert_eq!(converted.folder.unwrap().display(), "Trabalho");
    assert_eq!(names_in(&workspace, "Trabalho"), ["Trabalho-01.png"]);
}

fn sized(workspace: &Workspace, name: &str, sizes: &[(f64, f64)], target: Format) -> Converted {
    convert(workspace, name, &pdf_with_page_sizes(sizes), target).unwrap()
}

fn read(workspace: &Workspace, path: &str) -> Vec<u8> {
    fs::read(workspace.root().join(path)).unwrap()
}

fn png_of(bytes: &[u8]) -> (png::Info<'static>, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    (reader.info().to_owned(), pixels)
}

fn size_of(workspace: &Workspace, path: &str) -> (u32, u32) {
    let info = png_of(&read(workspace, path)).0;
    (info.width, info.height)
}

#[test]
fn every_page_becomes_an_image_in_order() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let sizes = [(73.0, 73.0), (145.0, 73.0), (217.0, 73.0)];

    sized(&workspace, "Trabalho.pdf", &sizes, Format::Png);

    let names = ["Trabalho-01.png", "Trabalho-02.png", "Trabalho-03.png"];
    assert_eq!(names_in(&workspace, "Trabalho"), names);
    let widths: Vec<u32> = names
        .iter()
        .map(|name| size_of(&workspace, &format!("Trabalho/{name}")).0)
        .collect();
    assert_eq!(widths, [304, 604, 904]);
}

#[test]
fn pages_render_at_300_dpi() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "A4.pdf", &[(595.0, 842.0)], Format::Png);

    assert_eq!(size_of(&workspace, "A4/A4-01.png"), (2479, 3508));
}

#[test]
fn fit_scale_keeps_300_dpi_for_a_page_that_fits() {
    assert_eq!(render::fit_scale(595.0, 842.0), 300.0 / 72.0);
}

#[test]
fn page_above_100_megapixels_renders_at_largest_fitting_resolution() {
    let scale = render::fit_scale(3000.0, 3000.0);

    let pixels = (3000.0 * scale).floor() * (3000.0 * scale).floor();
    assert!(pixels <= 100_000_000.0, "{pixels} pixels");
    assert!(pixels > 99_900_000.0, "{pixels} pixels");
}

#[test]
fn page_with_a_side_above_65535_pixels_renders_at_largest_fitting_resolution() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "Longa.pdf", &[(10.0, 16000.0)], Format::Png);

    let (width, height) = size_of(&workspace, "Longa/Longa-01.png");
    assert_eq!((width, height), (40, 65_528));
}

#[test]
fn background_is_opaque_white() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "Fundo.pdf", &[(72.0, 72.0)], Format::Png);

    let (info, pixels) = png_of(&read(&workspace, "Fundo/Fundo-01.png"));
    assert_eq!(info.color_type, png::ColorType::Rgb);
    assert_eq!(&pixels[..3], [255, 255, 255]);
    let corner = (info.height as usize - 5) * info.width as usize * 3 + 5 * 3;
    assert_eq!(&pixels[corner..corner + 3], [0, 0, 0]);
}

/// The quantization values and the sampling factors of a JPEG.
fn jpeg_tables(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (mut quant, mut sampling) = (Vec::new(), Vec::new());
    let mut at = 2;
    while at + 4 <= bytes.len() && bytes[at] == 0xff {
        let marker = bytes[at + 1];
        let length = usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]));
        let body = &bytes[at + 4..at + 2 + length];
        match marker {
            0xdb => quant.extend(&body[1..]),
            0xc0 => sampling = body[6..].chunks(3).map(|c| c[1]).collect(),
            0xda => break,
            _ => {}
        }
        at += 2 + length;
    }
    (quant, sampling)
}

#[test]
fn jpg_pages_use_quality_100_and_444_sampling() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "Foto.pdf", &[(72.0, 72.0)], Format::Jpeg);

    let (quant, sampling) = jpeg_tables(&read(&workspace, "Foto/Foto-01.jpg"));
    assert!(quant.iter().all(|value| *value == 1), "{quant:?}");
    assert_eq!(sampling, [0x11, 0x11, 0x11]);
}

const INFO: &str = "/Title (Relatorio) /Author (Ana) /CreationDate (D:20240501102030Z)";

fn converted_with_info(workspace: &Workspace, target: Format) {
    let bytes = pdf_with_info(&pages(1), INFO);
    convert(workspace, "Doc.pdf", &bytes, target).unwrap();
}

fn text_chunks(info: &png::Info) -> Vec<(String, String)> {
    info.uncompressed_latin1_text
        .iter()
        .map(|c| (c.keyword.clone(), c.text.clone()))
        .collect()
}

#[test]
fn png_pages_get_title_author_and_date_of_pdf() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    converted_with_info(&workspace, Format::Png);

    let (info, _) = png_of(&read(&workspace, "Doc/Doc-01.png"));
    let texts = text_chunks(&info);
    let has = |key: &str, value: &str| texts.contains(&(key.to_string(), value.to_string()));
    assert!(has("Title", "Relatorio"), "{texts:?}");
    assert!(has("Author", "Ana"), "{texts:?}");
    assert!(has("Creation Time", "2024-05-01T10:20:30"), "{texts:?}");
}

#[test]
fn jpeg_pages_get_title_author_and_date_of_pdf() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    converted_with_info(&workspace, Format::Jpeg);

    let bytes = read(&workspace, "Doc/Doc-01.jpg");
    let exif = exif::Reader::new()
        .read_from_container(&mut std::io::Cursor::new(&bytes))
        .unwrap();
    let field = |tag| {
        exif.get_field(tag, exif::In::PRIMARY)
            .unwrap()
            .display_value()
            .to_string()
    };
    assert_eq!(field(exif::Tag::ImageDescription), "\"Relatorio\"");
    assert_eq!(field(exif::Tag::Artist), "\"Ana\"");
    assert_eq!(field(exif::Tag::DateTimeOriginal), "2024-05-01 10:20:30");
}

#[test]
fn png_declares_the_density_used() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "Normal.pdf", &[(72.0, 72.0)], Format::Png);
    sized(&workspace, "Longa.pdf", &[(10.0, 16000.0)], Format::Png);

    let ppm = |path| png_of(&read(&workspace, path)).0.pixel_dims.unwrap().xppu;
    assert_eq!(ppm("Normal/Normal-01.png"), 11_811);
    assert_eq!(ppm("Longa/Longa-01.png"), 11_609);
}

#[test]
fn jpeg_declares_the_density_used() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    sized(&workspace, "Normal.pdf", &[(72.0, 72.0)], Format::Jpeg);

    let bytes = read(&workspace, "Normal/Normal-01.jpg");
    let at = bytes.windows(5).position(|w| w == b"JFIF\0").unwrap() + 7;
    let density = u16::from_be_bytes([bytes[at + 1], bytes[at + 2]]);
    assert_eq!((bytes[at], density), (1, 300));
}

#[test]
fn progress_reports_fraction_of_pages() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = seen.clone();
    let control = Control::new(move |progress| sink.lock().unwrap().push(progress));
    let path = write_doc(&workspace, "P.pdf", &pdf(&pages(4)));
    let id = workspace.index_file(&path).unwrap().unwrap().id;

    workspace
        .convert_output(id, Format::Png, None, &control)
        .unwrap();

    let writing: Vec<f64> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|p| p.stage == Stage::Writing)
        .filter_map(|p| p.fraction)
        .collect();
    assert_eq!(writing, [0.0, 0.25, 0.5, 0.75, 1.0]);
}

#[test]
fn cancel_between_pages_leaves_no_folder() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let slot = std::sync::Arc::new(std::sync::OnceLock::<std::sync::Weak<Control>>::new());
    let me = slot.clone();
    let reported = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = reported.clone();
    let control = std::sync::Arc::new(Control::new(move |progress| {
        log.lock().unwrap().extend(progress.fraction);
        let control = me.get().and_then(std::sync::Weak::upgrade);
        if progress.fraction.is_some_and(|f| f >= 0.5) {
            control.inspect(|control| control.cancel());
        }
    }));
    slot.set(std::sync::Arc::downgrade(&control)).unwrap();
    let path = write_doc(&workspace, "C.pdf", &pdf(&pages(4)));
    let id = workspace.index_file(&path).unwrap().unwrap().id;

    let result = workspace.convert_output(id, Format::Png, None, &control);

    assert!(matches!(result, Err(Error::ConversionCancelled(_))));
    assert!(!workspace.root().join("C").exists());
    assert_eq!(*reported.lock().unwrap(), [0.0, 0.25, 0.5]);
}

#[test]
fn protected_pdf_requires_password() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = pdf_with_password(&pages(1), "segredo", "dono");
    let path = write_doc(&workspace, "S.pdf", &bytes);
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    let run = |password| workspace.convert_output(id, Format::Png, password, &Control::silent());

    assert!(matches!(run(None), Err(Error::PasswordRequired(_))));
    assert!(matches!(run(Some("errada")), Err(Error::WrongPassword(_))));
    assert_eq!(run(Some("segredo")).unwrap().folder.unwrap().display(), "S");
    assert_eq!(names_in(&workspace, "S"), ["S-01.png"]);
}

/// Spec 08 criterion: "Um PDF de 30 páginas vira uma pasta com 30 imagens
/// a 300 dpi, em ordem."
#[test]
fn many_page_pdf_keeps_every_page_at_300_dpi_in_order() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let sizes: Vec<(f64, f64)> = (1..=30)
        .map(|n| (f64::from(n) * 72.0 + 1.0, 73.0))
        .collect();

    sized(&workspace, "Trinta.pdf", &sizes, Format::Png);

    let names = names_in(&workspace, "Trinta");
    assert_eq!(names.len(), 30);
    assert_eq!(
        (names[0].as_str(), names[29].as_str()),
        ("Trinta-01.png", "Trinta-30.png")
    );
    for (index, name) in names.iter().enumerate() {
        let (width, height) = size_of(&workspace, &format!("Trinta/{name}"));
        assert_eq!((width, height), (300 * (index as u32 + 1) + 4, 304));
    }
}

/// A sink that takes `room` bytes and then fails, as a full disk does.
struct FullDisk {
    room: usize,
}

impl std::io::Write for FullDisk {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.room == 0 {
            return Err(std::io::Error::other("disk full"));
        }
        let taken = bytes.len().min(self.room);
        self.room -= taken;
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn write_error_while_flushing_page_fails_conversion() {
    let image = super::render::Rendered {
        rgb: vec![255; 8 * 8 * 3],
        width: 8,
        height: 8,
        dpi: 300.0,
    };
    for target in [Format::Png, Format::Jpeg] {
        let result = super::write_image(FullDisk { room: 10 }, &image, &Default::default(), target);

        assert!(result.is_err(), "{target:?}");
    }
}

#[test]
fn pdf_creation_date_keeps_its_local_time() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let info = "/CreationDate (D:20240501102030-03'00')";

    convert(
        &workspace,
        "Doc.pdf",
        &pdf_with_info(&pages(1), info),
        Format::Png,
    )
    .unwrap();

    let (info, _) = png_of(&read(&workspace, "Doc/Doc-01.png"));
    let texts = text_chunks(&info);
    let date = (
        "Creation Time".to_string(),
        "2024-05-01T10:20:30".to_string(),
    );
    assert!(texts.contains(&date), "{texts:?}");
}

#[test]
fn page_that_rounds_to_zero_pixels_fails_without_rendering() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    let result = convert(
        &workspace,
        "Fina.pdf",
        &pdf_with_page_sizes(&[(1.0, 200_000.0)]),
        Format::Png,
    );

    assert!(matches!(result, Err(Error::ReadFailed(_))));
    assert!(!workspace.root().join("Fina").exists());
}

#[cfg(unix)]
#[test]
fn non_utf8_stem_names_files_like_the_folder() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let name = b"Rel\xe1torio.pdf".to_vec();
    let file = workspace.root().join(OsStr::from_bytes(&name));
    fs::write(file, pdf(&pages(1))).unwrap();
    let path = crate::paths::RelativePath::from_bytes(name).unwrap();
    let id = workspace.index_file(&path).unwrap().unwrap().id;

    workspace
        .convert_output(id, Format::Png, None, &Control::silent())
        .unwrap();

    let dir = workspace.root().join(OsStr::from_bytes(b"Rel\xe1torio"));
    let files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(files, [OsStr::from_bytes(b"Rel\xe1torio-01.png")]);
}
