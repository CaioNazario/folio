# Changelog

All notable changes to Folio. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added

- Properties shows the language of DOCX, XLSX and PDF files that declare one.
- Choose the interface font and the reading font from the fonts installed on your system, with search, in a new menu at the bottom of the sidebar. "Default" brings back Cantarell and Literata.
- PDF documents convert to EPUB: a reflowable book that opens in Folio and in any reader, with the chapters, the nested table of contents and the page numbers of the PDF, its code blocks, lists with the numbers printed on the page, tables, formulas, images and drawings with their captions and the text inside them, its title, author and language, and the first page as its cover. Running heads and feet stay out of the text, and the words, paragraphs and code blocks that a line or a page cuts are whole again.
- PDF conversions recognize code set in a monospaced font and keep it as a code block, with its indentation, alignment and blank lines, instead of joining its lines into a paragraph.
- PDF conversions mark code in the middle of a sentence as inline code, with its bold and italic, also when it takes a whole line of the paragraph.
- Search the library from the Home: the text looks at title, author and subject, or only at the field you pick (title, author, subject, description, publisher or language), and the results keep the order and the grid or list you chose. Opening a document and coming back keeps the search.
- Filter the library from the Home by author, date, subject, language, format and project, with how many documents each value has. The date filter narrows by when the file was modified and by the publication or creation year. The filters add to the search, and "Clear" removes both.
- Scrolling a very large library stays fluid: dragging the scrollbar fast shows outlines of the documents instead of an empty area, and updates of the list wait for the scroll to stop.

### Changed

- Markdown, text and RTF documents are shown on a sheet of paper centered in the window, as tall as its text, with a fixed text size that the zoom scales together with the sheet and its margins. The whole area scrolls, so the scrollbar sits at the edge of the window instead of under the floating buttons, and a wide table or code block scrolls inside the sheet.
- The bar over a document is a single one: a new "Back" button, the name in the middle instead of the folder path, and the "Convert" and "More" menus, with "Convert" as an icon in a narrow window. PDF, Word and ODT documents have a page field in it: type a page to go there. Books show the chapter, a page field for the pages of the chapter, the reading options and the table of contents there; tables show the row count and the "First row is header" button, and images their dimensions. The toolbars over the document are gone, and the document takes the whole area under the bar, without the card around PDF, Word, ODT, Markdown and text.
- The zoom and full screen buttons now float over the bottom right corner of the document instead of sitting in its toolbar, and the zoom level shows for a moment when it changes.
- The Home is now the library: a grid with every document of the workspace, with cover, author, format and reading progress or year, opened from the new All documents row of the sidebar. It switches between the grid and a list with the subjects, and the choice is remembered; it is ordered by recents, title, author or year. The last three documents you opened come first, under Continue reading, with their progress and when you opened them. It replaces the action cards, the project cards, the previous list of recent documents and the Recents page. In the sidebar, favorites, recent documents and search results show the cover of each document, and switching between grid and list no longer loads the covers again.
- The interface is set in Cantarell and the reading in Literata, both shipped with the app, with a new type scale. The monospaced font is used only for code inside documents.
- Both themes have new colors: a sidebar in its own tone and cards told apart by their background and border instead of a shadow. The row focused by the keyboard in the sidebar has an outline.
- Buttons, fields, menus, dialogs and notices have a new shape, every item of the menus has an icon, and keyboard focus is an outline. The format of a file is plain colored text.
- The sidebar is wider, with taller rows and the logo set in Literata. The theme and the language are chosen from menus in the footer, and recent documents no longer show when they were opened there.
- The collapsed sidebar leaves the window entirely, and a button in the header of each view brings it back. In a window up to 860px wide it starts collapsed and opens over the content.
- The home, the inbox and the trash share a wider column. The rows of the inbox light up under the pointer, and on a phone the details of each item go below its name.
- Table columns without a width in the file are sized by their widest text as it appears, measured in the font of the table, and follow a change of language unless they were dragged. A width from an XLSX file counts the digits of the new font.

### Fixed

