# Folio

![Folio's library, with reading progress, favorites and a grid of document covers](https://raw.githubusercontent.com/CaioNazario/folio/dev/docs/screenshots/home.png)

**Folio is a free and open-source, local-first document manager.** Organize, read and convert your documents in a single app — quickly, privately and entirely offline, with a Rust core and Tauri 2.

No account. No cloud. No telemetry. Your documents stay on your device, under your control.

![Folio's reader, showing a Markdown document](https://raw.githubusercontent.com/CaioNazario/folio/dev/docs/screenshots/reader.png)

## Formats

Folio supports the most widely used document formats: PDF, Word (DOCX), OpenDocument Text (ODT), Excel (XLSX), CSV, EPUB, Markdown and plain text.

## Platforms

Folio runs on **Linux**, **Windows** and **Android**: one app with the same interface everywhere, adapted to the screen. It is built with Rust, Tauri 2 and React.

## Install

### Linux

On Arch Linux, download and install the package of the latest release:

```sh
curl -fLo /tmp/folio-document.pkg.tar.zst https://github.com/CaioNazario/folio/releases/latest/download/folio-document-x86_64.pkg.tar.zst
sudo pacman -U /tmp/folio-document.pkg.tar.zst
```

On other distributions, download the AppImage, `.deb` or `.rpm` from the [releases page](https://github.com/CaioNazario/folio/releases). To check that the download is intact, also download `SHA256SUMS` from the same release, put it in the same folder as the package and run:

```sh
sha256sum --ignore-missing -c SHA256SUMS
```

It prints `OK` next to each package it finds. The checksums are published next to the files, so they catch a corrupted download, not a tampered release.

To build it yourself instead, see [From source](#from-source).

### Android

For now, Folio for Android is available only as a `.apk` from the [releases page](https://github.com/CaioNazario/folio/releases). It is not yet available on the Google Play Store.

Download the `.apk` on your phone and open it. Android may ask you to allow your browser or file manager to install apps from unknown sources.

Folio requires **Android 11 or newer** on a **64-bit ARM** device.

On first launch, Folio requests **“All files access”**. This allows Folio to store your documents in `Documents/Folio`, making them accessible from your file manager or computer. Your documents also remain there after uninstalling Folio.

### From source

You need:

- [Rust](https://rustup.rs/) 1.90 or newer
- [Node.js](https://nodejs.org/) 22 or newer, with npm
- WebKitGTK 4.1 and the other [Tauri prerequisites for Linux](https://v2.tauri.app/start/prerequisites/#linux) (Arch: `webkit2gtk-4.1`; Debian and Ubuntu: `libwebkit2gtk-4.1-dev`)

Then one command downloads the source of the `main` branch, which holds the latest release (the `dev` branch has the work in progress), builds Folio and installs it:

```sh
curl -fsSL https://raw.githubusercontent.com/CaioNazario/folio/main/install.sh | bash
```

The source goes to a temporary folder under `~/.cache`, deleted once Folio is installed. Run the command again to update. To remove Folio, end it with `bash -s -- --uninstall` instead of `bash`.

Or, from a clone of `main`:

```sh
git clone --depth 1 --branch main https://github.com/CaioNazario/folio.git
cd folio
./install.sh
```

It builds Folio in release mode and installs it for your user under `~/.local`: the `app.folio.document` binary, its icon and an entry in the app launcher. `git pull` and `./install.sh` again update it. `PREFIX=/some/path ./install.sh` installs somewhere else, `./install.sh --no-build` installs a build you already made, and `./install.sh --uninstall` removes it, leaving your documents and settings in place.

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
