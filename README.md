# Notes Journal

Notes Journal is a local-first Windows app for writing dated Markdown journal
entries. Markdown, plain-text, and CSV files stay as ordinary files that can be
opened and backed up independently of the app.

Organize notes into journal projects, edit and preview Markdown, work with CSV
tables, and recover unsaved drafts. Your files stay on your computer.

## Download and run

Download the portable Windows x64 preview from the
[GitHub Releases page](https://github.com/chrislambert-ky/notes-journal-app/releases).
If no release is listed yet, developers can build one using the instructions below.

To run a portable ZIP, extract it into a writable folder and run
`NotesJournal.exe`. Keep the `.notes-journal-portable` file beside the executable.
The app requires the Microsoft Edge WebView2 Runtime and creates its settings and
default journal in that folder. Back up these files and any journals stored
elsewhere. The preview is unsigned and Windows may show an unknown-publisher warning.

## Source license

No source license has been selected yet.

## Current status

Notes Journal evolved from an earlier Rust/eframe interface developed from
natural-language descriptions of the app ("vibe coding"). The current interface
uses Tauri v2, React, and TypeScript, with screens based on designs created for this
project with [Google Stitch](https://stitch.google.com/). It retains the Rust
journal storage and file formats; the earlier interface is retired. The app
currently supports opening/creating and saving Markdown, TXT, and CSV source,
Markdown preview and formatting, content search, Add entry, recovery checkpoints,
and explicit note discard/reload. Project settings and switching, daily CSV
headers, remembered word-wrap, and global/project-specific template editing are
now available. Switching projects opens the latest daily Markdown note; it creates
today's Markdown note only if the project has no daily Markdown notes. CSV Table
mode supports editable cells and headers, filtering, view-only sorting, column
resizing, and row/column controls. Tray behavior,
syntax-highlighted CSV Source, and Windows notification-area reopen/exit are
implemented in the Tauri build; tray lifecycle still needs interactive
verification. Destructive and discard confirmations use a shared Stitch-styled
dialog; some empty/error states and manual workflow checks remain.

The Rust development build includes automated storage, navigation, formatting,
highlighting, shortcut, project-settings, and template-validation tests. The
window, journal-folder selection, navigation tree, and editor layout have been
manually reviewed. The interface now uses a refreshed neutral-slate and cobalt
palette, rounded controls, and coordinated source-highlighting colors; this
visual pass still needs a manual review at common window sizes. Search behavior,
template saving, opening the folder in Explorer, and preview rendering also need
verification. The portable preview is an early release; back up your data.

### Implemented in the first development build

- Save named project folders and switch between them from the journal-folder bar.
- Manage project names and folders on the application settings page.
- Open or create today's note as `YYYY\MM\DD.md` (default) or `YYYY\MM\DD.txt`.
- Edit Markdown source and save it.
- Add a timestamped entry using the entry template.
- Keep existing note contents when opening a note that already exists.
- Automatically keep and restore unsaved Markdown, TXT, and CSV note drafts
  across note/project switches and app restarts.
- Minimize to the Windows notification area; click the tray icon to switch
  projects, reopen the app, or exit.
- Prompt to save, discard, or cancel unsaved template or project settings changes.
- Browse Markdown, TXT, and CSV files by year and month in the left-side navigation tree. Years
  and months run oldest-first, and daily notes run oldest-to-newest. Monthly
  summaries appear after that month's daily notes.
- Show distinct Markdown, text, and CSV icons. Other CSV files in the project
  appear under **Other CSV files** with their relative paths.
- Expand or collapse folders by clicking anywhere on the folder row; the tree has
  no disclosure chevrons.
- Open the selected note's containing folder in File Explorer with the folder button
  beside the filename.
- Search Markdown and TXT contents case-insensitively and filter the tree to matching notes.
- Expand folders containing search results; clearing search restores the current
  year/month expansion.
- Edit the daily-note and entry templates in the app.
- Switch between raw Markdown source and a rendered, read-only preview.
- Edit CSV source or use an editable table with an optional first-row header,
  filtering, view-only sorting, and row and column controls.
- Toggle **Word wrap** in Markdown, TXT, and CSV Source; the shared preference is
  remembered. With wrapping off, use the horizontal scrollbar for long lines.
- Preview uses a clearer heading scale and contrasting bold text.
- Use an editor-local toolbar in Source mode for headings, emphasis, code, lists,
  tasks, and links.
- Move lower-priority toolbar actions into a **More** menu when the window is too
  narrow to show them all.
- Use a compact blue/gray theme with a flat, icon-based formatting toolbar and
  yellow reserved for unsaved status.

Future features and release plans are tracked in [ROADMAP.MD](./ROADMAP.MD).

## Running from source

### Tauri app

Install the Rust toolchain, Node.js, npm, and the Windows WebView2 runtime. From the
repository root:

```powershell
npm install --prefix web
npm run tauri:dev --prefix web
```

The app uses the existing `settings` and journal folders. On Windows, a second
current build using the same settings folder reopens the running copy. Older builds
do not coordinate their settings and recovery writes.

To compile the Tauri app:

```powershell
npm run tauri:build --prefix web
```

For a debug executable at `target\debug\notes-journal-tauri.exe`:

```powershell
npm run tauri:build --prefix web -- --debug
```

The release strategy and remaining work are tracked in [ROADMAP.MD](./ROADMAP.MD).
The Stitch screens are
visual references, not production components.

To run the Rust workspace tests and frontend recovery tests:

```powershell
cargo test --workspace --locked
npm test --prefix web
```

The frontend test command requires Node.js 22.6 or newer.
The Windows CI workflow runs these tests, checks formatting, and builds the
frontend and Tauri app; it does not publish releases.

For a Windows x64 portable ZIP preview, run:

```powershell
.\scripts\package-portable.ps1
```

The script creates `dist\notes-journal-<version>-windows-x64.zip` and a SHA-256
checksum. It includes the executable and third-party notices, not personal
settings or journals;
starter templates are created on first run. It refuses to overwrite existing
output. To build elsewhere, pass `-OutputDirectory <folder>`. Packaging requires
the Rust toolchain's `rust-docs` component for its standard-library notices. If
either lockfile changes, update and review the dependency notices and their
LF-normalized SHA-256 hashes in `packaging\licenses\dependency-locks.json`.

Rust binaries can contain local build paths. For a public build, the profile path
can be remapped in a fresh PowerShell session before running the packaging command:

```powershell
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=<user>"
.\scripts\package-portable.ps1
Remove-Item Env:\CARGO_ENCODED_RUSTFLAGS
```

`CARGO_ENCODED_RUSTFLAGS` takes precedence over other Cargo Rust flags; combine any
needed existing flags as described in the Cargo documentation. Inspect the built
binary for other local paths before distributing it.

Git tracks the Rust and frontend source, starter templates, and both lockfiles
(`Cargo.lock` and `web\package-lock.json`). The ignore rules exclude local
`settings`, the default `Journal`, build outputs, generated Tauri schemas,
distribution folders, and common secret files.

Ignore rules are not a guarantee against publishing private data: they do not
remove files already tracked, and other journal or portable-app folders inside
this workspace must be reviewed and ignored separately. Check `git status` and
the proposed changes for notes, settings, and secrets before committing.

## Using the current development build

On a fresh installation, the app opens a Getting Started guide in the default
journal. It can be edited or deleted and is not recreated. On later launches, the
app opens today's Markdown note for the active project, creating it from the daily
template if needed. Unsaved Markdown, TXT, and CSV notes are copied
to recovery storage approximately every two seconds while editing, and immediately
before switching notes or exiting. Other drafts remain available under **Unsaved
drafts** in the sidebar. The original files remain unchanged until **Save**. Use
**File > Discard note changes...** to discard a draft and reload the file. Template
and project-settings changes still prompt on exit.

Drafts contain both note text and the original saved text in plaintext under
`settings\recovery`. A `settings\session.json` left by an older version is ignored.
Protect and back up these files like your journals. A crash can lose edits made
since the most recent recovery write; recovery write failures are shown in the
app and block navigation or exit with unprotected note edits. On Windows, launching another copy against the same settings folder in the same
login session reopens the running app instead. Different portable folders can run
independently. Do not run older builds or copies in other Windows sessions against
the same settings folder; their settings and draft writes are not coordinated.

On Windows, minimizing hides the window in the notification area. Click the tray
icon to choose a configured project, reopen the window, or exit. Close hides the
window in the tray; **File > Exit** quits the app.
Windows may put the icon behind the hidden-icons arrow. If the tray
cannot start, the app reports the error and minimizes to the taskbar instead.

1. Start the app.
2. Select **Settings** to edit project names and folders. Three rows are available
   initially, with an option to add more; each populated row needs a name and an
   absolute folder path. Browse for an existing folder or enter a new path; a
   missing new project folder is created when settings are saved. Save the settings,
   then use the project-name menu beside
   **Journal folder** to switch projects. **Change** changes the active project's
   folder. Settings are saved in `settings\settings.json`; an existing journal
   folder is retained as the initial project named **Journal**.
   To remove a project, choose **Manage projects...** in the project menu (or open
   **Settings**), select **Remove** on its row, confirm, then **Save settings**.
   Removing a project never deletes its folder or files. At least one project must
   remain; removing the active project switches to the first available remaining
   project when settings are saved. Unsaved note changes are kept as drafts.
3. After the first-run guide, startup opens or creates today's Markdown note in
   the active project at `Journal\YYYY\MM\DD.md`. Use the **+** button beside the
   project name in the sidebar to create or open today's Markdown, TXT, or CSV
   note. New TXT notes use the active daily template. New CSV notes use the default `Date`, `Time`, and
   `Notes` headings, configurable with `Daily_CSV_Headers`. **File > Open...** opens
   an existing Markdown, TXT, or CSV file. Keyboard shortcuts: **Ctrl+O** opens a
   file, **Ctrl+S** saves current note/template/settings changes, and **Ctrl+Q**
   exits through the normal save-checking workflow. **Ctrl+Enter** appends a new
   section using the active project's Entry template; when used in the source
   editor, it returns the cursor to the end of the new entry.
   To customize default columns for newly created daily CSV files, add this
   property to the existing `settings\settings.json` object:

   ```json
   "Daily_CSV_Headers": ["Date", "Time", "Notes"]
   ```

   The property is optional; omitting it uses the built-in defaults. Set it to
   `[]` to start with an empty CSV. Headers affect only newly created daily CSV
   files; existing files are opened unchanged.
4. Browse existing files in the left-side year/month tree. Select a file
   to open it. Click a year or month row to expand/collapse it; use **Refresh** to
   rescan the journal folder. CSV files outside the year/month level appear under
   **Other CSV files**, identified by their relative paths.
   Use the folder button beside the open note's filename to open its containing
   folder in File Explorer.
5. Search Markdown and TXT note contents by entering text in the left search field and selecting
   **Search** or pressing Enter. Matching year/month folders expand automatically.
   Select **Clear** to remove the filter and return to the current year/month.
6. Select **Template...** beside a saved project in Settings to edit its daily
   and entry templates. Save new or changed project settings first. Projects use
   the default templates until a project-specific copy is saved; edit the defaults
   with **Default templates...**. Project templates are stored in application
   settings and remain there if the project is removed. Use `{{DATE}}` in
   the daily template and `{{DATETIME}}` in the entry template, then choose
   **Save templates**. The changes apply to future notes and entries. Unsupported
   or malformed placeholders are rejected with guidance to correct them; the
   supported placeholders are `{{DATE}}` and `{{DATETIME}}`.
7. Edit the Markdown in the text area. Select **Save** to save manual edits.
   Toggle **Word wrap** beside the mode controls to change how source lines are
   displayed without changing the file. The setting also applies to TXT and CSV
   Source; CSV table cells and template editors retain their own wrapping.
   The **Source** and **Preview** controls sit directly above the formatting
   toolbar. In Source mode, the toolbar offers **H1–H3**, **Bold**, **Italic**,
   **Strikethrough**, **Code**, **Bulleted list**, **Numbered list**, **Checklist**,
   and **Link**. Heading and list buttons apply to the current line; inline-format
   buttons wrap selected text or insert markers at the caret. Hover over an icon
   to see its action and available shortcut. **Link** inserts a
   label/URL placeholder. When the Source editor is focused, **Ctrl+B**, **Ctrl+I**,
   and **Ctrl+K** apply Bold, Italic, and Link.
8. In Markdown Source mode, select the clock icon in the formatting toolbar, or
   choose **File > Add timestamped entry** (or press **Ctrl+Enter**) to append a timestamped
   section from the active project's Entry template. The new entry is saved
   immediately.
9. Use the **Source** and **Preview** controls above the formatting toolbar to
   switch between Markdown text and its rendered view. Preview reflects the current
   editor contents and is read-only. Absolute HTTP and HTTPS links open in the
   system's default browser; other link types are not opened. CSV files have
   **Source** and editable **Table** modes. **First row is a header** is selected by default and can be
   unchecked; its editable values replace the numbered column headings and remain
   fixed when scrolling, filtering, or sorting. Click a column's sort button to
   sort ascending, descending, or restore file order. The arrow and table status
   show the current direction;
   sorting is case-insensitive text sorting and does not change file order.
   Use **Filter** to find rows containing text in any column, and drag a column
   header's right edge to resize it. Add rows or columns with the buttons; select rows and columns
   using their checkboxes, then use the single trash button and confirm removal.
   Selections include rows hidden by filtering. A CSV must retain at
   least one column. Adding a column fills missing cells in shorter rows.
   Malformed CSV is reported in Table mode. Switching modes, sorting, filtering,
   resizing, or changing the header setting does not save or change file contents.
   Cell edits and confirmed row/column changes update the source buffer; use
   **Save** to write them to disk.
   TXT files are edited as plain text and have no Markdown preview. **Add entry**
   is available for Markdown and TXT, but not CSV.

Source and template editors show line numbers for logical lines; wrapped lines
do not receive additional numbers. CSV Table continues to show record numbers.
Source mode shows Markdown characters literally and color-codes common syntax such
as headings, lists, emphasis, links, and code. Coloring is visual only and does not
change the Markdown or TXT. CSV columns are colored in Source and Table without
changing the data. In Markdown Preview, use a space after heading markers (for example,
`## Heading`) to create a heading; use `**text**` for bold inline text.

Unsaved template or project-settings changes may require **Save**, **Discard**,
or **Cancel** before navigation or exit; note drafts are kept separately.

The default templates use `{{DATE}}` and `{{DATETIME}}` placeholders. Before
saving a note or adding an entry, the app checks whether the file changed or
disappeared since it was opened or last saved. If so, it blocks the write and
keeps your in-app edits; copy them before reopening and reconciling the file.
Changes are not merged, and simultaneous writes may still race this check.
Note saves stage a replacement in the same folder before replacing the original,
so the app also needs permission to create and replace files in that folder.
Temporary or backup files can contain journal text; if cleanup fails, the app
reports their location. Keep backups: filesystem or power failures can still
affect data.

The interface uses a restrained cobalt-and-slate theme with rounded controls and
[Roboto](https://fonts.google.com/specimen/Roboto) under the
[SIL Open Font License](./assets/fonts/Roboto-OFL.txt) and
[Material Symbols Rounded](https://fonts.google.com/icons) under the
[Apache License 2.0](./assets/fonts/MaterialSymbols-LICENSE.txt). Both are bundled
locally; include their license files when distributing the application.

## Project files

- `settings\settings.json` — application and journal folder settings.
- `settings\daily-template.md` and `settings\entry-template.md` — default templates.
- `settings\project-templates\<id>\` — project-specific template files; IDs stay
  associated with projects when renamed or moved and files remain after removal.
- `settings\template-journal.md` and `settings\template-skill.md` — pre-existing
  files retained unchanged; the first development build does not use them.
- `src-tauri\` — Tauri v2 Rust commands, capabilities, configuration, and app icon.
- `web\` — React/TypeScript frontend, Vite configuration, and locally bundled UI fonts.
- `Google-Stitch-Screens\stitch_notes_journal\` — optional local design references;
  the original Stitch exports are not included in the repository.
- `ROADMAP.MD` — completed and future work, estimates, and open decisions.
- `packaging\` and `scripts\` — clean preview defaults and packaging script.
- `target\` and `dist\` — generated build and preview output, not source.