- In full screen, a click on a table or a book now hides the header, like on the other formats.
- `Esc` that closes a dialog, or a menu of an Inbox preview, no longer leaves full screen too, and the header stays while one of those menus is open.
- Entering or leaving full screen no longer loses the keyboard focus: it goes to the document.
- In full screen on Android, the tap on the top of the screen no longer hides the header it has just shown, and the back button with a dialog open closes only the dialog.
- A Word document keeps the point you were reading inside the page when you zoom or resize the window, instead of jumping to the top of the page.
- On Android, the back button in the trash goes to the Home instead of minimizing the app.
- The page keys pressed in the open table of contents of an EPUB book no longer turn the page behind it.
- Turning the "First row is header" button of a table on or off from the keyboard no longer loses the focus.
- Files and folders added, changed or removed outside Folio while it is open now show up in the sidebar tree when you come back to the window or expand a folder, instead of only after reopening the workspace.
- A deleted folder now leaves the favorites at once, and a new folder with the same name no longer inherits its favorite or icon. Restoring the folder from the trash brings both back.
- An image that cannot be opened at that moment is no longer recorded as having no details: the library and Properties read it again later.
- Renaming a folder while the workspace was being scanned could leave its documents at the old path.
- A title, author, date or tag of a Markdown front matter written as a number or a boolean, such as `title: 1984`, is no longer lost.
- A small Markdown file with formatting, quotes or front matter nested hundreds of levels deep no longer crashes the app when its data is read or when it is converted to a format other than PDF. Past 64 levels the text of the body is kept without the markup, and the front matter gives no metadata.
- A small Markdown file whose front matter repeats a long text through aliases or long tags, or nests keys inside keys, no longer takes all the memory and crashes the app. A front matter that repeats more than 1 MiB through anchors, aliases and tags gives no metadata, and a key that is a list or a map is ignored. Numbers and booleans used as top-level keys are now kept instead of overwriting each other under an empty name.
- Turning the page, resizing or zooming while the previous chapter of an EPUB book is still loading no longer changes where it opens.
- Pressing next or previous twice at the edge of an EPUB chapter, before the neighbour chapter is on the screen, no longer skips a chapter.
- The trash shows the format of every document, not only of PDF, DOCX, Markdown and plain text files.
- On Android, the buttons of the first run have the touch height of the rest of the app.
- Images of an EPUB book keep the size and the style the book gives them.
- Switching an EPUB book from pages to scrolling past its first page no longer leaves the text shifted out of view.
- Opening a collapsed text of an EPUB book no longer turns the page nor loses the place, and the page count follows it.
- Memory taken by a document's images and fonts is now released once its PDF is generated, instead of staying in use until the next one.
- Reopening a PDF or ODT document, for example after going back to the Home, shows it again instead of turning the whole window black.
- Closing a PDF or ODT document now releases the memory of its drawn pages right away.
- Opening a document, in the reader or in the inbox preview, now gives the memory used to read it back to the system.
- Leaving a book or a spreadsheet before it finishes opening no longer keeps it held in memory.
- Markdown files made by a conversion now fence every code block; a block without a language used to be indented instead.
- A conversion that crashes is now reported as failed, and the conversions waiting behind it go on; the queue used to stop until the app was restarted.
- Images and fonts of a document are released from memory also when writing its PDF crashes.
- PDF conversions no longer split a paragraph or a code block, or take a line for a heading, because its letters are condensed, expanded or in a font the file does not embed.
- PDF conversions no longer write twice the text a PDF fills and outlines to look bold.
- PDF conversions no longer split a list item or a footnote whose bullet or number is set in another size than its text.
- PDF conversions no longer break words where a PDF writes a letter over a space that does not show on the page.
- PDF conversions no longer set whole pages in bold when a PDF declares thick strokes for a font whose name says it is regular or italic.
- PDF conversions no longer join paragraphs that the PDF tells apart only by the indent of the first line or by a slightly wider gap.
- PDF conversions no longer turn every line into a paragraph when the PDF sets its text with wide line spacing.
- PDF conversions no longer join the entries of a glossary into one paragraph when each one starts with its term in bold.
- PDF conversions no longer include text and images that a PDF draws wholly outside its visible page, such as print shop marks.
- PDF conversions no longer glue together two texts of a line when the PDF draws the one on the right first, such as a page number and the title of its page.
- Renaming or moving a document to the name of one that had been deleted no longer loses its favorite, its place in the recent documents and its conversion links, and the deleted one still gets them back when restored from the trash.
- A folder renamed, created or restored in Folio while the workspace was being scanned no longer has its documents hidden until the next scan.
- A folder deleted, or replaced by a file, while the workspace was being scanned no longer stops the scan.
- A file that cannot be read, or a leftover temporary file that cannot be removed, no longer stops the scan.
- A workspace on a disk that was unmounted, or that returns read errors, no longer has its documents hidden nor its favorite folders and icons removed.
- A folder that cannot be read, such as `lost+found`, no longer stops the scan, and the documents, favorites and icons Folio already knew there are kept.
- Deleting a folder now removes its documents from the lists at once; restoring it after another folder took its name no longer loses their favorites and links.
- A named pipe or other special file with a document extension no longer hangs the workspace scan.
- A folder that answers with a disk error, such as a broken mount, is now skipped and what was known about it is kept, instead of stopping the whole scan.
- A document renamed outside Folio to a name that is not a document, such as `Note.md.bak`, no longer stays in the library, including one kept there by an earlier version.
- Security: deleting a folder or a document reached through a link that leads outside the workspace is now refused, instead of moving what is outside to the Folio trash; moving such a document is refused too.
- Restoring a folder with a subfolder that cannot be read no longer stops halfway, and its documents come back with their favorites and links.
- Renaming or moving something in Folio into a name that was just freed outside it no longer loses the favorites and links of what was there.
- A single file that answers with a disk error no longer stops the workspace scan.
- Shortcuts in a folder that can be listed but not entered stay in the library.
- Restoring a folder no longer lists documents that had already left it before it was deleted.
- Renaming a document to a name starting with `~$`, which made it disappear from the library, is now refused.
- Restoring a folder no longer lists the documents of another workspace inside it.
- Tags, dates, titles and authors written in a Markdown front matter are no longer lost or changed, and blank tags and unnamed fields no longer show up.

