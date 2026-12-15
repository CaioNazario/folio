import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { Document } from "@/lib/bindings/Document";
import type { DirEntry } from "@/lib/bindings/DirEntry";
import type { DisplayText } from "@/lib/bindings/DisplayText";
import type { Format } from "@/lib/bindings/Format";
import type { ImportReport } from "@/lib/bindings/ImportReport";
import type { InboxDocument } from "@/lib/bindings/InboxDocument";
import type { MarkdownContent } from "@/lib/bindings/MarkdownContent";
import type { RelativePath } from "@/lib/bindings/RelativePath";
import { guardPicker } from "@/lib/pickerError";

// Wrappers of the inbox commands (specs/09-entrada.md). `fileName` is the
// raw bytes of the file name, as the listing gives it.

export function getInboxDir(): Promise<string> {
  return invoke<string>("get_inbox_dir");
}

export function isInboxHidden(): Promise<boolean> {
  return invoke<boolean>("is_inbox_hidden");
}

export function setInboxDir(dir: string): Promise<void> {
  return invoke("set_inbox_dir", { dir });
}

// The extensions of each format the core recognizes (spec 04). Keyed by
// Format, so a format added in Rust fails tsc until it is listed here.
const EXTENSIONS: Record<Format, string[]> = {
  pdf: ["pdf"],
  docx: ["docx"],
  md: ["md", "markdown"],
  txt: ["txt"],
  csv: ["csv", "tsv"],
  jpeg: ["jpg", "jpeg"],
  png: ["png"],
  xlsx: ["xlsx"],
  ods: ["ods"],
  epub: ["epub"],
  rtf: ["rtf"],
  odt: ["odt"],
};

// System file picker of the import: several files, every format; empty when
// cancelled (specs/09-entrada.md, "Importação").
export async function pickImportFiles(filterName: string): Promise<string[]> {
  const extensions = Object.values(EXTENSIONS).flat();
  const chosen = await guardPicker(() => open({ multiple: true, filters: [{ name: filterName, extensions }] }));
  return Array.isArray(chosen) ? chosen : [];
}

/** Where files were dropped on the window, in physical pixels. */
export type DropPoint = { x: number; y: number };

// Files dropped from the file manager onto the window (Tauri's drag-drop).
export function onFilesDropped(handler: (paths: string[], point: DropPoint) => void): Promise<UnlistenFn> {
  return listen<{ paths: string[]; position: DropPoint }>("tauri://drag-drop", ({ payload }) =>
    handler(payload.paths, payload.position),
  );
}

// System folder picker for "Trocar pasta", opened by the Rust side, which
// grants the folder to `setInboxDir` (the backend refuses any other path);
// null when cancelled.
export function pickInboxDir(): Promise<string | null> {
  return guardPicker(() => invoke<string | null>("pick_inbox_dir"));
}

// Lists the inbox and starts the live watch: changes arrive as `inbox` events.
export function listInbox(): Promise<InboxDocument[]> {
  return invoke<InboxDocument[]>("list_inbox");
}

export function moveFromInbox(
  fileName: number[],
  dest: RelativePath,
): Promise<Document> {
  return invoke<Document>("move_from_inbox", { fileName, dest });
}

export function importDocuments(
  sources: string[],
  dest: RelativePath,
): Promise<ImportReport> {
  return invoke<ImportReport>("import_documents", { sources, dest });
}

export function trashFromInbox(fileName: number[]): Promise<void> {
  return invoke("trash_from_inbox", { fileName });
}

// Every project and folder, parents first, for the destination dropdown.
export function getDestinations(): Promise<DirEntry[]> {
  return invoke<DirEntry[]>("get_destinations");
}

export function getLastDestination(): Promise<RelativePath | null> {
  return invoke<RelativePath | null>("get_last_destination");
}

export function getInboxTextContent(fileName: number[]): Promise<DisplayText> {
  return invoke<DisplayText>("get_inbox_text_content", { fileName });
}

export function getInboxMarkdownContent(
  fileName: number[],
): Promise<MarkdownContent> {
  return invoke<MarkdownContent>("get_inbox_markdown_content", { fileName });
}

export function getInboxDocumentBytes(
  fileName: number[],
  password: string | null = null,
): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("get_inbox_document_bytes", { fileName, password });
}

export function onInboxChanged(
  handler: (docs: InboxDocument[]) => void,
): Promise<UnlistenFn> {
  return listen<InboxDocument[]>("inbox", (event) => handler(event.payload));
}

// Opens the file manager with the file selected (specs/10-compartilhamento.md).
export function showInboxFileInFolder(fileName: number[]): Promise<void> {
  return invoke("show_inbox_file_in_folder", { fileName });
}

type AndroidBridge = { takeOpened(): string | null };

// The file another app asked the Folio to open, handed over once by the
// Android activity (specs/09-entrada.md, "Abrir com o Folio (Android)");
// null elsewhere or when there is none.
export function takeOpenedFile(): string | null {
  const bridge = (window as { FolioAndroid?: AndroidBridge }).FolioAndroid;
  return bridge?.takeOpened() ?? null;
}

// With the Folio already open, the activity says a file arrived.
export function onFileOpened(handler: () => void): () => void {
  window.addEventListener("folio-open", handler);
  return () => window.removeEventListener("folio-open", handler);
}

// Copies the opened file into the root of the workspace.
export function receiveOpened(uri: string): Promise<Document> {
  return invoke<Document>("receive_opened", { uri });
}
