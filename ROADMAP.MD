# Notes Journal App Roadmap

This is the project's working plan: checked items are completed, unchecked items
remain open, and milestones may contain both. Estimates are planning aids, not
release commitments. See the [README](./README.md) for current user-facing
instructions.

## Project status

| Area | Status | Next work |
| --- | --- | --- |
| Core journaling, projects, templates, and CSV | Implemented in the Tauri app | Finish the manual checks in milestones 1 and 2. |
| Markdown source and preview | Implemented | Validate remaining editor workflows; visual editing is planned. |
| Portable Windows distribution | `v0.1.0` and `v0.1.1` published as unsigned pre-releases | Continue clean-machine, upgrade, and data-safety testing. |
| Monthly AI summaries | Deferred | Define the provider, privacy boundary, and review workflow before implementation. |
| Browser-hosted edition | Exploration only | Assess feasibility before making a commitment. |

The `v0.1.1` pre-release adds a first-run guide, fixes CSV table focus while
typing, and opens HTTP(S) Markdown-preview links in the default browser. Windows
CI passed for its release commit. An isolated 0.1.0-to-0.1.1 upgrade preserved a
saved note and restored a recovery draft; other upgrade paths remain untested.

### Current priorities

1. Complete the unchecked manual workflow and data-safety checks in milestones
   1, 2, and 6, including error cases and offline use.
2. Validate the remaining editor and narrow-window behaviors in milestone 3;
   investigate WYSIWYG editing without risking Markdown content.
3. Continue release and upgrade testing, and measure startup time and idle
   memory (milestone 4).
4. Define the AI privacy and provider workflow before starting monthly summaries
   (milestone 5). Screenshots remain a separate future documentation task.

## 1. Product vision

Build a lightweight, memory-efficient Windows application for writing and organizing
Markdown and plain-text journal entries, alongside structured CSV files. The app
should make it quick to open today's note, add an entry, and return to other work,
while keeping the user's files readable and usable without the app.

## 2. Goals and principles

- **Local-first:** journal entries and structured notes remain ordinary Markdown,
  plain-text, or CSV files on the user's computer.
- **Lightweight:** minimize idle memory use, startup time, bundled dependencies, and
  background work.
- **Portable:** keep the application and its settings together in a user-accessible
  application folder.
- **User-controlled storage:** let the user choose and easily switch between
  journal project folders.
- **Customizable writing:** allow users to change the default daily and entry layouts.
- **Free sharing:** prepare the app for voluntary sharing with a small group of
  interested journalers; there are no current plans to profit from it.
- **Chronological navigation:** use dated files as the primary hierarchy rather than
  notebooks and pages.
- **Safe by default:** never replace existing journal content when opening or adding
  an entry.
- **AI is optional and future-facing:** the core journaling workflow must work without
  an account, network connection, or AI provider.

## 3. Target users and use cases

The app is for people who keep a regular journal or use dated Markdown or plain-text
notes for work, study, meetings, or personal projects.

Primary use cases:

1. Open the app and quickly add an entry to today's note.
2. Browse earlier notes using a folder/date tree.
3. Search journal content and narrow the visible file list to matching notes.
4. Use a customized entry layout, such as Meeting / Action Items or
   Reading / Thoughts.
5. Keep notes in a folder the user can back up, edit, or browse with other tools.
6. Switch between separate project folders, such as work, a topical study, or a
   personal journal, without changing how notes are organized inside each folder.
7. Browse, edit, and search plain-text `.txt` notes alongside Markdown notes.
8. Open CSV files stored in a project and read their structured data alongside
   journal entries, without changing the date-based organization of the journal.
9. In a future release, summarize a month of entries with an AI provider chosen by
   the user.

## 4. File and settings organization

### Journal files

The user chooses the journal root folder. Under it, the default layout is:

```text
Journal\
  YYYY\
    MM\
      DD.md
      DD.txt
      MM-summary.md
```

For example:

```text
C:\Apps\gh\notes-journal-app\Journal\2026\11\26.md
C:\Apps\gh\notes-journal-app\Journal\2026\11\11-summary.md
```

The monthly summary is stored alongside that month's daily notes as
`Journal\YYYY\MM\MM-summary.md` (for example, `Journal\2026\11\11-summary.md`).
The summary format and content requirements will be refined when the user provides
examples.

The application should create missing year and month folders as needed. Markdown
and plain-text files remain the source of truth; the app should not require a
separate database for basic journaling.
CSV files are supplementary structured data: show them where they are stored within
the project and do not move or convert them into dated journal entries.

### Multiple project folders