### Security

- A small EPUB, DOCX, ODT or spreadsheet built to blow up in memory (millions of elements, repeated text, styles or keywords, and in an EPUB also parts that inflate far past their size or huge lists of chapter paths) can no longer exhaust it when the library reads its details or cover. An ODT paragraph cut by thousands of frames can no longer do it when opened or converted either.
- Opening a small ODT, or converting a small DOCX or ODT, built with millions of XML elements can no longer take all the memory. Such a file now fails to open or convert.
- A small EPUB with a huge manifest, long `fallback` chains or the same page listed over and over can no longer stall the reading of details in the background for minutes, and reading a book with a very large package takes less memory.
- The `zbus` and `zvariant` dependencies were updated to 5.19.3 and 5.15.3, which fixes published security advisories (RUSTSEC-2026-0724, RUSTSEC-2026-0740, RUSTSEC-2026-0741, RUSTSEC-2026-0752).
- The `ammonia` dependency was updated to 4.2.9, which fixes a published security advisory (RUSTSEC-2026-0756).

## [0.7.0] - 2026-12-21

### Added

- PDF documents convert to PNG and JPG: a folder with one image per page, in order, at 300 dpi over an opaque white background (a page above 100 megapixels is rendered at the largest resolution that fits), with the title, author and date of the PDF in each image. JPG uses quality 100 with no color subsampling.
- XLSX workbooks convert to CSV, the first conversion that makes a folder: one CSV per sheet with cells (hidden ones included), named by position and sheet name, UTF-8 with BOM and CRLF, with every digit of the numbers, dates in ISO 8601 and long text uncut. A sheet above 5 million cells fails the whole conversion, with no folder left behind.
- ODT documents convert to PDF, with the same PDF the Reader shows (an empty ODT becomes a blank page), and to MD and TXT, with images going to the `{name}.assets/` folder of the MD.
- JPG images convert to PNG: the decoded pixels (the JPEG artifacts stay), the whole EXIF (location included), the XMP, the color profile, and the title, author and date as PNG text.
- PNG images convert to JPG with the least loss the format allows: quality 100, no color subsampling, transparency over white, 16 bits per channel reduced to 8, the whole EXIF, the XMP, the color profile, and the title, author and date from the PNG text as EXIF fields.
- JPG and PNG images convert to PDF: one page the size of the image (from the density it declares, 1 pixel = 1 point without one, scaled down above the 14400 point PDF limit), the whole image with no margin and no recompression (the JPEG goes in as it is, the PNG keeps its bit depth and color profile), the EXIF orientation applied by a rotation or mirroring of the image on the page, and the title, author and date as PDF metadata; the rest of the EXIF is lost.

