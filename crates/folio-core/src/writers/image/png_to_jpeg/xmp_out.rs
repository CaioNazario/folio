//! The XMP packet as an `APP1` segment of the JPEG written.

const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
/// The most a segment payload holds: its 16-bit length counts itself.
pub(super) const MAX_PAYLOAD: usize = 65533;

/// `jpeg` with `xmp` as an `APP1` after the application segments the encoder writes;
/// unchanged when the packet does not fit in one segment.
pub(super) fn insert_xmp(jpeg: Vec<u8>, xmp: &[u8]) -> Vec<u8> {
    let length = XMP_HEADER.len() + xmp.len();
    let Some(at) = after_app_segments(&jpeg) else {
        return jpeg;
    };
    if length > MAX_PAYLOAD {
        return jpeg;
    }
    let mut segment = vec![0xff, 0xe1];
    segment.extend(((length + 2) as u16).to_be_bytes());
    segment.extend(XMP_HEADER);
    segment.extend(xmp);
    let mut out = jpeg;
    out.splice(at..at, segment);
    out
}

/// Where the application segments (`APP0` to `APP15`) right after the SOI
/// end: the XMP goes after the EXIF `APP1`, so readers that look only at
/// the first `APP1` still find the EXIF.
fn after_app_segments(jpeg: &[u8]) -> Option<usize> {
    let mut at = 2;
    while matches!(jpeg.get(at..at + 2), Some([0xff, 0xe0..=0xef])) {
        let length = u16::from_be_bytes([*jpeg.get(at + 2)?, *jpeg.get(at + 3)?]);
        at += 2 + usize::from(length);
    }
    (at > 2).then_some(at)
}