Allow users to save multiple project base folders and switch the active folder
quickly. Each project uses the same `YYYY\MM\DD.md` or `DD.txt` daily-note and
monthly-summary structure described above. CSV files remain supplementary data in
their existing locations. Projects remain separate folders and are not moved,
merged, or otherwise reorganized by the app. Persist the saved project folders and
the active project in application settings. Identify each project with a user-
editable name or alias and its folder path.

### Application settings

Keep settings and templates under the portable application folder:

```text
notes-journal-app\
  NotesJournal.exe
  .notes-journal-portable
  settings\
    settings.json
    daily-template.md
    entry-template.md
    project-templates\<id>\
      daily-template.md
      entry-template.md
```

The settings should include the saved project names and folder paths, the active
project, and other user preferences. The project settings UI should show three
project rows initially, each with two input fields labeled **Project Name/Alias**
and **Folder of the project**, and allow users to add more rows.
If the application folder cannot be written to, report the problem clearly rather
than silently losing settings. Portable releases use the marker file beside the
executable; continue testing read-only and moved-folder behavior.

The first development build uses `daily-template.md` and `entry-template.md`.
Pre-existing `template-journal.md` and `template-skill.md` files are retained
unchanged and are not yet used by the app.

## 5. Writing and template behavior

Use two templates with distinct responsibilities:

- **Daily template:** initial content for a newly created day's file, including its
  date heading.
- **Entry template:** content inserted whenever the user adds a new entry, including
  a timestamp and optional sections.

This separation avoids placing several empty entry placeholders in a new daily
file. Templates should support date/time substitution and be editable as Markdown.
Changing a template must not rewrite existing journal files.
Each saved project can have its own daily and entry templates under application
settings. Projects without custom templates use the defaults, and removing a
project leaves its template files intact.

### Default daily template

```markdown
## YYYY-MM-DD
```

### Default entry template

```markdown
### YYYY-MM-DD HH:MM

```

### Example work entry template

```markdown
### YYYY-MM-DD HH:MM

### Meeting

### Action Items

```

### Example study entry template

```markdown
### YYYY-MM-DD HH:MM

### Reading

### Thoughts

```

The app should add new entries without deleting or unexpectedly reformatting
existing content. The exact insertion position and blank-line behavior should be
consistent and covered by tests.

## 6. User experience

- Main window with a folder/date tree on the left and the selected note on the
  right.
- Group **File** and **Settings** in a conventional menu row above a
  separate journal/action row.
- Place **Source** and **Preview** controls directly beside the editing toolbar,
  with a clear active state and a consistent modern button hierarchy.
- Sort the entire tree chronologically: older years, months, and notes first, with
  monthly summaries after their daily notes.
- Provide three switchable ways to work with the selected note:
  - **Markdown/source mode:** edit the raw Markdown text.
  - **Preview mode:** read the rendered Markdown without editing it.
  - **Visual editor mode:** edit the rendered content in a WYSIWYG-style editor.
- Keep all three modes synchronized with the same Markdown file. Switching modes
  must not silently discard edits or damage Markdown the visual editor does not
  support.
- Keep the Source/Preview selector and editing-toolbar area in a fixed position
  across modes; reserve the toolbar row in Preview to avoid layout jumps.
- Edit `.txt` files as plain text; do not apply Markdown preview or visual-editor
  transformations to them.
- Provide a remembered word-wrap toggle shared by Markdown, TXT, and CSV Source,
  with horizontal scrolling when wrapping is off.
- Provide CSV Source and Table modes. Source allows editing raw CSV; Table displays
  an editable grid with row/column controls, resizing, filtering, and view-only
  sorting. Show the optional first row as the editable, fixed column headings, and use selection checkboxes and
  a single confirmed delete action for rows and columns. Switching modes, filtering, and sorting must
  not rewrite the file; table changes use the same unsaved buffer as Source.
- Apply presentation-only syntax coloring appropriate to each format: highlight
  Markdown syntax in Markdown source and Markdown-like text, and distinguish CSV
  columns with consistent, accessible colors in both Edit and Preview modes. Color
  must not change file contents.
- A small search field above the left-side file tree that searches the contents of
  Markdown and plain-text files under the selected journal root and filters the list
  to matching files. Clearing the search restores the normal tree.
- Put the active-project selector in the **Journal Folder** area so users can
  quickly switch between saved projects by name. Switching projects refreshes the
  tree and note view for that folder without changing its contents.
- In Settings, show three project rows initially, each with **Project Name/Alias**
  and **Folder of the project** input fields, and allow users to add more rows.