## [0.6.1] - 2026-12-19

### Changed

- Dependencies updated, among them the PDF library that reads text and fonts for conversion.

## [0.6.0] - 2026-12-19

### Added

- Open ODT text documents in the reader and in the inbox preview as pages that keep the document's layout: page size, margins, headers and footers, paragraph spacing, lists, tables and images. They have the same page navigation, zoom and fullscreen as PDF, and reopen on the page where the reading stopped. They appear in the sidebar, search, favorites, recents and inbox with a yellow format chip, and Android offers Folio to open them. A password-protected ODT is recognized but does not open.
- Show the look of XLSX cells in the reader: bold, italic, alignment, relative font size and read-only check boxes, also on the first row when it is the fixed header, column widths from the file and a mark on the row number of the header rows of Excel tables.
- Arch Linux package (`.pkg.tar.zst`), installed with a `curl` command from the latest release.

### Changed

- An XLSX whose styles cannot be read opens with its values only instead of failing to open; its dates then show as numbers.

### Fixed

- Keep XLSX cell formatting with its value when rows or cells omit coordinates, and read widths and table headers from the correct worksheet part.

## [0.5.0] - 2026-12-13

### Added

- One-command install on Linux: `curl -fsSL https://raw.githubusercontent.com/CaioNazario/folio/main/install.sh | bash` downloads the source of the latest release, builds it and installs Folio for the current user, the same as `./install.sh` from a clone.

### Changed

