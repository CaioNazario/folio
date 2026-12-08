# Folio

**A local document reader and manager.** Folio organizes, reads and converts your documents without making you jump between apps, and without locking them into a format of its own: every document stays a regular file on disk, which opens in any other program and can be sent, copied or backed up as usual.

Folio works like a vault. You open it on a folder, and that folder becomes your workspace: each folder at its top level is a project, and everything inside is just files and folders on disk. Folio keeps only what it understands about them (identities, favorites, recent documents, icons, which file was converted from which) in a SQLite database inside the workspace, in a hidden `.folio/` folder. Delete that database and no document is lost.

Everything runs locally and offline. There is no account, no cloud and no telemetry.

## Features

- **Read** PDF, Word (DOCX), Markdown and plain text in one reader, with zoom, page navigation, full screen, and each document reopening where you stopped.
- **Convert** between those four formats in any direction (12 conversions). The new file is created next to the original, which is never changed, and Folio remembers where it came from. Conversions keep headings, lists, emphasis and images, and run in the background with progress and cancel.
- **Organize** the workspace from the sidebar: projects and folders, custom icons, favorites, recent documents, rename, move by dragging, and send to Folio's own trash, inside the workspace, where items can be restored for 30 days.
- **Find** any document by name, ignoring accents and case, with format filters.
- **Inbox:** the documents in your Downloads folder, live as downloads finish, ready to preview and move into a project.
- **Import** documents from anywhere with the file picker or by dropping them on the window.
- **Share** a document as the real file: show it in the file manager, copy it to the clipboard, or drag it out to a file manager or a messaging app.
- **Properties:** file facts, the document's own metadata (title, author, pages) and its conversions, with a warning when the original changed after a conversion.
- Interface in English and Portuguese, light and dark themes.

Folio does not edit documents, and it does not search inside them yet.

## Platform

Folio 0.2 runs on **Linux** (developed and tested on Arch with Hyprland, under Wayland) and on **Android** 7.0 or newer, on 64-bit ARM phones. It is built with Rust, Tauri 2 and React; Windows is planned but not available yet.

On Android, the sidebar becomes a drawer and menus open as bottom sheets. "Copy file", "Show in folder" and dragging a document out are not available there yet.

## Install

### From a release

Download the AppImage, `.deb` or `.rpm` for Linux, or the `.apk` for Android, from the [releases page](https://github.com/CaioNazario/folio/releases).

To check that the download is intact, also download `SHA256SUMS` from the same release, put it in the same folder as the package and run:

```sh
sha256sum --ignore-missing -c SHA256SUMS
```

It prints `OK` next to each package it finds. The checksums are published next to the files, so they catch a corrupted download, not a tampered release.

### Android

Open the downloaded `.apk` on the phone and allow your browser or file manager to install apps when Android asks. Folio is not on the Play Store.

On Android 11 or newer, Folio asks on its first start for "All files access", so it can keep your documents in `Documents/Folio`, where a file manager and a computer can reach them and where they stay if you uninstall the app. Without it, and on Android 7 to 10, documents live in the app's own folder, which Android deletes together with the app.

### From the main branch, without building

The `main` branch holds only the built app of the latest release: the binary, its icons and the install script. It needs WebKitGTK 4.1 installed (Arch: `webkit2gtk-4.1`; Debian and Ubuntu: `libwebkit2gtk-4.1-0`).

```sh
git clone --depth 1 --branch main https://github.com/CaioNazario/folio.git
cd folio
./install.sh
```

The same commands with `git pull` instead of `git clone` update it later.

### From source

You need:

- [Rust](https://rustup.rs/) 1.90 or newer
- [Node.js](https://nodejs.org/) 22 or newer, with npm
- WebKitGTK 4.1 and the other [Tauri prerequisites for Linux](https://v2.tauri.app/start/prerequisites/#linux) (Arch: `webkit2gtk-4.1`; Debian and Ubuntu: `libwebkit2gtk-4.1-dev`)

Then, from a clone of the `dev` branch, which has the source:

```sh
git clone --branch dev https://github.com/CaioNazario/folio.git
cd folio
./install.sh
```

It builds Folio in release mode and installs it for your user under `~/.local`: the `folio` binary, its icon and an entry in the app launcher. `PREFIX=/some/path ./install.sh` installs somewhere else, `./install.sh --no-build` installs a build you already made, and `./install.sh --uninstall` removes it, leaving your documents and settings in place.

On the first run, Folio asks where to create the workspace, with `~/Documents/Folio` preselected. Any existing folder of documents works too: Folio only adds the hidden `.folio/` folder to it.

## Development

```sh
npm ci
npm run tauri dev    # run the app with hot reload
just check           # formatting, lints, Rust and frontend tests, type check
```

The business logic lives in `crates/folio-core`, a plain Rust crate with no dependency on Tauri, testable without starting the app. `src-tauri` is a thin bridge of commands, and `src/` is the React interface. The expected behavior of each part is written in `specs/` (backend) and `Design/specs/` (interface), in Portuguese; `AGENTS.md` describes how the project is worked on, and `CHANGELOG.md` lists what changed in each version.

Contributions are welcome as pull requests to the `dev` branch, with `just check` passing.

## License

Folio is free software, licensed under the [GNU General Public License v3.0 or later](LICENSE).