- Open or create today's note quickly.
- Add a timestamped entry using the active entry template.
- Browse and open existing Markdown and plain-text notes. Treat `.txt` files as
  plain text, preserving their contents and extension.
- Open CSV files in Source or Table mode so structured data can be reviewed
  alongside journal entries and deliberately edited when needed.
- Minimize to the Windows system tray (notification area), with a tray action to
  reopen the app.
- Provide a normal close/exit action so users can fully quit the application.
- Use a Material 3-inspired visual system with consistent color roles, spacing,
  typography hierarchy, interaction states, and accessible contrast. Use soft
  blue/gray surfaces and reserve yellow for unsaved-change status.
- Provide a button beside the current note's filename to open its containing folder
  in Windows File Explorer.
- Move lower-priority toolbar actions into a **More** menu at narrow widths instead
  of wrapping or scrolling.
- Use Joplin as a visual reference for a compact, icon-based editing toolbar while
  retaining the journal's own layout and time-based navigation.

## 7. Development milestones

**Current implementation status:** The Tauri desktop app supports journal file
operations, navigation and search, project settings, templates, source/preview
editing, and an editable CSV table. It includes note recovery and a Windows tray.
Storage and recovery have automated tests; additional desktop interactions, tray
edge cases, and clean-machine operation need further verification. WYSIWYG editing
remains planned, and portable distribution is an early preview.
An isolated Tauri release-build check verified creating a project folder, switching
projects, creating a CSV, and checkpointing an unsaved CSV edit before switching;
the original CSV remained unchanged. Subsequent testing confirmed draft recovery
and basic tray reopen/exit; CSV-specific recovery and tray-driven project switching
still need interactive verification.

### Milestone 1 — Core local journaling (in progress)

- [x] Create the Windows desktop application shell using Tauri.
- [x] Let the user select and persist a journal root folder.
- [x] Create the `YYYY\MM\DD.md` path and any missing directories.
- [x] Create a daily note from the daily template when it does not exist.
- [x] Open and edit existing Markdown notes.
- [x] Add a new entry using the entry template without losing existing content.
- [x] After the first-run guide, open or create today's Markdown note for the
  active project at startup, restoring its unsaved draft if present.
- [x] Add an editable, removable Getting Started note for new default journals
  without adding it to existing journals or recreating a deleted guide.
- [x] Launch the desktop UI and verify journal-folder selection.
- [ ] Manually test note creation, editing, saving, and save/close behavior.

**Exit criteria:** a user can select a folder, create today's note, add multiple
entries, close and reopen the app, and verify that the Markdown files contain the
expected text. Automated storage tests pass; manual desktop verification remains.

### Milestone 2 — Browse and customize (in progress)

- [x] Add a left-side year/month/file tree for Markdown notes.
- [x] Include `.txt` files alongside `.md` files in the tree and content search.
- [x] Open, edit, and save `.txt` files as plain text without changing their
  contents or extension.
- [x] Support creating a daily `.txt` note and adding entries; keep Markdown as the
  default for new notes unless the user chooses otherwise.
- [x] Add a sidebar + menu for creating or opening today's Markdown, TXT, or CSV
  note; new daily CSV files use configurable default headings, with `[]` to opt
  into an empty CSV.
- [ ] Manually verify `.txt` notes appear in the correct date folders and remain
  unchanged when opened, edited, and saved.
- [x] Discover and show `.csv` files in their existing project folders without
  changing the year/month organization of journal notes.
- [x] Make project-root CSV files easy to find without placing them artificially
  into the date-based tree.
- [x] Add CSV Source mode and an editable Table mode, preserving pending edits when
  switching modes.
- [x] Keep CSV cells and headers focused while typing, including edits in a
  sorted or filtered table; the CSV editor fix was confirmed by the user.
- [x] Provide table filtering, view-only sorting, column resizing, and confirmed
  row and column removal; support adding rows and columns.
- [x] Keep CSV Source unaligned while retaining presentation-only column colors.
- [x] Color-code CSV columns in the source editor and table; keep coloring
  presentation-only and accessible.
- [x] Handle standard CSV quoting, escaped quotes, and embedded line breaks.
- [ ] Manually verify a dropped-in CSV can be previewed without modification and
  edited and saved without losing CSV structure or data.
- [x] Add Settings rows for project name/alias and folder path (three rows
  initially, with an option to add more).
- [x] Add a project selector to the **Journal Folder** area and make switching
  between saved projects quick.
- [x] Allow confirmed project removal in Settings without deleting journal files;
  keep at least one project and switch to an available project if the active one
  is removed. Apply removals when settings are saved.
