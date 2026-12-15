use chrono::Local;
use notes_journal_app::storage::{
    self, AppSettings, DailyFormat, JournalMonth, JournalYear, NoteDraft, Project,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use std::sync::Mutex;
use tauri::{Emitter, Manager, State, WindowEvent};

struct TrayState {
    available: AtomicBool,
    #[cfg(windows)]
    icon: Mutex<Option<tauri::tray::TrayIcon>>,
}

impl Default for TrayState {
    fn default() -> Self {
        Self {
            available: AtomicBool::new(false),
            #[cfg(windows)]
            icon: Mutex::new(None),
        }
    }
}

struct JournalService {
    app_folder: PathBuf,
    settings_path: PathBuf,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteItem {
    name: String,
    path: String,
    kind: String,
}

#[derive(Serialize)]
struct MonthItem {
    name: String,
    notes: Vec<NoteItem>,
}

#[derive(Serialize)]
struct YearItem {
    name: String,
    months: Vec<MonthItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Workspace {
    projects: Vec<ProjectData>,
    active_project: usize,
    project_name: String,
    project_path: String,
    years: Vec<YearItem>,
    supplementary_csv: Vec<String>,
    drafts: Vec<String>,
    recovery_error: Option<String>,
    word_wrap: bool,
    tray_available: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectData {
    name: String,
    folder: String,
    template_id: Option<u64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TrayProjectSelection {
    index: usize,
    project: ProjectData,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsData {
    projects: Vec<ProjectData>,
    active_project: usize,
    word_wrap: bool,
    daily_csv_headers: Vec<String>,
    tray_available: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TemplateData {
    target: Option<usize>,
    project_name: String,
    folder_path: String,
    daily_template: String,
    entry_template: String,
    project_specific: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenedNote {
    path: String,
    contents: String,
    saved_contents: String,
    recovery_path: Option<String>,
    recovered: bool,
    conflict: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveResult {
    recovery_removed: bool,
    recovery_warning: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckpointResult {
    recovery_path: Option<String>,
    conflict: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EntryResult {
    contents: String,
    recovery_removed: bool,
    recovery_warning: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CsvTableData {
    rows: Vec<Vec<String>>,
    column_count: usize,
}

impl JournalService {
    fn new(app_folder: PathBuf) -> io::Result<Self> {
        let settings_folder = app_folder.join("settings");
        storage::initialize_default_templates(&app_folder)?;
        Ok(Self {
            settings_path: settings_folder.join("settings.json"),
            app_folder,
        })
    }

    fn settings(&self) -> io::Result<AppSettings> {
        storage::load_settings(&self.settings_path, &self.app_folder)
    }

    fn recovery_folder(&self) -> PathBuf {
        self.app_folder.join("settings").join("recovery")
    }

    fn active_templates(&self, settings: &AppSettings) -> io::Result<(String, String)> {
        let project = &settings.projects[settings.active_project];
        storage::load_templates(&storage::project_template_folder(
            &self.app_folder.join("settings"),
            project,
        ))
    }

    fn open_path(&self, path: &Path) -> io::Result<OpenedNote> {
        validate_note_path(path)?;
        let saved_contents = fs::read_to_string(path)?;
        match self.find_draft(path)? {
            Some((recovery_path, draft)) => Ok(OpenedNote {
                path: path.to_string_lossy().into_owned(),
                contents: draft.contents,
                saved_contents: draft.saved_contents.clone(),
                recovery_path: Some(recovery_path.to_string_lossy().into_owned()),
                recovered: true,
                conflict: draft.saved_contents != saved_contents,
            }),
            None => Ok(OpenedNote {
                path: path.to_string_lossy().into_owned(),
                contents: saved_contents.clone(),
                saved_contents,
                recovery_path: None,
                recovered: false,
                conflict: false,
            }),
        }
    }

    fn find_draft(&self, note_path: &Path) -> io::Result<Option<(PathBuf, NoteDraft)>> {
        let mut found = None;
        for draft_path in storage::list_note_drafts(&self.recovery_folder())? {
            let draft = storage::read_note_draft(&draft_path)?;
            if same_path(&draft.note_path, note_path) {
                if found.is_some() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "Multiple recovery drafts exist for {}. They remain in {}.",
                            note_path.display(),
                            self.recovery_folder().display()
                        ),
                    ));
                }
                found = Some((draft_path, draft));
            }
        }
        Ok(found)
    }

    fn remove_draft(&self, path: &Path, expected_contents: &str) -> io::Result<()> {
        let Some((recovery_path, draft)) = self.find_draft(path)? else {
            return Ok(());
        };
        if draft.contents != expected_contents {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Recovery data changed outside the app: {}. It was not removed.",
                    recovery_path.display()
                ),
            ));
        }
        fs::remove_file(recovery_path)
    }
}

fn find_app_folder() -> PathBuf {
    let executable_folder = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let working_folder = std::env::current_dir().ok();

    if let Some(folder) = &executable_folder {
        if folder.join(storage::PORTABLE_MARKER).is_file() {
            return folder.clone();
        }
    }

    for folder in executable_folder.iter().chain(working_folder.iter()) {
        if let Some(root) = folder
            .ancestors()
            .find(|candidate| candidate.join("settings").is_dir())
        {
            return root.to_path_buf();
        }
    }

    for folder in executable_folder.iter().chain(working_folder.iter()) {
        if let Some(root) = folder
            .ancestors()
            .find(|candidate| candidate.join(".git").is_dir())
        {
            return root.to_path_buf();
        }
    }

    executable_folder
        .or(working_folder)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn validate_note_path(path: &Path) -> io::Result<()> {
    let supported = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["md", "txt", "csv"]
                .iter()
                .any(|supported| extension.eq_ignore_ascii_case(supported))
        });
    if !supported {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Choose a Markdown, TXT, or CSV file.",
        ));
    }
    Ok(())
}

fn same_path(left: &Path, right: &Path) -> bool {
    left == right
}

fn note_item(path: &Path) -> NoteItem {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    NoteItem {
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        path: path.to_string_lossy().into_owned(),
        kind: extension,
    }
}

fn month_item(month: JournalMonth) -> MonthItem {
    MonthItem {
        name: month.name,
        notes: month.notes.iter().map(|path| note_item(path)).collect(),
    }
}

fn year_item(year: JournalYear) -> YearItem {
    YearItem {
        name: year.name,
        months: year.months.into_iter().map(month_item).collect(),
    }
}

fn note_draft_paths(service: &JournalService) -> io::Result<Vec<String>> {
    let mut paths = storage::list_note_drafts(&service.recovery_folder())?
        .into_iter()
        .map(|path| storage::read_note_draft(&path).map(|draft| draft.note_path))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    paths.dedup();
    Ok(paths
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
fn load_workspace(
    service: State<'_, JournalService>,
    tray: State<'_, TrayState>,
) -> Result<Workspace, String> {
    let settings = service.settings().map_err(display_error)?;
    let project = settings
        .projects
        .get(settings.active_project)
        .ok_or_else(|| "No active journal project is configured.".to_owned())?;
    let tree = storage::list_journal_tree(&project.folder).map_err(display_error)?;
    let supplementary_csv =
        storage::list_supplementary_csv(&project.folder).map_err(display_error)?;
    let (drafts, recovery_error) = match note_draft_paths(&service) {
        Ok(drafts) => (drafts, None),
        Err(error) => (
            Vec::new(),
            Some(format!("Could not list recovery drafts: {error}")),
        ),
    };
    Ok(Workspace {
        projects: settings.projects.iter().map(project_data).collect(),
        active_project: settings.active_project,
        project_name: project.name.clone(),
        project_path: project.folder.to_string_lossy().into_owned(),
        years: tree.into_iter().map(year_item).collect(),
        supplementary_csv: supplementary_csv
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect(),
        drafts,
        recovery_error,
        word_wrap: settings.word_wrap,
        tray_available: tray.available.load(Ordering::Acquire),
    })
}

fn project_data(project: &Project) -> ProjectData {
    ProjectData {
        name: project.name.clone(),
        folder: project.folder.to_string_lossy().into_owned(),
        template_id: project.template_id,
    }
}

#[tauri::command]
fn get_application_settings(
    service: State<'_, JournalService>,
    tray: State<'_, TrayState>,
) -> Result<SettingsData, String> {
    let settings = service.settings().map_err(display_error)?;
    Ok(SettingsData {
        projects: settings.projects.iter().map(project_data).collect(),
        active_project: settings.active_project,
        word_wrap: settings.word_wrap,
        daily_csv_headers: settings.daily_csv_headers,
        tray_available: tray.available.load(Ordering::Acquire),
    })
}

#[tauri::command]
fn save_application_settings(
    projects: Vec<ProjectData>,
    active_project: usize,
    word_wrap: bool,
    daily_csv_headers: Vec<String>,
    service: State<'_, JournalService>,
) -> Result<(), String> {
    save_application_settings_for_service(
        projects,
        active_project,
        word_wrap,
        daily_csv_headers,
        &service,
    )
}

fn save_application_settings_for_service(
    projects: Vec<ProjectData>,
    active_project: usize,
    word_wrap: bool,
    daily_csv_headers: Vec<String>,
    service: &JournalService,
) -> Result<(), String> {
    let previous_projects = service.settings().map_err(display_error)?.projects;
    let mut folders_to_prepare = Vec::new();
    let projects = projects
        .into_iter()
        .map(|project| {
            let name = project.name.trim();
            let folder_text = project.folder.trim();
            if name.is_empty() || folder_text.is_empty() {
                return Err("Each project needs a name and a folder.".to_owned());
            }
            let folder = PathBuf::from(folder_text);
            if previous_projects
                .iter()
                .any(|previous| previous.folder == folder)
            {
                if !folder.is_dir() {
                    return Err(format!(
                        "Project folder is unavailable: {}",
                        folder.display()
                    ));
                }
            } else {
                folders_to_prepare.push(folder.clone());
            }
            Ok(Project {
                name: name.to_owned(),
                folder,
                template_id: project.template_id,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    storage::prepare_project_folders(&projects, active_project, &folders_to_prepare)
        .map_err(display_error)?;
    storage::save_application_settings(
        &service.settings_path,
        &service.app_folder,
        &projects,
        active_project,
        word_wrap,
        &daily_csv_headers,
    )
    .map_err(display_error)
}

#[tauri::command]
fn get_templates(
    target: Option<usize>,
    service: State<'_, JournalService>,
) -> Result<TemplateData, String> {
    let settings = service.settings().map_err(display_error)?;
    let settings_folder = service.app_folder.join("settings");
    let (project_name, folder, project_specific) = match target {
        Some(index) => {
            let project = settings
                .projects
                .get(index)
                .ok_or_else(|| "The selected project no longer exists.".to_owned())?;
            (
                format!("Project templates — {}", project.name),
                storage::project_template_folder(&settings_folder, project),
                project.template_id.is_some(),
            )
        }
        None => ("Default templates".to_owned(), settings_folder, false),
    };
    let (daily_template, entry_template) =
        storage::load_templates(&folder).map_err(display_error)?;
    Ok(TemplateData {
        target,
        project_name,
        folder_path: folder.to_string_lossy().into_owned(),
        daily_template,
        entry_template,
        project_specific,
    })
}

#[tauri::command]
fn save_templates(
    target: Option<usize>,
    daily_template: String,
    entry_template: String,
    service: State<'_, JournalService>,
) -> Result<(), String> {
    save_template_pair(&service, target, &daily_template, &entry_template)
}

fn save_template_pair(
    service: &JournalService,
    target: Option<usize>,
    daily_template: &str,
    entry_template: &str,
) -> Result<(), String> {
    storage::validate_template_placeholders(daily_template)
        .map_err(|error| format!("Cannot save the daily template: {error}"))?;
    storage::validate_template_placeholders(entry_template)
        .map_err(|error| format!("Cannot save the entry template: {error}"))?;
    let settings_folder = service.app_folder.join("settings");
    match target {
        None => storage::save_templates(&settings_folder, daily_template, entry_template)
            .map_err(display_error),
        Some(index) => {
            let settings = service.settings().map_err(display_error)?;
            let template_id = settings
                .projects
                .get(index)
                .ok_or_else(|| "The selected project no longer exists.".to_owned())?
                .template_id;
            let mut projects = settings.projects.clone();
            if let Some(id) = template_id {
                let folder = settings_folder
                    .join("project-templates")
                    .join(id.to_string());
                return storage::save_templates(&folder, daily_template, entry_template)
                    .map_err(display_error);
            } else {
                let (id, folder) =
                    storage::create_project_template_folder(&settings_folder, &projects)
                        .map_err(display_error)?;
                storage::save_templates(&folder, daily_template, entry_template)
                    .map_err(display_error)?;
                projects[index].template_id = Some(id);
                storage::save_project_settings(
                    &service.settings_path,
                    &service.app_folder,
                    &projects,
                    settings.active_project,
                )
                .map_err(display_error)
            }
        }
    }
}

#[tauri::command]
fn open_initial_note(service: State<'_, JournalService>) -> Result<OpenedNote, String> {
    open_initial_note_for_service(&service)
}

fn open_initial_note_for_service(service: &JournalService) -> Result<OpenedNote, String> {
    if let Some(path) =
        storage::create_initial_guide(&service.app_folder, Local::now().date_naive())
            .map_err(display_error)?
    {
        return service.open_path(&path).map_err(display_error);
    }
    let settings = service.settings().map_err(display_error)?;
    open_today_for_project(
        service,
        &settings,
        settings.active_project,
        DailyFormat::Markdown,
    )
}

#[tauri::command]
fn open_today(format: String, service: State<'_, JournalService>) -> Result<OpenedNote, String> {
    let settings = service.settings().map_err(display_error)?;
    let project = settings
        .projects
        .get(settings.active_project)
        .ok_or_else(|| "No active journal project is configured.".to_owned())?;
    let (daily_template, _) = service.active_templates(&settings).map_err(display_error)?;
    let format = match format.as_str() {
        "md" => DailyFormat::Markdown,
        "txt" => DailyFormat::Text,
        "csv" => DailyFormat::Csv,
        _ => return Err("Choose Markdown, TXT, or CSV for today's note.".to_owned()),
    };
    let (path, _) = storage::open_or_create_daily_note(
        &project.folder,
        Local::now().date_naive(),
        &daily_template,
        format,
        &settings.daily_csv_headers,
    )
    .map_err(display_error)?;
    service.open_path(&path).map_err(display_error)
}

#[tauri::command]
fn switch_project(index: usize, service: State<'_, JournalService>) -> Result<OpenedNote, String> {
    let settings = service.settings().map_err(display_error)?;
    let project = settings
        .projects
        .get(index)
        .ok_or_else(|| "The selected project no longer exists.".to_owned())?;
    if !project.folder.is_dir() {
        return Err(format!(
            "Project folder is unavailable: {}",
            project.folder.display()
        ));
    }
    storage::save_project_settings(
        &service.settings_path,
        &service.app_folder,
        &settings.projects,
        index,
    )
    .map_err(display_error)?;
    let settings = service.settings().map_err(display_error)?;
    open_latest_markdown_for_project(&service, &settings, settings.active_project)
}

#[tauri::command]
fn open_latest_markdown(service: State<'_, JournalService>) -> Result<OpenedNote, String> {
    let settings = service.settings().map_err(display_error)?;
    open_latest_markdown_for_project(&service, &settings, settings.active_project)
}

fn open_latest_markdown_for_project(
    service: &JournalService,
    settings: &AppSettings,
    project_index: usize,
) -> Result<OpenedNote, String> {
    let project = settings
        .projects
        .get(project_index)
        .ok_or_else(|| "No active journal project is configured.".to_owned())?;
    let tree = storage::list_journal_tree(&project.folder).map_err(display_error)?;
    let latest = tree
        .iter()
        .rev()
        .flat_map(|year| year.months.iter().rev())
        .flat_map(|month| month.notes.iter().rev())
        .find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
                && !path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem.ends_with("-summary"))
        });
    match latest {
        Some(path) => service.open_path(path).map_err(display_error),
        None => open_today_for_project(service, settings, project_index, DailyFormat::Markdown),
    }
}

fn open_today_for_project(
    service: &JournalService,
    settings: &AppSettings,
    project_index: usize,
    format: DailyFormat,
) -> Result<OpenedNote, String> {
    let project = settings
        .projects
        .get(project_index)
        .ok_or_else(|| "No active journal project is configured.".to_owned())?;
    let (daily_template, _) = service.active_templates(settings).map_err(display_error)?;
    let (path, _) = storage::open_or_create_daily_note(
        &project.folder,
        Local::now().date_naive(),
        &daily_template,
        format,
        &settings.daily_csv_headers,
    )
    .map_err(display_error)?;
    service.open_path(&path).map_err(display_error)
}

#[tauri::command]
fn open_note(path: String, service: State<'_, JournalService>) -> Result<OpenedNote, String> {
    service.open_path(Path::new(&path)).map_err(display_error)
}

#[tauri::command]
fn discard_note_changes(
    path: String,
    recovery_path: Option<String>,
    expected_recovery_contents: String,
    service: State<'_, JournalService>,
) -> Result<OpenedNote, String> {
    discard_note_edits(
        &service,
        Path::new(&path),
        recovery_path.as_deref().map(Path::new),
        &expected_recovery_contents,
    )
}

fn discard_note_edits(
    service: &JournalService,
    path: &Path,
    recovery_path: Option<&Path>,
    expected_recovery_contents: &str,
) -> Result<OpenedNote, String> {
    validate_note_path(path).map_err(display_error)?;
    fs::read_to_string(path).map_err(|error| {
        format!("Could not reload the note from disk: {error}. Your edits are still open.")
    })?;
    if let Some(recovery_path) = recovery_path {
        verify_recovery_path(service, recovery_path)?;
        service
            .remove_draft(path, expected_recovery_contents)
            .map_err(display_error)?;
    } else if service.find_draft(path).map_err(display_error)?.is_some() {
        return Err(
            "A recovery draft was found but was not loaded. Reopen the note before discarding it."
                .to_owned(),
        );
    }
    service.open_path(path).map_err(display_error)
}

#[tauri::command]
fn search_notes(query: String, service: State<'_, JournalService>) -> Result<Vec<String>, String> {
    let settings = service.settings().map_err(display_error)?;
    let project = settings
        .projects
        .get(settings.active_project)
        .ok_or_else(|| "No active journal project is configured.".to_owned())?;
    let tree = storage::list_journal_tree(&project.folder).map_err(display_error)?;
    storage::search_journal_notes(&tree, &query)
        .map(|paths| {
            paths
                .into_iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect()
        })
        .map_err(display_error)
}

#[tauri::command]
fn parse_csv(source: String) -> Result<CsvTableData, String> {
    let document = notes_journal_app::csv_support::parse(&source)?;
    let rows = document
        .rows
        .iter()
        .map(|row| row.iter().map(|field| field.value.clone()).collect())
        .collect();
    Ok(CsvTableData {
        rows,
        column_count: document.column_count(),
    })
}

#[tauri::command]
fn edit_csv_cell(
    mut source: String,
    row: usize,
    column: usize,
    value: String,
) -> Result<String, String> {
    notes_journal_app::csv_support::parse(&source)?.replace_cell(
        &mut source,
        row,
        column,
        &value,
    )?;
    Ok(source)
}

#[tauri::command]
fn add_csv_row(mut source: String) -> Result<String, String> {
    notes_journal_app::csv_support::parse(&source)?.add_row(&mut source);
    Ok(source)
}

#[tauri::command]
fn add_csv_column(mut source: String) -> Result<String, String> {
    notes_journal_app::csv_support::parse(&source)?.add_column(&mut source)?;
    Ok(source)
}

#[tauri::command]
fn remove_csv_selection(
    mut source: String,
    rows: Vec<usize>,
    columns: Vec<usize>,
) -> Result<String, String> {
    notes_journal_app::csv_support::remove_selected(
        &mut source,
        &HashSet::from_iter(rows),
        &HashSet::from_iter(columns),
    )?;
    Ok(source)
}

#[tauri::command]
fn save_word_wrap(word_wrap: bool, service: State<'_, JournalService>) -> Result<(), String> {
    storage::save_word_wrap(&service.settings_path, word_wrap).map_err(display_error)
}

#[tauri::command]
fn open_containing_folder(path: String) -> Result<(), String> {
    let note_path = PathBuf::from(path);
    validate_note_path(&note_path).map_err(display_error)?;
    let folder = note_path
        .parent()
        .filter(|folder| folder.is_dir())
        .ok_or_else(|| "The note's containing folder is unavailable.".to_owned())?;
    #[cfg(windows)]
    Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(display_error)?;
    #[cfg(not(windows))]
    return Err("Opening the containing folder is supported on Windows.".to_owned());
    Ok(())
}

fn parse_web_url(url: &str) -> Result<tauri::Url, String> {
    let parsed = tauri::Url::parse(url)
        .map_err(|_| "Only absolute http:// and https:// links can be opened.".to_owned())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("Only absolute http:// and https:// links can be opened.".to_owned());
    }
    Ok(parsed)
}

#[tauri::command]
fn open_web_link(url: String) -> Result<(), String> {
    let parsed = parse_web_url(&url)?;
    #[cfg(windows)]
    return notes_journal_app::external_link::open_web_url(parsed.as_str()).map_err(display_error);
    #[cfg(not(windows))]
    {
        let _ = parsed;
        Err("Opening web links is supported on Windows.".to_owned())
    }
}

#[tauri::command]
fn close_window(window: tauri::WebviewWindow, tray: State<'_, TrayState>) -> Result<(), String> {
    if tray.available.load(Ordering::Acquire) {
        window.hide().map_err(display_error)
    } else {
        window.destroy().map_err(display_error)
    }
}

#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn checkpoint_note(
    path: String,
    saved_contents: String,
    contents: String,
    recovery_path: Option<String>,
    previous_contents: Option<String>,
    service: State<'_, JournalService>,
) -> Result<CheckpointResult, String> {
    checkpoint_note_impl(
        &service,
        Path::new(&path),
        &saved_contents,
        &contents,
        recovery_path.as_deref().map(Path::new),
        previous_contents.as_deref(),
    )
}

fn checkpoint_note_impl(
    service: &JournalService,
    note_path: &Path,
    saved_contents: &str,
    contents: &str,
    draft_path: Option<&Path>,
    previous_contents: Option<&str>,
) -> Result<CheckpointResult, String> {
    validate_note_path(note_path).map_err(display_error)?;
    let conflict = if contents == saved_contents {
        match fs::read_to_string(note_path) {
            Ok(disk_contents) => disk_contents != saved_contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => return Err(format!("Could not verify the current note: {error}")),
        }
    } else {
        false
    };
    if contents == saved_contents && !conflict {
        if let Some(path) = draft_path {
            verify_recovery_path(service, path)?;
            let previous = previous_contents.unwrap_or_default();
            service
                .remove_draft(note_path, previous)
                .map_err(display_error)?;
        }
        return Ok(CheckpointResult {
            recovery_path: None,
            conflict: false,
        });
    }
    let draft = NoteDraft {
        note_path: note_path.to_path_buf(),
        saved_contents: saved_contents.to_owned(),
        contents: contents.to_owned(),
    };
    let result_path = match draft_path {
        Some(path) => {
            verify_recovery_path(service, path)?;
            match storage::read_note_draft(path) {
                Ok(previous)
                    if same_path(&previous.note_path, note_path)
                        && Some(previous.contents.as_str()) == previous_contents
                        && previous.saved_contents == draft.saved_contents =>
                {
                    storage::replace_note_draft(path, &draft).map(|()| path.to_path_buf())
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    storage::write_note_draft(&service.recovery_folder(), &draft)
                }
                Ok(_) => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Recovery data changed outside the app. Your edits are still open.",
                )),
                Err(error) => Err(error),
            }
        }
        None => storage::write_note_draft(&service.recovery_folder(), &draft),
    }
    .map_err(display_error)?;
    Ok(CheckpointResult {
        recovery_path: Some(result_path.to_string_lossy().into_owned()),
        conflict,
    })
}

fn verify_recovery_path(service: &JournalService, path: &Path) -> Result<(), String> {
    if path.parent() != Some(service.recovery_folder().as_path())
        || path.extension().and_then(|ext| ext.to_str()) != Some("json")
    {
        return Err("Invalid recovery draft path.".to_owned());
    }
    Ok(())
}

fn cleanup_recovery_draft(
    service: &JournalService,
    note_path: &Path,
    contents: &str,
    saved_message: &str,
) -> SaveResult {
    match service.remove_draft(note_path, contents) {
        Ok(()) => SaveResult {
            recovery_removed: true,
            recovery_warning: None,
        },
        Err(error) => SaveResult {
            recovery_removed: false,
            recovery_warning: Some(format!(
                "{saved_message}, but recovery data could not be removed: {error}"
            )),
        },
    }
}

#[tauri::command]
fn save_note(
    path: String,
    expected_saved_contents: String,
    contents: String,
    service: State<'_, JournalService>,
) -> Result<SaveResult, String> {
    let note_path = PathBuf::from(path);
    validate_note_path(&note_path).map_err(display_error)?;
    let disk_contents = fs::read_to_string(&note_path).map_err(|error| {
        format!("Could not verify the current note: {error}. Your edits are still open.")
    })?;
    if disk_contents != expected_saved_contents {
        return Err(
            "The file changed or disappeared outside the app. Your edits are still open; copy them before reopening and reconciling the file."
                .to_owned(),
        );
    }
    storage::write_note(&note_path, &contents).map_err(display_error)?;
    Ok(cleanup_recovery_draft(
        &service,
        &note_path,
        &contents,
        "The note was saved",
    ))
}

#[tauri::command]
fn add_entry(
    path: String,
    expected_saved_contents: String,
    contents: String,
    service: State<'_, JournalService>,
) -> Result<EntryResult, String> {
    let note_path = PathBuf::from(path);
    validate_note_path(&note_path).map_err(display_error)?;
    if note_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
    {
        return Err("Entries can only be added to Markdown or TXT notes.".to_owned());
    }
    let disk_contents = fs::read_to_string(&note_path).map_err(|error| {
        format!("Could not verify the current note: {error}. Your edits are still open.")
    })?;
    if disk_contents != expected_saved_contents {
        return Err(
            "The file changed or disappeared outside the app. Your edits are still open; copy them before reopening and reconciling the file."
                .to_owned(),
        );
    }
    let settings = service.settings().map_err(display_error)?;
    let (_, entry_template) = service.active_templates(&settings).map_err(display_error)?;
    storage::validate_template_placeholders(&entry_template).map_err(display_error)?;
    let now = Local::now();
    let updated = storage::add_entry(
        &contents,
        &entry_template,
        now.date_naive(),
        &now.format("%H:%M").to_string(),
    );
    storage::write_note(&note_path, &updated).map_err(display_error)?;
    let cleanup = cleanup_recovery_draft(&service, &note_path, &contents, "The entry was saved");
    Ok(EntryResult {
        contents: updated,
        recovery_removed: cleanup.recovery_removed,
        recovery_warning: cleanup.recovery_warning,
    })
}

fn display_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(windows)]
fn tray_project_id(index: usize, project: &Project) -> String {
    let folder = project.folder.to_string_lossy();
    format!(
        "project:{index}:{}:{}:{}:{}:{:?}",
        project.name.len(),
        project.name,
        folder.len(),
        folder,
        project.template_id
    )
}

