# Notes Journal

Notes Journal is a local-first Windows app for dated notes and journal entries.
Your Markdown, plain-text, and CSV files remain ordinary files you can open,
edit, and back up independently of the app.

## Features

- Write dated Markdown and text notes with customizable daily and entry templates.
- Preview Markdown and open HTTP(S) links in your default browser.
- Edit CSV files as source or in a table with filtering, sorting, and row and
  column controls.
- Organize separate journal projects and search Markdown and text notes.
- Recover unsaved note drafts and quickly reopen the app from the system tray.

For completed work and future plans, see the [roadmap](./ROADMAP.MD).

## Download

Download the latest Windows x64 preview from
[GitHub Releases](https://github.com/chrislambert-ky/notes-journal-app/releases).
The portable ZIP requires the Microsoft Edge WebView2 Runtime. It is unsigned,
so Windows may show an unknown-publisher warning.

1. Extract the entire ZIP into a writable folder; do not run it inside the ZIP or
   from Program Files.
2. Run `NotesJournal.exe` and keep `.notes-journal-portable` beside it.
3. On a fresh installation, the default journal opens with a Getting Started
   note. You can edit or delete it.

Settings, recovery drafts, and the default `Journal` folder are created beside
the executable. Back them up, along with any projects stored elsewhere. The
included `.sha256` file can be used to verify the ZIP.

### Updating

Exit the app and back up your data first. Replace the executable, portable
marker, and license files with those from the new ZIP; **keep your existing
`settings` and `Journal` folders**. A limited 0.1.0-to-0.1.1 upgrade was tested;
other upgrade paths have not been verified. See the portable README in the ZIP
for more information.

## Getting started

- Use the **+** beside the project name to open or create today's Markdown,
  text, or CSV note. Browse dated notes in the sidebar.
- Select **Settings** to manage projects and their folders, or customize daily
  and entry templates. Switching projects opens its latest daily Markdown note,
  or creates today's if none exists.
- Templates use `{{DATE}}` for the daily note and `{{DATETIME}}` for an entry.
  Changes apply to future notes and entries, not existing files.
- Edit Markdown in **Source** mode and read it in **Preview**. Edit CSV as
  **Source** or in **Table** mode. Save changes explicitly; adding a timestamped
  entry saves it immediately.
- Closing or minimizing normally hides the app in the Windows notification
  area. Use **File > Exit** to quit.

| Shortcut | Action |
| --- | --- |
| `Ctrl+S` | Save |
| `Ctrl+O` | Open a file |
| `Ctrl+Enter` | Add a timestamped entry to a Markdown or text note |
| `Ctrl+Q` | Exit |
| `Ctrl+B`, `Ctrl+I`, `Ctrl+K` | Bold, italic, or link in Markdown source |

New daily CSV files use `Date`, `Time`, and `Notes` as default headers. To
customize them, add a `Daily_CSV_Headers` array to `settings\settings.json`;
use `[]` for an empty CSV. Existing files are unchanged.

## Data and recovery

- Ordinary note edits are saved when you choose **Save**. Unsaved edits are
  checkpointed as recovery drafts approximately every two seconds and before
  switching notes or exiting. A crash can lose edits since the latest checkpoint;
  drafts are not a substitute for saving and backups.
- Drafts contain plaintext note content under `settings\recovery`. Protect and
  back up the settings folder as well as your journals.
- If a file changes or disappears outside the app, saving is blocked to avoid
  overwriting it. Copy your in-app edits before reopening and reconciling the file.
- Avoid running older builds or copies in other Windows sessions against the
  same settings and recovery folder. Moving a portable folder may require
  updating absolute project paths; recover drafts before moving it.

## Build from source

Install the Rust toolchain, Node.js, npm, and the Windows WebView2 Runtime.
The frontend test command requires Node.js 22.6 or newer. From the repository
root:

```powershell
npm ci --prefix web
npm run tauri:dev --prefix web
```

To run tests and build:

```powershell
npm test --prefix web
cargo test --workspace --locked
npm run tauri:build --prefix web
```

Windows CI runs the tests, checks Rust formatting, and builds the frontend and
Tauri app. To create a portable ZIP and checksum:

```powershell
.\scripts\package-portable.ps1
```

Packaging requires the Rust `rust-docs` component and reviewed dependency notices
matching the lockfile hashes in `packaging\licenses\dependency-locks.json`. The
script refuses to overwrite existing output; use `-OutputDirectory` to choose
another folder. Public builds should remap and inspect embedded local paths; see
the release workflow in the [roadmap](./ROADMAP.MD). For example, in a fresh
PowerShell session:

```powershell
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=<user>"
.\scripts\package-portable.ps1
Remove-Item Env:\CARGO_ENCODED_RUSTFLAGS
```

`CARGO_ENCODED_RUSTFLAGS` takes precedence over other Cargo Rust flags; combine
any needed flags as described in the Cargo documentation.

## License and credits

No source license has been selected. Third-party notices are included in the
portable package; the bundled [Roboto](./assets/fonts/Roboto-OFL.txt) and
[Material Symbols Rounded](./assets/fonts/MaterialSymbols-LICENSE.txt) fonts
include their respective licenses.

The Tauri, React, and TypeScript interface is based on designs created for this
project with [Google Stitch](https://stitch.google.com/). The original Stitch
exports are local design references and are not included in the repository.
