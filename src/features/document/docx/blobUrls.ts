// docx-preview serves the package's images, fonts and list bullets as blob:
// URLs and never revokes them: each one keeps its bytes alive until the
// page unloads, which in the app is only when it closes (specs/07-reader.md,
// "DOCX"). They live in the host's <img> attributes and <style> text.

// A blob: URL ends at a quote, a parenthesis, an entity or a space.
const BLOB_URL = /blob:[^"'()&\s]+/g

/** Every blob: URL the rendered DOCX in `host` refers to. */
export function blobUrlsIn(host: HTMLElement): string[] {
  return [...new Set(host.innerHTML.match(BLOB_URL) ?? [])]
}

/** Frees the bytes behind every blob: URL in `host`. */
export function revokeBlobUrls(host: HTMLElement) {
  blobUrlsIn(host).forEach((url) => URL.revokeObjectURL(url))
}