#[cfg(windows)]
fn tray_project_selection(
    settings: &AppSettings,
    id: &str,
) -> Result<TrayProjectSelection, String> {
    settings
        .projects
        .iter()
        .enumerate()
        .find(|(index, project)| tray_project_id(*index, project) == id)
        .map(|(index, project)| TrayProjectSelection {
            index,
            project: project_data(project),
        })
        .ok_or_else(|| "The selected project changed. Open the tray menu again.".to_owned())
}

#[cfg(windows)]
fn tray_menu(app: &tauri::AppHandle) -> Result<tauri::menu::Menu<tauri::Wry>, String> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    let settings = app
        .state::<JournalService>()
        .settings()
        .map_err(display_error)?;
    let menu = Menu::new(app).map_err(display_error)?;
    let open_item = MenuItem::with_id(app, "open", "Open Notes Journal", true, None::<&str>)
        .map_err(display_error)?;
    menu.append(&open_item).map_err(display_error)?;
    menu.append(&PredefinedMenuItem::separator(app).map_err(display_error)?)
        .map_err(display_error)?;
    for (index, project) in settings.projects.iter().enumerate() {
        let label = format!(
            "{}{}",
            project.name.replace('&', "&&"),
            if index == settings.active_project {
                " (active)"
            } else {
                ""
            }
        );
        let item = MenuItem::with_id(
            app,
            tray_project_id(index, project),
            label,
            true,
            None::<&str>,
        )
        .map_err(display_error)?;
        menu.append(&item).map_err(display_error)?;
    }
    menu.append(&PredefinedMenuItem::separator(app).map_err(display_error)?)
        .map_err(display_error)?;
    let exit_item =
        MenuItem::with_id(app, "exit", "Exit", true, None::<&str>).map_err(display_error)?;
    menu.append(&exit_item).map_err(display_error)?;
    Ok(menu)
}