- The home subtitle now reads "Read and convert locally on this device.", which fits the phone as well as the computer.
- The home list of recent documents is now called "Where you left off", is narrower and centered, and scrolls inside its card, so the home keeps its size however many documents you have opened.
- On a narrow desktop window, such as one tiled next to another, the sidebar collapses by itself and comes back when the window widens.
- The margins of the home, the inbox and the trash grow and shrink with the window instead of jumping between two sizes.
- In paginated EPUBs, swiping two fingers sideways on a touchpad turns the page.
- A project card on the home opens the project in the sidebar even when the sidebar is out of sight: it shows the Android drawer or brings back the collapsed desktop sidebar.
- On Android, the sidebar drawer follows your finger: swipe right from near the left edge to open it, and left to close it.
- On Android, the top bar has a little more room below the status bar, and fullscreen reading keeps a band under the camera so no text of any format scrolls beneath it.
- Opening and closing a folder in the sidebar now animates: its contents grow and shrink smoothly instead of appearing at once. Hiding and showing the whole sidebar slides with the same motion.
- Cards and lists have depth: a hairline border and a soft shadow replace the thick outline, and the action cards lift on hover.
- The light theme is softer, inspired by Catppuccin Latte: a lavender-grey background, white cards, bluish graphite text.
- The Inbox count in the sidebar is an Obsidian purple tinted badge, easier to spot.
- Format chips (PDF, DOCX, EPUB…) are tinted with a color per format: red for PDF, blue for DOCX, green for spreadsheets, and so on.
- The interface uses the system font, like native apps (the phone's own font on Android), with regular text a little heavier and tighter spacing in uppercase section labels.
- Text across the interface is one step larger, and nothing is smaller than 11 px: dates, counts and labels no longer look blurry on ordinary screens.

## [0.4.0] - 2026-12-13

### Added

- Read EPUB books: reflowable books open in the reader, paginated (arrow keys, Page Up/Down, Space, or a click on the page edges) or scrolled one chapter at a time, with a table of contents, internal and external links, zoom, the reading position restored where you stopped, and a dark page that replaces the book's colors. DRM-protected books say so instead of failing.
- EPUB reading options: a button in the toolbar sets the mode (pages or scroll), the style (the book's own or a custom one) and, in the custom style, the text size (80% to 200%), the font, the spacing and the text width. Changes apply at once to every book and keep your place.
- Fixed-layout EPUB books (comics, illustrated books) open one page at a time, scaled to fit the window and zoomable, with the same keys and page-edge clicks; on Android, sliding a finger sideways turns the page in any paginated EPUB. Space and Shift+Space turn pages forward and back.
- Wide tables and spreadsheets with thousands of columns now scroll smoothly: only the columns on screen are drawn.
- CSV, TSV, JPEG and PNG files are now recognized as documents: they show up in the workspace, the Inbox and the search (with format filters).
- CSV and TSV files open as a table of any size: the separator and the text encoding are detected, the header row is guessed and can be switched with "First row is header", rows load as you scroll while the count runs in the background, and reading resumes at the row where you stopped. Properties show the columns, separator, encoding and row count.
- Tables with millions of rows scroll all the way to the last row: above a safe height the scrollbar becomes proportional to the rows.
- JPEG and PNG images open in the reader: fitted to the window, with zoom (buttons, Ctrl + wheel, pinch on Android), drag to move a zoomed image and double click to toggle 200%. The toolbar shows the image size.
- Image properties: JPEG and PNG show their size, and JPEG photos also show the camera and the date taken (as on the camera clock). The location stored in a photo is never read. Images above 100 megapixels are refused with a clear message instead of freezing the app.
- Pinned CSV and TSV files show a spreadsheet icon in Favorites, and pinned images an image icon.
- Recognize XLSX, ODS, EPUB and RTF files: they appear in the sidebar, search and inbox, flagged invalid when the content does not match and protected when encrypted or DRM-locked; opening them comes next.
- Open RTF documents in the reader, and preview them from the Inbox: headings, paragraphs, bold and italic, lists, tables, PNG and JPEG images and links show like a Markdown document, text in any codepage reads correctly, and reading resumes where you stopped. Properties show the title, author, subject, keywords and dates saved in the file.
- Open XLSX and ODS spreadsheets: one sheet at a time with tabs under the grid (click, Ctrl + Page Down/Up, arrow keys), row numbers as in the spreadsheet, numbers, dates, times and booleans shown in your language, errors dimmed, the header choice per sheet, and reading resumes at the sheet and row where you stopped. Password-protected XLSX asks for the password; sheets above 5 million cells and password-protected ODS say so instead of opening. Properties list the sheets.

### Changed

- On Android, a file opened with Folio from another app is now copied to the root of the workspace and opens in the reader, instead of landing in the Inbox preview.
- The Linux binary is now called `app.folio.document` instead of `folio`, which is also the command of Omarchy's file manager: installing Folio no longer makes that command open Folio. `./install.sh` removes the old `~/.local/bin/folio`.
- The `main` branch now holds the source of the latest release instead of a prebuilt binary, so `./install.sh` from a clone of `main` builds Folio before installing it. The ready-to-install apps (AppImage, `.deb`, `.rpm` and the Android `.apk`) are on the releases page.

### Fixed

- On Android, Folio now shows up in "Open with" for CSV, TSV, JPEG, PNG, XLSX, ODS, EPUB and RTF files, not only PDF, DOCX, Markdown and text.
- The file picker of "Import document" now lists every format Folio reads, not only PDF, DOCX, Markdown and text.
- On Linux the window is identified as `app.folio.document` instead of `folio`, so docks and taskbars no longer mix Folio up with other apps named `folio` (such as Omarchy's file manager) and show its own icon.
- EPUB properties show their publisher, language, description, chapter count and layout with translated labels, instead of the raw field names.
- Fullscreen on Android: the fullscreen button now shows in the toolbar, and the document covers the whole screen, starting just below the camera.
- In fullscreen the toolbar is gone and nothing of Folio stays over the document. The header comes back over it when the pointer reaches the top of the screen (on Android, with a tap there), with the menu button that opens the sidebar and a button to leave fullscreen.

### Removed

- The "Fit to content" button of the Android toolbar, which looked like the fullscreen button.

### Security

- The Markdown library was updated to version 1.4, which fixes published security advisories (GHSA-3cq8-vvcj-gq29, GHSA-4ph3-gfgp-5p93).

## [0.3.0] - 2026-12-08

### Changed

- Fullscreen now takes the whole screen: on the desktop the window itself goes fullscreen (leaving it with a window manager shortcut also leaves it in Folio), and on Android the status and navigation bars hide, coming back over the document for a moment with a swipe from the edge. Going to Home, the Inbox or the Trash leaves fullscreen, and on Android the back button leaves it before closing the document.
- In fullscreen the document header and toolbar hide; a click or tap on the top of the screen brings them over the document, and they hide again with a click on the document or after 4 seconds, but not while a menu is open or the pointer is over them.
- In fullscreen the sidebar steps aside into a drawer, on the desktop too: a floating menu button or Ctrl+B opens it over the document, and opening a document from it keeps fullscreen. Esc closes the drawer first, then leaves fullscreen. Leaving fullscreen brings the sidebar back as it was.
- In fullscreen, a PDF or DOCX page fits whole on the screen at 100% zoom, by its width or its height, whichever fits; outside fullscreen, 100% is still the page filling the width.

### Security

- The `serde_json` dependency was updated to 1.0.157, which fixes two published advisories in parsing untrusted JSON (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [0.2.0] - 2026-12-07

### Added

- A new workspace now starts with a default project, "Geral" ("General" in English), when its folder has no projects yet. Opening an existing workspace never creates anything.
- Folio runs on Android (64-bit ARM, Android 7.0 or newer), with the APK attached to the release; it was only available as preview builds before. The sidebar becomes a drawer (also with the phone on its side), menus open as bottom sheets, controls are sized for touch, and content stays clear of the system bars. The Reader fills the screen, zooms with a pinch without flickering, and fits a PDF page's text to the width. "Import document" copies the files picked in Android's file picker, and Folio shows up in "Open with" for PDF, DOCX, Markdown and text files, bringing the file into the Inbox. On Android 11 or newer, Folio asks for "All files access" on start and keeps the documents in `Documents/Folio`, where the file manager and a computer can reach them and where they survive uninstalling the app; granting it moves an existing workspace there. Without the permission, and on Android 7 to 10, documents live in the app's own folder, which Android deletes when Folio is uninstalled. "Copy file", "Show in folder" and dragging a document out are not available there yet.

### Changed

- Clicking a web or e-mail link in a document now asks first: a dialog shows the full address, with the host highlighted, and the link opens in the browser or mail app only after "Open".
- Deleting a document, a folder, a project or a file of the Inbox now moves it into a Folio trash inside the workspace (`.folio/trash/`) instead of the system trash, on Linux and on Android. A new "Trash" row in the sidebar opens it: each item can be restored to where it was, items are deleted for good after 30 days, and "Empty trash" (after a confirmation) deletes them all at once. The Inbox needs an open workspace to delete a file.
- Each release now includes a `SHA256SUMS` file for the Linux packages, and the README explains how to check a download with it.
- On Android, the first-run screen no longer shows the app folder path. It says Folio keeps a copy of each imported document and the originals stay where they were.
- The app identifier changed to `app.folio.document`. On Android, anyone who installed Android preview 1 needs to install Folio again: it arrives as a separate app and the old one is not updated. The documents of the preview stay in the old app until it is uninstalled. On Linux nothing changes but the name of the launcher, and `install.sh` removes the old one.

### Fixed

- A `.folio/trash` folder replaced by a link is refused: the workspace does not open and nothing is moved to the trash, instead of moving items out of the workspace or deleting old trash items wherever the link points.
- The Inbox folder can only be set to the default one, one you pick in the folder picker, or the one already saved: a path that did not come from you is refused.
- Files Folio creates (conversions and their images, copies on import) now get the permissions your `umask` gives, instead of being readable only by you, and a file moved across disks keeps its permissions and modification date.
- Folio refuses to run as root (for example with `sudo`), which used to leave root-owned files in your home. `/..` and other spellings of `/` are also refused as a workspace.
- A folder that every user of the machine can write in, such as `/tmp`, can no longer be chosen as a workspace: Folio shows an error asking for a folder of your own.
- A PDF or DOCX larger than 128 MB no longer has its metadata read, and a large PDF is no longer opened to check for a password, when Folio indexes it or finds it in Downloads: the document stays listed, without title or author. A DOCX that unpacks past that size has no metadata and shows as unreadable.
- A database file that comes with a shared workspace is no longer trusted: triggers and views planted in it cannot run Folio's own SQL functions.
- Opening or creating a workspace now only accepts the default folder, a workspace Folio already knows, or a folder chosen in the system picker, which the app itself opens. Any other path is refused with "This directory was not chosen in the system picker", and nothing is created.
- A DOCX is now cleaned after it is rendered: scripts, frames, forms, event handlers, links to schemes other than web, e-mail or anchors, and remote style imports are removed before the pages are shown.
- The `.folio` folder of a workspace and the database in it are now private to your user (`0700` and `0600`), and existing ones are tightened when the workspace opens.
- The app window can no longer navigate to a page outside the app, even through a link that escapes the reader's own click handling. A test now fails if the webview's content security policy is loosened.
- Symbolic links in the Inbox folder are no longer listed or moved: moving one used to move the link or copy its target depending on the disk.
- Opening a workspace no longer deletes your own files that merely start with `.folio-tmp-`: only the exact temporary names Folio generates are cleaned up.
- A web or e-mail link is now refused when the document it came from does not exist, and one longer than 4096 bytes is ignored.
- A symbolic link to a file outside the workspace, or a broken one, is no longer listed or indexed, so a shared folder cannot slip a file like `~/.ssh/id_ed25519` in as a document. Links to files inside the workspace keep working.
- Moving or importing a document, and creating, moving or renaming a folder or document, through a folder that is a symbolic link pointing outside the workspace (or into Folio's own `.folio` folder) is refused with an error, instead of writing there.
- Folio no longer reads a file above 128 MiB into memory to show or convert it: the document opens with a "too large" message instead. A small DOCX that inflates past 128 MiB (a ZIP bomb) is refused as an invalid document.
- A DOCX whose XML is nested hundreds of thousands of levels deep no longer crashes Folio: past 256 levels it is refused as an invalid document.
- A workspace whose `.folio` (or `tmp`, `lock` or `folio.db` inside it) is a symbolic link is no longer opened: Folio shows an error instead of emptying and writing into the folder the link points to.
- On Android, a file the source app does not let Folio read is now reported as such: an import counts it apart from the ignored formats, with its own toast, and "Open with" shows an access error instead of the raw `content://` address.
- When an import leaves files out, its toast now shows a red dot instead of the green one of success.
- A short conversion no longer leaves a "Converting" toast on screen for good, with a Cancel button that did nothing.

### Security

- The `url` and `cookie` dependencies were updated to versions that fix published security advisories.
- A password-protected DOCX whose encryption header is larger than 16 KB is now refused as an invalid document before it is decrypted. A real one is a few KB, and the cap keeps a crafted file away from an outdated XML parser inside a dependency (RUSTSEC-2026-0194, RUSTSEC-2026-0195).
- Opening a link from a document now asks in the system's own dialog, outside the app's web view, with the site and the full address shown by the backend. The question used to be part of the page, where a malicious script could answer it and send document content to an outside site.

## [0.1.0] - 2026-11-29

### Added

- Folio has its own icon, the symbol of its logo, in the window, the taskbar and the app launcher.
- `install.sh` installs Folio for the current user on Linux, with its icon and an entry in the app launcher: from the source it builds Folio first, and from the `main` branch, which holds only the built app of the latest release, it installs without building. `--uninstall` removes it and keeps documents and settings.
- Inbox: the documents of the Downloads folder, most recent first, in a new sidebar row and view. A finished download shows up by itself, and the folder can be changed from the view's header.
- A file of the inbox opens in the Reader as a preview, without becoming a recent. "Move to…" moves it into a project or folder, with the last destination on top, and it can also go to the trash.
- Import documents from anywhere: "Import document" and the Home card open the file picker, and files dropped on the window are imported too, straight into a project or folder when dropped on it. Files that are not documents are ignored, a file already in the workspace is left alone and selected in the tree, and a single imported document opens in the Reader.
- "New project" on the Home creates a project at the workspace root: a dialog asks for the name, and a name that is taken or not allowed shows why.
- The open document can be renamed, keeping its extension, and sent to the trash from its More menu.
- "Show in folder" opens the file manager with the document selected, from the More menu of the open document and of a file in the inbox.
- "Copy file" puts the document on the clipboard, to paste in the file manager or a messaging app, from the More menu, the right-click menu or Ctrl+C on the selected document.
- Drag a document of the sidebar onto a folder to move it there: the folder under the cursor lights up, a closed folder opens when the cursor rests on it, the list scrolls near its edges, and Esc cancels. Dragged out of the window, the document becomes a copy for the file manager or a messaging app.
- The sidebar can be collapsed to a narrow strip, from a button in its header or with Ctrl+B, leaving the width of the window to the document.
- "Convert file" on the Home finds a document of the workspace folder by folder and converts it, as from the Reader.
- Starting Folio again focuses the window already open, instead of opening a second one on the same workspace.
- "See all" on the Home opens every recent document Folio keeps, up to 100.
- Search by name from the sidebar: results show while you type, with where each document is, format filters, the right-click menu and the drag; Enter opens the first and Esc clears.
- A right click on a document of the sidebar (tree, favorites, recents) or of the inbox opens its menu: rename, show in folder, properties and trash.
- A right click on a project or folder renames it, shows it in the file manager or sends it to the trash, after a confirmation.
- Projects and folders can get an icon from a list of 15, chosen in their menu; it shows in the tree and on the project cards of the Home.
- Converting a PDF keeps its images: they are extracted in reading order, and a scanned PDF becomes a document of images (Closes #1).
- Converting a PDF to DOCX keeps the font and size of the body and the size, font and weight of each heading level.
- Convert the open document to PDF, Word, Markdown or plain text from the Converter menu. The new file is created next to the original, which is never changed, and opens when ready. Conversions run in the background one at a time, show their progress and can be cancelled; converting a password-protected document warns that the copy will have no password.
- Converting a Markdown document keeps its local images in the Word and PDF copies; web images are not downloaded and become links.
- Interface in Portuguese and English, following the system language.
- Window with the sidebar and the Folio logo.
- Sidebar with Favorites, Projects, Recent and footer, showing the open workspace: lazily loaded project tree, pins, recent documents and workspace totals.
- First run asks where to create the workspace, with the system Documents folder preselected; a missing workspace offers to retry or choose another.
- Text documents open in the reader and enter the recent list.
- Theme (light, dark, follow system) and language selectors in the sidebar footer.
- Theme and language choices are saved and restored on the next launch.
- Backend errors are shown in the active language.
- Document view with header, Convert and More menus, and a reader stage with zoom, fullscreen and keyboard shortcuts, showing TXT and Markdown documents.
- Markdown documents show their images, and clicked links open in the browser or mail app, open the linked document, or warn when Folio cannot open the file.
- The reader remembers how far each document was scrolled and returns there when it is opened again.
- PDF documents open in the reader, with continuous pages, the current page and total in the toolbar, zoom, page keys and a password prompt for protected files; they reopen on the page where the reader stopped.
- Word documents (DOCX) open in the reader, with pages, the current page and total in the toolbar, zoom, page keys and a password prompt for protected files; images anchored to the page and bitmaps saved as EMF show in place, and the document reopens on the page where the reader stopped.
- Page Down, Page Up, the left and right arrows, Home and End scroll the reader one screen or to either end.
- Opening a document that is gone from disk refreshes the sidebar.
- Home screen, shown when no document is open and reached from the logo: quick actions, recent documents to continue reading, and project cards that open the project in the sidebar.
- Links to a heading inside a Markdown document scroll to that heading.
- Projects and Recent in the sidebar say when they are empty.
- Properties dialog, from the More menu: file facts, the document's own metadata (title, author, pages and more) and its conversions, with warnings when the original or the converted file changed; a converted document opens from there.

### Changed

- Converting a large PDF needs less memory at its peak: the original's bytes are freed before the new file is written.
- Converting a PDF is faster and makes smaller files: a JPEG image the PDF shows as it is stays a JPEG, instead of being decoded and saved again as PNG.
- The toast's dot is green when something worked and red when something went wrong.
- Cards and lists (Home cards, "Continue where you left off", the inbox, the workspace setup) have a 2 px outline in a lighter tone, which shows in the dark theme.
- Folio is now licensed under the GPL-3.0-or-later (previously MIT).

### Fixed

- Words separated by a tab in a DOCX no longer run together when it is converted.
- On Linux, Folio gives back to the system the memory a conversion used, instead of staying at around 400 MB after converting a large PDF.
- Closing a DOCX frees its images and fonts: each opening used to keep them in memory until the app was closed.
- Text copied or extracted from a PDF made by a conversion no longer runs words together on tightly justified lines.
- Long words in a table with many columns no longer run into the next cell when converting to PDF.
- Reloading the window no longer fails with "workspace already open in another window".
- Opening a document that is gone from disk removes it from the sidebar, recents and favorites instead of leaving it listed.
- The scrollbar hover and the avatar letter follow the light theme.

### Security

- The app window has a content security policy: documents cannot load anything from the network.
- Links clicked in a document are opened by the backend; the window itself can no longer open URLs.
