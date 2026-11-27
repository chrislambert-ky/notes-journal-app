# Notes Journal App Roadmap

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
  settings\
    config.toml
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
than silently losing settings. Confirm the exact portable-folder and fallback
behavior during implementation.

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

**Current implementation status:** The Rust/egui desktop shell, Milestone 1 file
operations, and Milestone 2 navigation tree and content-search logic are implemented.
The template editor, source/preview modes, and Source-mode formatting toolbar are
implemented. Project settings and switching are implemented. TXT and CSV files
can be opened and edited; CSV has an editable table. Automated
tests cover storage, navigation, formatting, highlighting, shortcuts, projects,
and template validation. Automatic note recovery and Windows notification-area
support are also implemented and covered by focused automated tests; tray reopen
and normal close were manually checked in an isolated copy.
The window, journal-folder picker, and navigation
tree have been manually verified. The template editor has been opened and its files
loaded. The source editor layout, filename/folder button, and formatting toolbar
have been visually checked with an existing note, without editing it. Search
behavior, template saving, opening the folder in Explorer, and preview rendering
still need verification. The menu layout, refreshed buttons, Markdown
syntax colors, Ctrl+B shortcut, and stable Source/Preview toolbar positioning have
been visually checked; long-note scrolling still needs a direct interaction test.
The formatting toolbar and navigation icons use Google Material Symbols Rounded
with Roboto for interface text; the Source layout has been visually inspected, while mode switching and
narrow-window overflow still need a direct check after this refresh.
The
compact blue/gray theme, smaller buttons, folder/file icons, arrow-free rows, and
denser navigation pane have been visually reviewed; the yellow unsaved indicator
and preview surface still need review.
Milestone 2 UI verification and WYSIWYG editing remain planned. Milestone 4 is
partially implemented but portable distribution is not release-ready.

### Milestone 1 — Core local journaling (in progress)

- [x] Create the Windows desktop application shell using Rust and egui.
- [x] Let the user select and persist a journal root folder.
- [x] Create the `YYYY\MM\DD.md` path and any missing directories.
- [x] Create a daily note from the daily template when it does not exist.
- [x] Open and edit existing Markdown notes.
- [x] Add a new entry using the entry template without losing existing content.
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
- [ ] Manually verify `.txt` notes appear in the correct date folders and remain
  unchanged when opened, edited, and saved.
- [x] Discover and show `.csv` files in their existing project folders without
  changing the year/month organization of journal notes.
- [x] Make project-root CSV files easy to find without placing them artificially
  into the date-based tree.
- [x] Add CSV Source mode and an editable Table mode, preserving pending edits when
  switching modes.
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

- Package a portable Windows release containing the executable and default
  templates/settings, but never developer settings or anyone's journal data.
- Choose a project license and include third-party dependency notices.
- Add app identity/version information and clear install, update, and data-location
  instructions.
- Prepare a free, versioned Windows package for interested friends through GitHub
  Releases, with release notes.
- Decide whether the repository/release is public or limited to invited users, and
  whether binaries need code signing.
- Document runtime requirements and test installation and startup on a clean Windows
  environment.
- [x] Add system-tray minimize and reopen behavior; verify it in the Windows
  desktop UI.
- Verify that the application uses little memory while idle and exits cleanly.

**Exit criteria:** an interested user can download the free versioned package,
understand its requirements and data locations, run it without an installer where
practical, and reopen it from the tray. The release includes the app and defaults
but no developer/user journal data.

### Milestone 5 — Monthly summaries (planned)

- Let the user select a month and review the notes that will be included.
- Generate a summary without modifying the source notes.
- Save the summary as `Journal\YYYY\MM\MM-summary.md`, alongside that month's daily
  notes. Refine the summary format based on user-provided examples.
- Make AI provider configuration and use explicit and opt-in.
- Explain what content leaves the device before sending any entries to an external
  provider.

**Exit criteria:** a user can review the input month, request a summary, and keep or
discard the result without altering original journal files.

### Later possibilities

- Additional AI providers and AI-assisted help developing thoughts.
- Additional templates and shortcuts.
- A keyboard shortcut to bring Notes Journal to the foreground; decide whether it
  should work system-wide and how it should be configured.

These are beyond the milestones above and are not required for the initial release.

## 8. Level-of-effort estimate

These are rough planning estimates, not delivery commitments. A person-day means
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
  examples and provider have not yet been selected.
- eframe/egui is selected for the initial UI; the WYSIWYG Markdown editor is not yet
  selected.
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
  drafts across note and project switches, and restore the open note at startup
  without overwriting the original file. Offer explicit note-discard confirmation.
  Drafts are plaintext in application settings; edits since the latest checkpoint
  may be lost in a crash. Template and settings changes still prompt on exit.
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

## 10. Decisions to make before implementation

1. **Chosen for the initial development build:** use Rust with eframe/egui for a
   desktop window without an embedded WebView. A WinUI prototype is not planned.
2. Does portable mode mean a single executable or an application folder containing
   the executable and `settings` directory?
3. What should happen if the app folder is read-only or moved?
4. Should the editor save continuously, on an explicit action, or both?
5. What are acceptable startup-time and idle-memory targets?
6. For monthly summaries, which AI providers and local-only options should be
   supported?
7. Which Markdown editor component or approach can provide WYSIWYG editing while
   preserving unsupported Markdown and keeping the app lightweight?
8. Which software license should cover the app and its source repository?
9. Should Windows release binaries be code-signed, and what repository visibility
   and GitHub release cadence are desired?