- [x] Refresh navigation and the current-note view when switching projects, and
  preserve unsaved note edits in recovery drafts.
- [ ] Manually verify that each project keeps the same folder structure and that
  switching does not alter files in either project.
- [x] Sort years, months, and daily notes chronologically; list monthly summaries
  after daily notes.
- [ ] Manually verify oldest-to-newest ordering in the updated app window.
- [x] Open a note by selecting it in the tree and refresh the tree on demand.
- [x] Add compact folder and file glyphs to the navigation tree.
- [x] Display Markdown, text, and CSV files in dated folders with distinct icons.
  Markdown and TXT contents are searchable.
- [x] Remove disclosure chevrons; clicking anywhere on a folder row toggles it.
- [x] Make the navigation scroll area use the pane width to prevent its scrollbar
  from overlapping file labels.
- [ ] Manually verify scrollbar placement with a long list that requires scrolling.
- [x] Open the selected note's containing folder from a button beside its filename.
- [ ] Manually verify that the button opens the selected note's folder in Explorer.
- [x] Manually verify that the tree displays existing years, months, and notes.
- [x] Search Markdown contents case-insensitively on demand and filter the tree to
  matching files.
- [x] Expand folders containing matches and restore current year/month expansion
  when clearing search.
- [ ] Manually verify search input, filtered results, and clearing the filter.
- [x] Edit daily-note and entry templates in the app and save them under `settings`.
- [x] Substitute date and time values when creating notes and entries.
- [x] Report template read and write errors.
- [x] Manually verify that the template editor opens and loads both template files.
- [ ] Manually verify template saving and its effect on future notes and entries.
- [x] Validate unsupported or malformed template placeholders and provide recovery
  guidance.

**Exit criteria:** users can navigate existing notes, find a note by text in its
Markdown or plain-text content, customize future notes without changing notes
already written, quickly switch between saved project folders that each retain the
standard folder structure, and work with `.txt` notes without converting them to
Markdown. Users can switch between editing CSV source and an editable table,
with column colors, without changing the journal's time-based organization.

### Milestone 3 — Switchable Markdown editing modes (in progress)

- [x] Group File and Settings above the journal/action toolbar.
- [x] Place Source/Preview controls directly above the formatting toolbar.
- [x] Manually review the refreshed menu layout and button styling.
- [x] Keep editor controls in fixed positions when switching Source and Preview.
- [x] Add Markdown/source mode.
- [x] Add rendered, read-only preview mode.
- [x] Open absolute HTTP(S) preview links in the system default browser.
- [x] Allow switching between source and preview for the same note.
- [x] Add an editor-local Source toolbar for heading, inline, list, task, and link
  formatting.
- [x] Use larger outlined toolbar buttons with explicit labels.
- [x] Add an overflow menu for formatting actions at narrow widths instead of
  wrapping or scrolling.
- [x] Manually verify the formatting toolbar appears inside the Source editor.
- [ ] Manually verify controls remain accessible after resizing the window narrow.
- [ ] Manually review the larger button styling and labels.
- [ ] Manually verify toolbar actions and selection/caret behavior in the UI.
- [x] Add Ctrl+B, Ctrl+I, and Ctrl+K shortcuts for Bold, Italic, and Link in Source mode.
- [x] Add Ctrl+S, Ctrl+O, and Ctrl+Q for Save, Open, and normal Exit.
- [x] Add Ctrl+Enter and a clock toolbar action for appending a timestamped
  section using the active Entry template.
- [x] Add presentation-only syntax highlighting for Markdown headings, lists,
  emphasis, links, and code in Source mode.
- [x] Support Markdown-like syntax highlighting in `.txt` without converting or
  rewriting the file.
- [ ] Add WYSIWYG-style visual editing mode.
- [x] Keep the same note buffer when switching source and preview.
- [x] Expand the source editor to use available window space.
- [x] Add a vertical scroll area for long Source-mode notes.
- [ ] Manually verify long-note scrolling after resizing the window.
- [x] Improve preview heading hierarchy and strong-text contrast.
- [ ] Verify that preview also fills the editor area.
- [ ] Manually verify Markdown headings and bold text in Preview.
- [ ] Manually verify preview rendering and edit preservation.
- Preserve Markdown constructs that are not supported by the visual editor; do not
  silently remove or rewrite content during a mode switch.
- Use accessible, consistent syntax colors without changing the underlying Markdown,
  text, or CSV data.

**Exit criteria:** users can edit a note in source or visual mode, inspect it in
preview mode, switch between modes, and save without losing text or unsupported
Markdown.

### Milestone 4 — Portable packaging, quick access, and distribution (in progress)

