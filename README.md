# Notes Journal

Notes Journal is a local-first Windows app for writing dated Markdown journal
entries. Markdown, plain-text, and CSV files stay as ordinary files that can be
opened and backed up independently of the app.

## Current status

The first Rust development build includes automated storage, navigation, formatting,
highlighting, shortcut, project-settings, and template-validation tests. The
window, journal-folder selection, and left-side tree have been manually verified.
The source editor layout, filename/folder button, and labeled formatting toolbar
have been visually checked with an existing note, without editing it. Search
behavior, template saving, opening the folder in Explorer, and preview rendering
still need verification. The compact
blue/gray theme, smaller buttons, folder/file icons, arrow-free rows, and denser
navigation pane have been visually reviewed; the yellow unsaved indicator and
preview surface still need review. A development preview package can be built,
but a redistributable release has not yet been validated.

### Implemented in the first development build

- Save named project folders and switch between them from the journal-folder bar.
- Manage project names and folders on the application settings page.
- Open or create today's note as `YYYY\MM\DD.md` (default) or `YYYY\MM\DD.txt`.
- Edit Markdown source and save it.
- Add a timestamped entry using the entry template.
- Keep existing note contents when opening a note that already exists.
- Automatically keep and restore unsaved Markdown, TXT, and CSV note drafts
  across note/project switches and app restarts.
- Minimize to the Windows notification area; click the tray icon to reopen the
  app or right-click it for Open and Exit.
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

### Planned

- Edit rendered Markdown in a WYSIWYG-style mode.
- Add more formatting keyboard shortcuts; Bold, Italic, and Link currently support
  Ctrl+B, Ctrl+I, and Ctrl+K.
- Add a keyboard shortcut to bring the app to the foreground.
- Generate monthly AI summaries at `YYYY\MM\MM-summary.md`.
- Prepare a free, licensed, portable Windows package for interested users through
  GitHub Releases; release access and visibility are still undecided.

See [ROADMAP.MD](./docs/ROADMAP.MD) for milestone status, estimates, and design decisions.

## Running from source

The initial implementation uses Rust with eframe/egui. Install the Rust toolchain.
On a fresh checkout, create the local settings folder and copy any missing starter
templates without replacing existing files:

```powershell
New-Item -ItemType Directory -Force settings | Out-Null
if (-not (Test-Path settings\daily-template.md)) { Copy-Item packaging\defaults\daily-template.md settings\ }
if (-not (Test-Path settings\entry-template.md)) { Copy-Item packaging\defaults\entry-template.md settings\ }
```

Then from the project folder run:

```powershell
cargo run
```

For an optimized development executable:

```powershell
cargo build --release
```

To create a clean development preview under `dist\notes-journal-app`:

```powershell
.\scripts\package-preview.ps1
```

The script builds the release executable and includes clean starter templates and
font licenses, not personal settings or journals. It refuses to overwrite an
existing preview folder. Portable runtime testing and third-party dependency
license notices remain to be completed before public distribution.

In Git, local `settings`, the default `Journal`, build outputs, distribution
folders, and any legacy nested repository folder are ignored. If another project
folder is placed inside this workspace, review and ignore it separately before
committing; journal content may be private.

## Using the current development build

Unsaved Markdown, TXT, and CSV notes are copied to recovery storage approximately
every two seconds while editing, and immediately before switching notes or
exiting. The last open note is restored on launch; other drafts are available
under **Unsaved drafts** in the sidebar. The original files remain unchanged
until **Save**. Use **File > Discard note changes...** to discard a draft and
reload the file. Template and project-settings changes still prompt on exit.

Drafts contain both note text and the original saved text in plaintext under
`settings\recovery`; the open-note path is stored in `settings\session.json`.
Protect and back up these files like your journals. A crash can lose edits made
since the most recent recovery write; recovery write failures are shown in the
app and block navigation or exit with unprotected note edits. Avoid running
multiple app instances against the same settings folder: their session and draft
writes are not coordinated.

On Windows, minimizing hides the window in the notification area. Click the
Notes Journal tray icon to reopen it, or right-click the icon and choose **Open
Notes Journal** or **Exit**. The window's Close button and **File > Exit** quit
normally. Windows may put the icon behind the hidden-icons arrow. If the tray
cannot start, the app reports the error and minimizes to the taskbar instead.

1. Start the app.
2. Select **Settings** to edit project names and folders. Three rows are available
   initially, with an option to add more; each populated row needs a name and an
   existing folder. Save the settings, then use the project-name menu beside
   **Journal folder** to switch projects. **Change** changes the active project's
   folder. Settings are saved in `settings\settings.json`; an existing journal
   folder is retained as the initial project named **Journal**.
   To remove a project, choose **Manage projects...** in the project menu (or open
   **Settings**), select **Remove** on its row, confirm, then **Save settings**.
   Removing a project never deletes its folder or files. At least one project must
   remain; removing the active project switches to the first available remaining
   project when settings are saved. Unsaved note changes are kept as drafts.
3. Use **File > Open...** to choose an existing Markdown, TXT, or CSV file, or
   select **Open today's note** for Markdown. Use **File > Open today's TXT note**
   to create or open a separate TXT note. A missing note is created at
   `Journal\YYYY\MM\DD.md` or `DD.txt` using the active project's daily template.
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
8. Select **Add entry** to append a timestamped section from
   the active project's entry template. The new entry is saved immediately.
9. Use the **Source** and **Preview** controls above the formatting toolbar to
   switch between Markdown text and its rendered view. Preview reflects the current
   editor contents and is read-only. CSV files have **Source** and editable
   **Table** modes. **First row is a header** is selected by default and can be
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

The interface uses [Roboto](https://fonts.google.com/specimen/Roboto) under the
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
- `docs\ROADMAP.MD` — completed and future work, estimates, and open decisions.
- `packaging\` and `scripts\` — clean preview defaults and packaging script.
- `target\` and `dist\` — generated build and preview output, not source.