#[tauri::command]
fn refresh_tray_menu(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        let menu = tray_menu(&app)?;
        let state = app.state::<TrayState>();
        let icon = state.icon.lock().map_err(display_error)?;
        let icon = icon.as_ref().ok_or("The tray icon is unavailable.")?;
        icon.set_menu(Some(menu)).map_err(display_error)?;
    }
    #[cfg(not(windows))]
    let _ = app;
    Ok(())
}

#[cfg(windows)]
fn build_tray(app: &tauri::AppHandle) -> Result<tauri::tray::TrayIcon, String> {
    use tauri::tray::TrayIconBuilder;

    let menu = tray_menu(app)?;
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| "No default window icon is configured.".to_owned())?;

    TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Notes Journal")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "exit" => {
                if let Err(error) = app.emit("tray-exit-request", ()) {
                    eprintln!("Could not request application exit from tray: {error}");
                }
            }
            id if id.starts_with("project:") => {
                show_main_window(app);
                let selection = app
                    .state::<JournalService>()
                    .settings()
                    .map_err(display_error)
                    .and_then(|settings| tray_project_selection(&settings, id));
                match selection {
                    Ok(selection) => {
                        if let Err(error) = app.emit("tray-project-request", selection) {
                            eprintln!("Could not request a project switch from tray: {error}");
                        }
                    }
                    Err(error) => {
                        if let Err(emit_error) = app.emit("tray-project-error", error) {
                            eprintln!("Could not report tray project error: {emit_error}");
                        }
                    }
                }
            }
            _ => {}
        })
        .build(app)
        .map_err(display_error)
}