- [x] Package a portable Windows release containing the executable and embedded
  starter defaults, but never developer settings or anyone's journal data.
- [x] Decide on a source license for now (none) and include third-party dependency
  notices. Revisit the source-license decision before future releases.
- [x] Add app identity/version information and clear install, update, and data-location
  instructions.
- [x] Publish a free, versioned Windows package through GitHub Releases, with release
  notes and a checksum.
- [x] Document runtime requirements and test installation and startup on a clean Windows
  environment.
- [x] Add system-tray minimize and reopen behavior; verify it in the Windows
  desktop UI.
- [ ] Measure idle memory and startup time, define targets, and continue testing
  clean exit and tray edge cases.

#### GitHub publication strategy

Use GitHub as two separate channels: the repository holds source and build
instructions; GitHub Releases holds versioned download artifacts. A Tauri desktop
build is not a website and cannot be run by visiting a GitHub Pages URL. A
browser-hosted edition would require the separate WebAssembly feasibility work
listed under Later possibilities.

The repository is public, so pushed commits and their history are publicly
accessible immediately, even without a GitHub Release. Before pushing:

- [ ] Review the proposed commit and Git history for personal paths, journal
  content, settings, credentials, and other private data; run secret scanning.
- [x] Confirm the owner has rights to distribute the Stitch-based interface;
  keep the original exports local.
- [x] Review the bundled font licenses and include their notices.
- [x] Decide on a source license: none for now.
- [ ] Verify the README describes the current app.

1. **Prepare the repository.** Review the tracked-file list and `.gitignore`; keep
   `Journal\`, `settings\`, recovery drafts, `.env` files, build output, and
   generated packages out of commits. Review for secrets and ensure the README
   distinguishes implemented behavior from roadmap items. Before a release, review
   dependency license notices and applicable Google Stitch terms and design-asset
   rights, and revisit the app's source license.
2. **Windows CI gate.** The workflow runs on pull requests and pushes using locked
   npm dependencies, Rust formatting and workspace tests, frontend tests and
   build, and a Windows Tauri build. The GitHub-hosted run for the `v0.1.1`
   release commit `f113aa2` passed; CI does not package or publish a release.
3. **Create a portable release candidate.** The Tauri packaging script produces a
   versioned ZIP and SHA-256 checksum with the executable, portable marker, user
   instructions and third-party notices. Do not commit the ZIP or executable to
   the source tree.
4. **Test locally first.** Build from a clean checkout, inspect the archive
   contents, then install/unpack and exercise startup, project switching, template
   edits, note saves, recovery, and tray behavior on a clean Windows account. Confirm
   updates preserve the user's data and that the package contains no developer
   settings, journals, or recovery drafts. Prepare a draft/pre-release only after
   this gate passes. An isolated checkout passed the automated tests and built a
   preview ZIP with the expected entries and a matching checksum on the existing
   development machine. A clean-Windows test found a Ctrl+Enter focus issue;
   the tester confirmed the fix in a subsequent private preview. The tester also
   reported successful note save/reopen, project switching, draft recovery,
   tray reopen/exit, and replacing the executable while preserving test data.
   An isolated `v0.1.0` to `v0.1.1` upgrade preserved a saved note and restored
   an unsaved draft, which was then saved successfully. Other upgrade paths have
   not been tested.
5. **Decide audience and signing before public release.** Start with a private
   test outside GitHub if needed; the repository is already public. Decide whether
   to obtain code signing; if unsigned, document the publisher/SmartScreen
   experience honestly and do not imply the app is signed.
6. **Publish deliberately.** Use a reviewed version tag (for example `v0.1.0`),
   human-readable release notes, the portable ZIP, and its checksum. Prefer a
   draft release for final inspection before publishing. Keep release permissions
   limited to the release workflow and do not place credentials or signing
   certificates in the repository.

The first release was an unsigned Windows x64 portable ZIP, version `v0.1.0`,
marked as a pre-release. Version `v0.1.1` is also published as an unsigned
pre-release with a first-run guide and CSV and link fixes. The owner confirmed
rights to distribute the Stitch-based interface; the original exports remain
local. No project source license has been selected.

The Windows-filtered Rust dependency metadata includes MPL-2.0 and Unicode-3.0
licenses, among others. The MPL-2.0 crate `option-ext` appears in the Windows
runtime dependency tree. The frontend production lockfile entries are
predominantly MIT-licensed. License metadata alone does not capture every notice.
The Rust notices include build dependencies and use published or versioned
upstream notices for identified missing attributions. The frontend notices cover
installed production dependencies. The packaging script checks their lockfile
hashes; update and review the notices when dependencies change. The Rust notices
include links to MPL-2.0 source packages, including the runtime
dependency [option-ext](https://crates.io/crates/option-ext/0.2.0).
The Windows build also statically links the WebView2 loader. Its bundled library
matches the Microsoft WebView2 SDK 1.0.3800.47 by SHA-256; the SDK's license
notice is included in preview packages.
Tauri's Windows build configuration also defaults to statically linking the Visual
C++ runtime. The installed build tools are Visual Studio Community 2022; see
Microsoft's [redistribution guidance](https://learn.microsoft.com/en-us/visualstudio/releases/2022/redistribution).

**Exit criteria:** an interested user can download the free versioned package,
understand its requirements and data locations, run it without an installer where
practical, and reopen it from the tray. The release includes the app and defaults
but no developer/user journal data.

### Milestone 5 — Monthly summaries (deferred; AI design undecided)

- Monthly summaries are not part of the current Tauri parity/release gate. Defer
  implementation until the AI execution model and privacy boundary are designed.
- Keep the Notes Journal core usable without AI, an account, or a network connection.
- Prefer an in-app provider-neutral summary workflow as the product capability;
  treat an agent skill as optional rather than requiring users to install Copilot.
- Decide what “skill” means before implementation: a Copilot Agent Skill for a
  compatible host, a provider-neutral prompt/workflow bundled with the app, or
  both. A skill package does not itself provide an AI model, credentials, or
  permission to send journal content.
- Define the boundary between the app and any skill/provider: selected month,
  explicitly reviewed input notes, output format, user confirmation, and where the
  result is saved. Never silently transmit a journal or all notes.
- Let the user select a month and review the notes that will be included.
- Generate a summary without modifying the source notes.
- Save the summary as `Journal\YYYY\MM\MM-summary.md`, alongside that month's daily
  notes. Refine the summary format based on user-provided examples.
- Make AI provider configuration and use explicit and opt-in.
- Explain what content leaves the device before sending any entries to an external
  provider.

**Exit criteria:** a user can review the input month, request a summary, and keep or
discard the result without altering original journal files.

**Design spike before implementation:** gather representative summary examples;
compare direct provider integration, local-model support, and optional Copilot
Agent Skill workflows; document data flow, credential storage, cancellation and
error behavior, and whether a companion skill should ship separately. Re-estimate
this milestone after the spike. This uncertainty does not block the Tauri desktop
migration or the first non-AI release.

### Milestone 6 — Tauri desktop app (in progress)

Tauri is the sole supported interface. Preserve compatibility with existing
settings, journals, and recovery drafts while completing workflow and data-safety
validation.

The optional, untracked Google Stitch exports in
`Google-Stitch-Screens\stitch_notes_journal\` are visual references for the Tauri
interface. The owner confirmed rights to distribute the interface; the original
exports remain local:

- `notes_journal_design_system.md` — colors, typography, spacing, and interaction
  guidance.
- `notes_journal_main_workspace\code.html` — main workspace.
- `notes_journal_application_settings\code.html` — application settings.
- `notes_journal_csv_table_editor\code.html` — CSV table editor.
- `notes_journal_template_editor\code.html` — template editor.
- `notes_journal_search_recovery_drafts\code.html` — search and recovery drafts.
- `notes_journal_unsaved_changes_dialog\code.html` — unsaved-changes dialog.

These are design references, not production-ready frontend components. The HTML
prototypes load Tailwind CSS and fonts from external CDNs; the Tauri app instead
bundles its frontend styles, fonts, and icons locally.

#### Feature coverage to preserve beyond the mockups

The screens cover the main workspace, project settings, templates, CSV table,
search/recovery-draft list, and a save/discard/cancel dialog. They are static
prototypes, not the implemented app. The following current or planned requirements
are not shown, or are only suggested, and must be preserved or validated:

- **File menu and keyboard workflows:** Open an existing file, normal Exit, discard
  note changes and reload from disk, and the `Ctrl+O`/`Ctrl+Q` shortcuts. The
  mockups show Save and some editor shortcuts, but not these complete flows.
- **Draft safety:** automatic recovery cadence, draft restoration after restart,
  preserving drafts on note/project switches, explicit note-discard behavior, and
  blocking navigation/exit when a recovery write fails. The draft list is shown,
  but these lifecycle/error states are not.
- **External file conflicts:** prevent saving over a note changed or removed outside
  the app, while retaining the user's in-app edits and clearly reporting the issue.
- **Confirmations and validation:** confirm project removal without deleting its
  folder, confirm selected CSV row/column deletion, enforce at least one remaining
  project and CSV column, and show malformed-CSV and file/settings/template
  read/write errors. The template screen shows placeholder validation, but not all
  of these cases.
- **Create/open details:** the add-today action must offer the supported Markdown,
  TXT, and CSV workflows; preserve existing files; apply project templates and
  configured CSV headers only to newly created files; and keep Add entry's
  immediate-save behavior.
- **Windows lifecycle:** native tray reopen and Open/Exit actions, normal close,
  and the fallback if tray startup fails. A settings toggle alone does not specify
  these interactions.
- **Important UI states:** empty journal, no search matches, invalid/missing
  folders, save/recovery failures, malformed files, narrow-window layout, and
  scrolling through long notes need explicit designs and validation.
- **Unrepresented future work:** the WYSIWYG Markdown editor is not in these
  screens. The tree includes a monthly-summary filename, but no generation/review
  flow, provider opt-in, or external-data disclosure; keep these as planned work,
  not implied current functionality.

- [x] Record the Stitch design system and screen exports as the UI reference.
- [x] Record functional coverage gaps to check during Tauri implementation.
- [x] Choose React, TypeScript, and Vite for the Tauri v2 app.
- [x] Retire the eframe interface and its build and packaging paths.
- [x] Expose shared Rust storage operations through Tauri commands for workspace
  loading, note opening/creation, searching, recovery checkpoints, saving, and
  timestamped entries.
- [x] Build the first Stitch-styled workspace slice with Markdown/TXT/CSV source
  editing, Markdown preview and formatting, search, note creation, saving, and
  recovery checkpoints.
- [x] Port project settings and switching, configured daily CSV headers, and
  remembered word-wrap preference.
- [x] On project switch, open its newest daily Markdown note; create today's
  Markdown note only when the project has no daily Markdown files.
- [x] Port global and project-specific template editing, placeholder validation,
  and isolated project template copies.
- [x] Add explicit note discard/reload with recovery-draft verification.
- [x] Port CSV Table mode with editable cells and headers, filtering, view-only
  sorting, column resizing, and confirmed row/column removal.
- [x] Add presentation-only Markdown/TXT and CSV Source highlighting.
- [x] Add Windows tray minimize/reopen and explicit Exit behavior with a taskbar
  fallback if tray startup fails.
- [x] Replace browser-native confirmations for project removal, CSV deletion,
  note discard, settings/template discard, and exit with a shared Stitch-styled
  confirmation dialog.
- [x] Serialize Tauri recovery writes, preserve newer edits during checkpoints, and
  remove reverted drafts only when the on-disk note has not changed.
- [x] Stage note saves before replacing the original; expose exit confirmations
  while settings or templates are open.
- [x] Port Markdown/TXT/CSV open, create, edit, and save; Markdown preview and
  formatting; note search, timestamped entries, explicit discard/reload, and
  recovery-draft checkpoints using the existing storage formats.
- [ ] Complete remaining empty/error states using the Stitch screens as visual
  guidance.
- [x] Test basic note save/reopen, project switching, draft recovery, and tray
  reopen/exit on a clean Windows account using disposable journals.
- [ ] Extend manual validation of close, minimize-to-tray, tray-driven project
  switching, recovery checkpoints, and exit confirmations, including tray Exit.
- [x] Bundle frontend styles, fonts, and icons locally.
- [ ] Verify normal operation without network access.
- [ ] Capture polished screenshots of the running Tauri app (workspace, settings,
  templates, and CSV table) and embed them in the README using repository-local
  image files.
- [ ] Validate Tauri workflows and data safety against the documented requirements.

**Exit criteria:** the Tauri app provides the current core workflows, retains
compatibility with existing settings and journal files, recovers unsaved drafts,
and runs with all UI assets bundled locally.

### Later possibilities

- Additional AI providers and AI-assisted help developing thoughts.
- Additional templates and shortcuts.
- A keyboard shortcut to bring Notes Journal to the foreground; decide whether it
  should work system-wide and how it should be configured.
- **Investigate a browser-hosted edition:** assess compiling the shared Rust
  storage/application core to `wasm32-unknown-unknown` and serving a separate
  web frontend at a URL. Tauri itself runs inside its desktop WebView and is not
  the browser deployment target. A web edition would need browser-compatible file
  access and persistence in place of native filesystem, Explorer, and tray
  operations; verify permissions, data privacy, offline behavior, and whether a
  backend is needed before committing to this direction. Start with a technical
  feasibility spike rather than promising feature parity.

These are beyond the milestones above and are not required for the initial release.

## 8. Level-of-effort estimate

These are original rough milestone estimates, not estimates of remaining work or
delivery commitments. They predate the completed Tauri migration and releases and
should be re-estimated before scheduling. A person-day means
one developer's focused workday (approximately 6–8 hours). Estimates include
implementation, focused tests, and basic polish for each milestone.

| Work area | Estimated effort | Relative effort |
| --- | ---: | --- |
| UI toolkit selection and app-shell spike | 2–4 person-days | Small |
| Milestone 1 — Core local journaling | 5–8 person-days | Medium |
| Milestone 2 — Browse and customize | 5–9 person-days | Medium |
| Milestone 3 — Switchable Markdown editing modes | 10–20 person-days | Large |
| Milestone 4 — Portable packaging and GitHub distribution | 6–10 person-days | Medium–large |
| Milestone 5 — Monthly AI summaries | 5–10 person-days | Medium–large |
| **Total** | **33–61 person-days** | **About 7–13 full-time weeks** |

### Estimate assumptions and risks

- One experienced developer working full-time on a Windows-only first release.
- The app uses local files, with no synchronization, accounts, or mobile version.
- The monthly summary milestone supports one AI provider initially; the summary
  examples, provider, and skill relationship have not yet been selected. Treat
  this as an estimate assumption, not a decided architecture.
- Tauri is selected for the UI; the WYSIWYG Markdown editor is not yet selected.
- The WYSIWYG mode is the largest uncertainty. Preserving unsupported Markdown
  through visual edits may require a constrained editor, specialized parsing, or a
  prototype before the approach is clear.
- Add approximately **25–35% contingency** for toolkit integration, editor
  round-tripping, and Windows packaging/distribution unknowns. This makes the broad
  planning range about **41–83 person-days (8–17 full-time weeks)**.
- Re-estimate after the toolkit/editor spike and after reviewing the monthly
  summary examples. Supporting more AI providers or richer Markdown constructs
  would increase the estimate.

## 9. Quality requirements

- Preserve existing files and content when opening, editing, or adding entries.
- Automatically checkpoint unsaved Markdown, TXT, and CSV note edits, retain
  drafts across note and project switches, and open today's Markdown note for the
  active project at startup after the first-run guide, without overwriting existing
  files. Other drafts remain available in the sidebar. Offer explicit note-discard
  confirmation. Drafts are plaintext in application settings; edits since the latest checkpoint may be lost
  in a crash. Template and settings changes still prompt on exit.
- Report file, settings, and template errors clearly.
- Keep journal data in plain Markdown, text, or CSV with no required proprietary
  format.
- Do not alter files merely by opening or previewing them; save CSV edits explicitly
  in CSV format and report errors when a CSV cannot be read, edited, or displayed.
- Avoid unnecessary background polling, indexing, or network activity.
- Keep search responsive without loading the entire journal into memory; search
  line-by-line on demand and consider indexing only if measured performance
  requires it.
- Measure startup time and idle memory during development; define numeric targets
  once the UI framework and packaging approach are selected.
- Test date/time formatting, month/year boundaries, new-file creation, appending
  entries to existing files, `.md`/`.txt` file handling, CSV reading and editing,
  and date-tree listing. Include CSV quoting and embedded-line-break cases.
- Test that switching Markdown and CSV modes preserves edits, CSV structure, and
  unsupported Markdown, and that syntax coloring never changes saved content.

## 10. Decisions and open questions

1. **Chosen:** use Tauri with React and TypeScript for the desktop interface.
2. **Chosen:** portable releases use an application folder containing the
   executable, marker, settings, and default journal.
3. How should the app improve its handling of a read-only or moved app folder?
4. **Chosen:** note saves are explicit; unsaved note edits are checkpointed as
   recovery drafts. Continue validating failure and recovery cases.
5. What are acceptable startup-time and idle-memory targets?
6. For monthly summaries, should AI run through an in-app provider integration, an
   optional local model, a companion agent skill, or a combination? Which providers
   and local-only options should be supported?
7. Which Markdown editor component or approach can provide WYSIWYG editing while
   preserving unsupported Markdown and keeping the app lightweight?
8. Which software license should cover the app and its source repository?
9. Should future Windows release binaries be code-signed, and what GitHub release
   cadence is desired? The repository is public and current previews are unsigned.
10. **Chosen:** React and TypeScript; the Google Stitch exports remain design
    references rather than production components.
11. If a companion monthly-summary skill is offered, should it be a Copilot Agent
    Skill for compatible hosts, or a provider-neutral prompt/workflow distributed
    alongside the app?