#[cfg(windows)]
fn show_main_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        eprintln!("Could not reopen Notes Journal: the main window is unavailable.");
        return;
    };
    if let Err(error) = window.unminimize() {
        eprintln!("Could not restore Notes Journal: {error}");
    }
    if let Err(error) = window.show() {
        eprintln!("Could not show Notes Journal: {error}");
    }
    if let Err(error) = window.set_focus() {
        eprintln!("Could not focus Notes Journal: {error}");
    }
}

pub fn run() {
    let app_folder = find_app_folder();
    #[cfg(windows)]
    let mut instance = match notes_journal_app::single_instance::acquire(&app_folder) {
        Ok(notes_journal_app::single_instance::Instance::Primary(instance)) => instance,
        Ok(notes_journal_app::single_instance::Instance::Reopened) => return,
        Err(error) => {
            notes_journal_app::single_instance::show_startup_error(&error);
            return;
        }
    };
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(
            JournalService::new(app_folder).expect("could not initialize Notes Journal storage"),
        )
        .manage(TrayState::default())
        .setup(|app| {
            #[cfg(windows)]
            match build_tray(app.handle()) {
                Ok(icon) => {
                    let state = app.state::<TrayState>();
                    match state.icon.lock() {
                        Ok(mut slot) => {
                            *slot = Some(icon);
                            state.available.store(true, Ordering::Release);
                        }
                        Err(error) => {
                            eprintln!("Could not retain the Notes Journal tray icon: {error}");
                        }
                    };
                }
                Err(error) => {
                    eprintln!(
                        "System tray unavailable; Notes Journal will use the taskbar: {error}"
                    );
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(windows)]
            if matches!(event, WindowEvent::Resized(_)) {
                let tray = window.app_handle().state::<TrayState>();
                if tray.available.load(Ordering::Acquire) {
                    match window.is_minimized() {
                        Ok(true) => {
                            if let Err(error) = window.hide() {
                                eprintln!("Could not minimize Notes Journal to the tray: {error}");
                            }
                        }
                        Ok(false) => {}
                        Err(error) => eprintln!("Could not check minimized window state: {error}"),
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_workspace,
            get_application_settings,
            save_application_settings,
            refresh_tray_menu,
            get_templates,
            save_templates,
            open_initial_note,
            open_today,
            open_note,
            discard_note_changes,
            switch_project,
            open_latest_markdown,
            search_notes,
            parse_csv,
            edit_csv_cell,
            add_csv_row,
            add_csv_column,
            remove_csv_selection,
            save_word_wrap,
            open_containing_folder,
            open_web_link,
            close_window,
            exit_app,
            checkpoint_note,
            save_note,
            add_entry
        ])
        .build(tauri::generate_context!())
        .expect("error while running Notes Journal");
    #[cfg(windows)]
    {
        let handle = app.handle().clone();
        if let Err(error) = instance.listen(move || show_main_window(&handle)) {
            notes_journal_app::single_instance::show_startup_error(&error);
            return;
        }
    }
    app.run(|_, _| {});
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_links_allow_only_absolute_http_and_https_urls() {
        for url in ["https://example.com/a?q=1#section", "http://example.com"] {
            assert!(parse_web_url(url).is_ok());
        }
        for url in [
            "notes.md",
            "#section",
            "mailto:person@example.com",
            "file:///C:/notes.md",
            "javascript:alert(1)",
            "https://",
        ] {
            assert!(parse_web_url(url).is_err(), "{url}");
        }
    }

    fn test_service(directory: &Path, journal_folder: &Path) -> (JournalService, AppSettings) {
        let settings_folder = directory.join("settings");
        let settings_path = settings_folder.join("settings.json");
        storage::save_templates(&settings_folder, "## {{DATE}}\n", "### {{DATETIME}}\n").unwrap();
        let projects = vec![Project {
            name: "Journal".to_owned(),
            folder: journal_folder.to_path_buf(),
            template_id: None,
        }];
        storage::save_project_settings(&settings_path, directory, &projects, 0).unwrap();
        let service = JournalService {
            app_folder: directory.to_path_buf(),
            settings_path,
        };
        let settings = service.settings().unwrap();
        (service, settings)
    }

    #[test]
    fn fresh_install_opens_guide_once_then_opens_todays_note() {
        let directory = tempfile::tempdir().unwrap();
        let service = JournalService::new(directory.path().to_path_buf()).unwrap();

        let guide = open_initial_note_for_service(&service).unwrap();
        let guide_path = PathBuf::from(&guide.path);
        assert_eq!(
            guide_path.file_name().unwrap(),
            "Getting Started-summary.md"
        );
        assert!(guide.contents.contains("# Welcome to Notes Journal"));
        let tree = storage::list_journal_tree(&directory.path().join("Journal")).unwrap();
        assert!(tree
            .iter()
            .flat_map(|year| &year.months)
            .any(|month| month.notes.contains(&guide_path)));

        fs::remove_file(&guide_path).unwrap();
        let restarted = JournalService::new(directory.path().to_path_buf()).unwrap();
        let today = open_initial_note_for_service(&restarted).unwrap();
        assert_eq!(
            PathBuf::from(today.path),
            storage::daily_note_path(
                &directory.path().join("Journal"),
                Local::now().date_naive(),
                DailyFormat::Markdown,
            )
        );
        assert!(!guide_path.exists());
    }

    #[test]
    fn existing_journal_or_settings_do_not_get_a_guide() {
        for existing_settings in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let journal = directory.path().join("Journal");
            let service = if existing_settings {
                let other = directory.path().join("other");
                fs::create_dir(&other).unwrap();
                test_service(directory.path(), &other).0
            } else {
                fs::create_dir(&journal).unwrap();
                fs::write(journal.join("existing.md"), "keep").unwrap();
                JournalService::new(directory.path().to_path_buf()).unwrap()
            };
            let opened = open_initial_note_for_service(&service).unwrap();
            let expected_root = if existing_settings {
                directory.path().join("other")
            } else {
                journal.clone()
            };
            assert_eq!(
                PathBuf::from(opened.path),
                storage::daily_note_path(
                    &expected_root,
                    Local::now().date_naive(),
                    DailyFormat::Markdown
                )
            );
            if existing_settings {
                assert!(!journal.exists());
            } else {
                assert_eq!(
                    fs::read_to_string(journal.join("existing.md")).unwrap(),
                    "keep"
                );
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn tray_project_selection_rejects_stale_menu_entries() {
        let directory = tempfile::tempdir().unwrap();
        let (_, mut settings) = test_service(directory.path(), &directory.path().join("journal"));
        settings.projects.push(Project {
            name: "Study & research".into(),
            folder: directory.path().join("study"),
            template_id: None,
        });
        let id = tray_project_id(1, &settings.projects[1]);
        let selected = tray_project_selection(&settings, &id).unwrap();
        assert_eq!(selected.index, 1);
        assert_eq!(selected.project.name, "Study & research");

        settings.projects.swap(0, 1);
        assert!(tray_project_selection(&settings, &id).is_err());
    }

    #[test]
    fn saving_new_project_creates_folder_and_rejects_invalid_paths() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path().join("journal");
        fs::create_dir_all(&journal).unwrap();
        let (service, settings) = test_service(directory.path(), &journal);
        let folder = directory.path().join("new").join("project");
        let mut projects: Vec<_> = settings.projects.iter().map(project_data).collect();
        projects.push(ProjectData {
            name: "New".into(),
            folder: folder.to_string_lossy().into_owned(),
            template_id: None,
        });
        save_application_settings_for_service(projects.clone(), 0, true, vec![], &service).unwrap();
        assert!(folder.is_dir());
        assert_eq!(service.settings().unwrap().projects[1].folder, folder);

        let file = directory.path().join("not-a-folder");
        fs::write(&file, "keep").unwrap();
        projects[1].folder = file.to_string_lossy().into_owned();
        let error =
            save_application_settings_for_service(projects, 0, true, vec![], &service).unwrap_err();
        assert!(error.contains("Could not create or access project folder"));
        assert_eq!(fs::read_to_string(file).unwrap(), "keep");
        assert_eq!(service.settings().unwrap().projects[1].folder, folder);
    }

    #[test]
    fn saving_settings_does_not_recreate_missing_existing_project() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path().join("journal");
        fs::create_dir_all(&journal).unwrap();
        let (service, settings) = test_service(directory.path(), &journal);
        fs::remove_dir(&journal).unwrap();
        let projects = settings.projects.iter().map(project_data).collect();

        let error =
            save_application_settings_for_service(projects, 0, true, vec![], &service).unwrap_err();
        assert!(error.contains("Project folder is unavailable"));
        assert!(!journal.exists());
    }

    #[test]
    fn project_switch_opens_newest_daily_markdown_and_skips_monthly_summaries() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path().join("journal");
        let older = journal.join("2025").join("12").join("31.md");
        let latest = journal.join("2026").join("01").join("28.md");
        let summary = journal.join("2026").join("02").join("02-summary.md");
        for (path, contents) in [
            (&older, "older note"),
            (&latest, "weekly note"),
            (&summary, "monthly summary"),
        ] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        let (service, settings) = test_service(directory.path(), &journal);

        let opened = open_latest_markdown_for_project(&service, &settings, 0).unwrap();

        assert_eq!(PathBuf::from(opened.path), latest);
        assert_eq!(opened.contents, "weekly note");
    }

    #[test]
    fn project_without_markdown_gets_a_new_note_for_today() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path().join("journal");
        fs::create_dir_all(&journal).unwrap();
        let (service, settings) = test_service(directory.path(), &journal);

        let opened = open_latest_markdown_for_project(&service, &settings, 0).unwrap();

        assert_eq!(
            PathBuf::from(opened.path),
            storage::daily_note_path(&journal, Local::now().date_naive(), DailyFormat::Markdown)
        );
        assert!(opened
            .contents
            .contains(&Local::now().format("%Y-%m-%d").to_string()));
    }

    #[test]
    fn reverting_a_draft_preserves_it_if_the_file_changed_or_disappeared() {
        for missing in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let note_path = directory.path().join("note.md");
            if !missing {
                fs::write(&note_path, "external change").unwrap();
            }
            let service = JournalService {
                app_folder: directory.path().to_path_buf(),
                settings_path: directory.path().join("settings").join("settings.json"),
            };
            let draft = NoteDraft {
                note_path: note_path.clone(),
                saved_contents: "original".to_owned(),
                contents: "old edit".to_owned(),
            };
            let recovery_path =
                storage::write_note_draft(&service.recovery_folder(), &draft).unwrap();
            let result = checkpoint_note_impl(
                &service,
                &note_path,
                "original",
                "original",
                Some(&recovery_path),
                Some("old edit"),
            )
            .unwrap();
            assert!(result.conflict);
            assert_eq!(result.recovery_path.as_deref(), recovery_path.to_str());
            assert_eq!(
                storage::read_note_draft(&recovery_path).unwrap().contents,
                "original"
            );
        }
    }

    #[test]
    fn discarding_note_changes_removes_its_draft_and_reloads_disk_contents() {
        let directory = tempfile::tempdir().unwrap();
        let note_path = directory.path().join("note.md");
        fs::write(&note_path, "saved on disk").unwrap();
        let recovery_folder = directory.path().join("settings").join("recovery");
        let draft = NoteDraft {
            note_path: note_path.clone(),
            saved_contents: "saved on disk".to_owned(),
            contents: "unsaved draft".to_owned(),
        };
        let recovery_path = storage::write_note_draft(&recovery_folder, &draft).unwrap();
        let service = JournalService {
            app_folder: directory.path().to_path_buf(),
            settings_path: directory.path().join("settings").join("settings.json"),
        };

        let opened =
            discard_note_edits(&service, &note_path, Some(&recovery_path), "unsaved draft")
                .unwrap();

        assert_eq!(opened.contents, "saved on disk");
        assert!(!opened.recovered);
        assert!(!recovery_path.exists());
    }

    #[test]
    fn project_template_save_creates_an_isolated_copy_of_inherited_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let settings_folder = directory.path().join("settings");
        let settings_path = settings_folder.join("settings.json");
        let project_folder = directory.path().join("journal");
        fs::create_dir_all(&project_folder).unwrap();
        storage::save_templates(
            &settings_folder,
            "## Default {{DATE}}\n",
            "### Default {{DATETIME}}\n",
        )
        .unwrap();
        let projects = vec![Project {
            name: "Journal".to_owned(),
            folder: project_folder,
            template_id: None,
        }];
        storage::save_project_settings(&settings_path, directory.path(), &projects, 0).unwrap();
        let service = JournalService {
            app_folder: directory.path().to_path_buf(),
            settings_path,
        };

        save_template_pair(
            &service,
            Some(0),
            "## Project {{DATE}}\n",
            "### Project {{DATETIME}}\n",
        )
        .unwrap();

        let settings = service.settings().unwrap();
        assert!(settings.projects[0].template_id.is_some());
        assert_eq!(
            storage::load_templates(&storage::project_template_folder(
                &settings_folder,
                &settings.projects[0]
            ))
            .unwrap(),
            (
                "## Project {{DATE}}\n".to_owned(),
                "### Project {{DATETIME}}\n".to_owned()
            )
        );
        assert_eq!(
            storage::load_templates(&settings_folder).unwrap(),
            (
                "## Default {{DATE}}\n".to_owned(),
                "### Default {{DATETIME}}\n".to_owned()
            )
        );
    }

    #[test]
    fn recovery_cleanup_failure_is_reported_without_hiding_successful_save() {
        let directory = tempfile::tempdir().unwrap();
        let note_path = directory.path().join("note.md");
        let recovery_folder = directory.path().join("settings").join("recovery");
        let draft = NoteDraft {
            note_path: note_path.clone(),
            saved_contents: "before".to_owned(),
            contents: "after".to_owned(),
        };
        let recovery_path = storage::write_note_draft(&recovery_folder, &draft).unwrap();
        fs::write(&recovery_path, "changed outside the app").unwrap();
        let service = JournalService {
            app_folder: directory.path().to_path_buf(),
            settings_path: directory.path().join("settings").join("settings.json"),
        };

        let result = cleanup_recovery_draft(&service, &note_path, "after", "The note was saved");

        assert!(!result.recovery_removed);
        assert!(result
            .recovery_warning
            .unwrap()
            .contains("The note was saved, but recovery data could not be removed"));
        assert!(recovery_path.exists());
    }
}
