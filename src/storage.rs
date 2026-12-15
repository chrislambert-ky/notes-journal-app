use chrono::{Local, NaiveDate};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const DEFAULT_DAILY_CSV_HEADERS: &[&str] = &["Date", "Time", "Notes"];
pub const PORTABLE_MARKER: &str = ".notes-journal-portable";

pub fn initialize_default_templates(app_folder: &Path) -> io::Result<()> {
    let settings = app_folder.join("settings");
    fs::create_dir_all(&settings)?;
    for (name, contents) in [
        (
            "daily-template.md",
            include_str!("../packaging/defaults/daily-template.md"),
        ),
        (
            "entry-template.md",
            include_str!("../packaging/defaults/entry-template.md"),
        ),
    ] {
        let path = settings.join(name);
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if path.is_file() {
                    continue;
                }
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        let result = file
            .write_all(contents.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result {
            return Err(cleanup_staged_file(&path, error));
        }
    }
    Ok(())
}

pub fn create_initial_guide(app_folder: &Path, date: NaiveDate) -> io::Result<Option<PathBuf>> {
    if app_folder
        .join("settings")
        .join("settings.json")
        .try_exists()?
    {
        return Ok(None);
    }

    let journal = app_folder.join("Journal");
    match fs::create_dir(&journal) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists && journal.is_dir() => {
            return Ok(None);
        }
        Err(error) => return Err(error),
    }
    let month = journal
        .join(date.format("%Y").to_string())
        .join(date.format("%m").to_string());
    fs::create_dir_all(&month)?;
    let path = month.join("Getting Started-summary.md");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let result = file
        .write_all(include_str!("../packaging/defaults/getting-started.md").as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = result {
        return Err(cleanup_staged_file(&path, error));
    }
    Ok(Some(path))
}

fn default_daily_csv_headers() -> Vec<String> {
    DEFAULT_DAILY_CSV_HEADERS
        .iter()
        .map(|header| (*header).to_owned())
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub folder: PathBuf,
    pub template_id: Option<u64>,
}

pub struct AppSettings {
    pub journal_root: PathBuf,
    pub projects: Vec<Project>,
    pub active_project: usize,
    pub word_wrap: bool,
    pub daily_csv_headers: Vec<String>,
}

#[derive(Debug)]
pub struct JournalYear {
    pub name: String,
    pub months: Vec<JournalMonth>,
}

#[derive(Debug)]
pub struct JournalMonth {
    pub name: String,
    pub notes: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DailyFormat {
    Markdown,
    Text,
    Csv,
}

impl DailyFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Text => "txt",
            Self::Csv => "csv",
        }
    }
}

pub fn load_settings(settings_path: &Path, app_folder: &Path) -> io::Result<AppSettings> {
    if !settings_path.exists() {
        let journal_root = app_folder.join("Journal");
        return Ok(AppSettings {
            projects: vec![Project {
                name: "Journal".to_owned(),
                folder: journal_root.clone(),
                template_id: None,
            }],
            journal_root,
            active_project: 0,
            word_wrap: true,
            daily_csv_headers: default_daily_csv_headers(),
        });
    }

    let contents = fs::read_to_string(settings_path)?;
    let value = parse_settings(&contents)?;
    let word_wrap = match value.get("Word_Wrap") {
        Some(value) => value.as_bool().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "Word_Wrap must be a boolean")
        })?,
        None => true,
    };
    let daily_csv_headers = match value.get("Daily_CSV_Headers") {
        None => default_daily_csv_headers(),
        Some(Value::Array(headers)) => headers
            .iter()
            .map(|header| {
                header.as_str().map(str::to_owned).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Daily_CSV_Headers must contain only strings",
                    )
                })
            })
            .collect::<io::Result<Vec<_>>>()?,
        Some(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Daily_CSV_Headers must be an array of strings",
            ))
        }
    };
    let journal_root = value
        .get("Journal_Folder")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| app_folder.join("Journal"));

    let Some(project_values) = value.get("Projects") else {
        return Ok(AppSettings {
            projects: vec![Project {
                name: "Journal".to_owned(),
                folder: journal_root.clone(),
                template_id: None,
            }],
            journal_root,
            active_project: 0,
            word_wrap,
            daily_csv_headers,
        });
    };
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid project settings");
    let projects = project_values
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|project| {
            let name = project
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(invalid)?;
            let folder = project
                .get("folder")
                .and_then(Value::as_str)
                .ok_or_else(invalid)?;
            if name.trim().is_empty() || folder.trim().is_empty() {
                return Err(invalid());
            }
            Ok(Project {
                name: name.to_owned(),
                folder: PathBuf::from(folder),
                template_id: match project.get("template_id") {
                    Some(value) => Some(value.as_u64().filter(|id| *id > 0).ok_or_else(invalid)?),
                    None => None,
                },
            })
        })
        .collect::<io::Result<Vec<_>>>()?;
    let mut template_ids = std::collections::HashSet::new();
    if projects
        .iter()
        .filter_map(|project| project.template_id)
        .any(|id| !template_ids.insert(id))
    {
        return Err(invalid());
    }
    let active_project = value
        .get("Active_Project")
        .and_then(Value::as_u64)
        .and_then(|index| usize::try_from(index).ok())
        .filter(|&index| index < projects.len())
        .ok_or_else(invalid)?;
    Ok(AppSettings {
        journal_root: projects[active_project].folder.clone(),
        projects,
        active_project,
        word_wrap,
        daily_csv_headers,
    })
}

pub fn save_journal_root(
    settings_path: &Path,
    app_folder: &Path,
    journal_root: &Path,
) -> io::Result<()> {
    let settings = load_settings(settings_path, app_folder)?;
    let mut projects = settings.projects;
    projects[settings.active_project].folder = journal_root.to_path_buf();
    save_project_settings(
        settings_path,
        app_folder,
        &projects,
        settings.active_project,
    )
}

pub fn save_project_settings(
    settings_path: &Path,
    app_folder: &Path,
    projects: &[Project],
    active_project: usize,
) -> io::Result<()> {
    validate_projects(projects, active_project)?;
    let mut value = settings_value(settings_path)?;
    let object = value.as_object_mut().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Settings must contain a JSON object",
        )
    })?;
    set_project_settings(object, app_folder, projects, active_project);
    write_settings(settings_path, &value)
}

pub fn save_application_settings(
    settings_path: &Path,
    app_folder: &Path,
    projects: &[Project],
    active_project: usize,
    word_wrap: bool,
    daily_csv_headers: &[String],
) -> io::Result<()> {
    validate_projects(projects, active_project)?;
    let mut value = settings_value(settings_path)?;
    let object = value.as_object_mut().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Settings must contain a JSON object",
        )
    })?;
    set_project_settings(object, app_folder, projects, active_project);
    object.insert("Word_Wrap".to_owned(), json!(word_wrap));
    object.insert("Daily_CSV_Headers".to_owned(), json!(daily_csv_headers));
    write_settings(settings_path, &value)
}

pub fn prepare_project_folders(
    projects: &[Project],
    active_project: usize,
    folders: &[PathBuf],
) -> io::Result<()> {
    validate_projects(projects, active_project)?;
    for folder in folders {
        if !folder.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "Project folder must be an absolute path: {}",
                    folder.display()
                ),
            ));
        }
    }
    for folder in folders {
        fs::create_dir_all(folder).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "Could not create or access project folder {}: {error}. Earlier project folders may already have been created.",
                    folder.display()
                ),
            )
        })?;
    }
    Ok(())
}

fn validate_projects(projects: &[Project], active_project: usize) -> io::Result<()> {
    let mut template_ids = std::collections::HashSet::new();
    if projects.is_empty()
        || active_project >= projects.len()
        || projects
            .iter()
            .any(|project| project.name.trim().is_empty() || project.folder.as_os_str().is_empty())
        || projects
            .iter()
            .filter_map(|project| project.template_id)
            .any(|id| id == 0 || !template_ids.insert(id))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid project settings",
        ));
    }
    Ok(())
}

fn settings_value(settings_path: &Path) -> io::Result<Value> {
    if settings_path.exists() {
        let contents = fs::read_to_string(settings_path)?;
        parse_settings(&contents)
    } else {
        Ok(json!({}))
    }
}

fn set_project_settings(
    object: &mut serde_json::Map<String, Value>,
    app_folder: &Path,
    projects: &[Project],
    active_project: usize,
) {
    object.insert(
        "App_Folder".to_owned(),
        Value::String(app_folder.to_string_lossy().into_owned()),
    );
    object.insert(
        "Journal_Folder".to_owned(),
        Value::String(
            projects[active_project]
                .folder
                .to_string_lossy()
                .into_owned(),
        ),
    );
    object.insert(
        "Projects".to_owned(),
        Value::Array(
            projects
                .iter()
                .map(|project| {
                    let mut value = json!({
                        "name": project.name,
                        "folder": project.folder.to_string_lossy(),
                    });
                    if let Some(id) = project.template_id {
                        value["template_id"] = json!(id);
                    }
                    value
                })
                .collect(),
        ),
    );
    object.insert("Active_Project".to_owned(), json!(active_project));
}

pub fn save_word_wrap(settings_path: &Path, word_wrap: bool) -> io::Result<()> {
    let mut value = if settings_path.exists() {
        parse_settings(&fs::read_to_string(settings_path)?)?
    } else {
        json!({})
    };
    let object = value.as_object_mut().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Settings must contain a JSON object",
        )
    })?;
    object.insert("Word_Wrap".to_owned(), json!(word_wrap));
    write_settings(settings_path, &value)
}

fn write_settings(settings_path: &Path, value: &Value) -> io::Result<()> {
    let parent = settings_path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Settings path has no parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;
    let mut value = value.clone();
    let object = value.as_object_mut().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Settings must contain a JSON object",
        )
    })?;
    object
        .entry("Daily_CSV_Headers")
        .or_insert_with(|| json!(DEFAULT_DAILY_CSV_HEADERS));
    let serialized = serde_json::to_string_pretty(&value)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let existing_contents = if settings_path.exists() {
        fs::read_to_string(settings_path)?
    } else {
        String::new()
    };
    let header = existing_contents
        .lines()
        .take_while(|line| line.trim().is_empty() || line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let prefix = if header.is_empty() {
        String::new()
    } else {
        format!("{header}\n")
    };
    fs::write(settings_path, format!("{prefix}{serialized}\n"))
}

fn parse_settings(contents: &str) -> io::Result<Value> {
    let json = contents
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    serde_json::from_str(&json).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn list_journal_tree(journal_root: &Path) -> io::Result<Vec<JournalYear>> {
    let year_directories = match fs::read_dir(journal_root) {
        Ok(directories) => directories,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut years = Vec::new();

    for year_entry in year_directories {
        let year_entry = year_entry?;
        if !year_entry.file_type()?.is_dir() {
            continue;
        }

        let year_name = year_entry.file_name().to_string_lossy().into_owned();
        let mut months = Vec::new();
        for month_entry in fs::read_dir(year_entry.path())? {
            let month_entry = month_entry?;
            if !month_entry.file_type()?.is_dir() {
                continue;
            }

            let month_name = month_entry.file_name().to_string_lossy().into_owned();
            let mut notes = Vec::new();
            for note_entry in fs::read_dir(month_entry.path())? {
                let note_entry = note_entry?;
                let path = note_entry.path();
                let is_supported = path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| {
                        ["md", "txt", "csv"]
                            .iter()
                            .any(|kind| extension.eq_ignore_ascii_case(kind))
                    });
                if note_entry.file_type()?.is_file() && is_supported {
                    notes.push(path);
                }
            }

            if !notes.is_empty() {
                notes.sort_by(|left, right| {
                    let left_is_summary = is_monthly_summary(left);
                    let right_is_summary = is_monthly_summary(right);
                    left_is_summary
                        .cmp(&right_is_summary)
                        .then_with(|| left.file_name().cmp(&right.file_name()))
                });
                months.push(JournalMonth {
                    name: month_name,
                    notes,
                });
            }
        }

        if !months.is_empty() {
            months.sort_by(|left, right| left.name.cmp(&right.name));
            years.push(JournalYear {
                name: year_name,
                months,
            });
        }
    }

    years.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(years)
}

fn is_monthly_summary(path: &Path) -> bool {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| stem.ends_with("-summary"))
}

pub fn list_supplementary_csv(journal_root: &Path) -> io::Result<Vec<PathBuf>> {
    fn visit(root: &Path, dir: &Path, depth: usize, files: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                visit(root, &entry.path(), depth + 1, files)?;
            } else if kind.is_file()
                && depth != 2
                && entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
            {
                files.push(
                    entry
                        .path()
                        .strip_prefix(root)
                        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?
                        .to_path_buf(),
                );
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    match fs::metadata(journal_root) {
        Ok(_) => visit(journal_root, journal_root, 0, &mut files)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    files.sort();
    Ok(files)
}

pub fn search_journal_notes(tree: &[JournalYear], query: &str) -> io::Result<Vec<PathBuf>> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let mut matches = Vec::new();
    for year in tree {
        for month in &year.months {
            for path in &month.notes {
                if !path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("txt")
                    })
                {
                    continue;
                }
                let file = fs::File::open(path)?;
                for line in BufReader::new(file).lines() {
                    if line?.to_lowercase().contains(&query) {
                        matches.push(path.clone());
                        break;
                    }
                }
            }
        }
    }

    Ok(matches)
}

pub fn load_templates(settings_folder: &Path) -> io::Result<(String, String)> {
    let daily_template = fs::read_to_string(settings_folder.join("daily-template.md"))?;
    let entry_template = fs::read_to_string(settings_folder.join("entry-template.md"))?;
    Ok((daily_template, entry_template))
}

pub fn project_template_folder(settings_folder: &Path, project: &Project) -> PathBuf {
    match project.template_id {
        Some(id) => settings_folder
            .join("project-templates")
            .join(id.to_string()),
        None => settings_folder.to_path_buf(),
    }
}

pub fn create_project_template_folder(
    settings_folder: &Path,
    projects: &[Project],
) -> io::Result<(u64, PathBuf)> {
    let parent = settings_folder.join("project-templates");
    fs::create_dir_all(&parent)?;
    for id in 1..=u64::MAX {
        if projects
            .iter()
            .any(|project| project.template_id == Some(id))
        {
            continue;
        }
        let path = parent.join(id.to_string());
        match fs::create_dir(&path) {
            Ok(()) => return Ok((id, path)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "No project template identifiers are available",
    ))
}

pub fn save_templates(
    settings_folder: &Path,
    daily_template: &str,
    entry_template: &str,
) -> io::Result<()> {
    fs::create_dir_all(settings_folder)?;
    fs::write(settings_folder.join("daily-template.md"), daily_template)?;
    fs::write(settings_folder.join("entry-template.md"), entry_template)
}

pub fn daily_note_path(journal_root: &Path, date: NaiveDate, format: DailyFormat) -> PathBuf {
    journal_root
        .join(date.format("%Y").to_string())
        .join(date.format("%m").to_string())
        .join(format!("{}.{}", date.format("%d"), format.extension()))
}

pub fn open_or_create_daily_note(
    journal_root: &Path,
    date: NaiveDate,
    daily_template: &str,
    format: DailyFormat,
    csv_headers: &[String],
) -> io::Result<(PathBuf, String)> {
    let path = daily_note_path(journal_root, date, format);
    if format != DailyFormat::Csv && !path.exists() {
        validate_template_placeholders(daily_template)?;
    }
    let parent = path.parent().expect("daily note path always has a parent");
    fs::create_dir_all(parent)?;

    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => {
            let contents = match format {
                DailyFormat::Csv => render_csv_headers(csv_headers)?,
                DailyFormat::Markdown | DailyFormat::Text => render_template(
                    daily_template,
                    &date.format("%Y-%m-%d").to_string(),
                    &Local::now().format("%Y-%m-%d %H:%M").to_string(),
                ),
            };
            file.write_all(contents.as_bytes())?;
            Ok((path, contents))
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let contents = fs::read_to_string(&path)?;
            Ok((path, contents))
        }
        Err(error) => Err(error),
    }
}

fn render_csv_headers(headers: &[String]) -> io::Result<String> {
    if headers.is_empty() {
        return Ok(String::new());
    }

    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    writer.write_record(headers).map_err(io::Error::other)?;
    let bytes = writer.into_inner().map_err(|error| error.into_error())?;
    String::from_utf8(bytes).map_err(io::Error::other)
}

pub fn add_entry(contents: &str, entry_template: &str, date: NaiveDate, time: &str) -> String {
    let mut updated = contents.to_owned();
    if !updated.is_empty() && !updated.ends_with("\n\n") {
        if !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push('\n');
    }

    updated.push_str(&render_template(
        entry_template,
        &date.format("%Y-%m-%d").to_string(),
        &format!("{} {time}", date.format("%Y-%m-%d")),
    ));
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated
}

pub fn render_template(template: &str, date: &str, date_time: &str) -> String {
    template
        .replace("{{DATETIME}}", date_time)
        .replace("{{DATE}}", date)
}

pub fn validate_template_placeholders(template: &str) -> io::Result<()> {
    let supported = ["{{DATE}}", "{{DATETIME}}"].join(" and ");
    let invalid = |message: String| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{message} Supported placeholders: {supported}. Remove unmatched braces or \
                 replace unsupported placeholders, then save the template again."
            ),
        )
    };

    let mut cursor = 0;
    loop {
        let opening = template[cursor..].find("{{").map(|offset| cursor + offset);
        let closing = template[cursor..].find("}}").map(|offset| cursor + offset);

        if closing.is_some_and(|closing| opening.is_none_or(|opening| closing < opening)) {
            return Err(invalid("Unexpected closing '}}'.".to_owned()));
        }

        let Some(opening) = opening else {
            return Ok(());
        };
        let content_start = opening + 2;
        let Some(relative_closing) = template[content_start..].find("}}") else {
            return Err(invalid("Unclosed '{{' placeholder.".to_owned()));
        };
        let closing = content_start + relative_closing;
        if template[content_start..closing].contains("{{") {
            return Err(invalid(
                "Nested '{{' placeholder braces are invalid.".to_owned(),
            ));
        }

        let placeholder = &template[opening..closing + 2];
        if !matches!(placeholder, "{{DATE}}" | "{{DATETIME}}") {
            return Err(invalid(format!("Unsupported placeholder '{placeholder}'.")));
        }
        cursor = closing + 2;
    }
}

pub fn write_note(path: &Path, contents: &str) -> io::Result<()> {
    let path = fs::canonicalize(path)?;
    let permissions = fs::metadata(&path)?.permissions();
    #[cfg(windows)]
    if permissions.readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Note is read-only",
        ));
    }
    #[cfg(windows)]
    return atomic_replace(&path, contents.as_bytes(), None);
    #[cfg(not(windows))]
    atomic_replace(&path, contents.as_bytes(), Some(permissions))
}

pub struct NoteDraft {
    pub note_path: PathBuf,
    pub saved_contents: String,
    pub contents: String,
}

pub fn list_note_drafts(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut drafts = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|ext| ext == "json")
        {
            drafts.push(entry.path());
        }
    }
    drafts.sort();
    Ok(drafts)
}

pub fn read_note_draft(path: &Path) -> io::Result<NoteDraft> {
    let value: Value = serde_json::from_slice(&fs::read(path)?)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid recovery draft");
    if value.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(invalid());
    }
    let note_path = PathBuf::from(
        value
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(invalid)?,
    );
    if !note_path.is_absolute() {
        return Err(invalid());
    }
    Ok(NoteDraft {
        note_path,
        saved_contents: value
            .get("saved_contents")
            .and_then(Value::as_str)
            .ok_or_else(invalid)?
            .to_owned(),
        contents: value
            .get("contents")
            .and_then(Value::as_str)
            .ok_or_else(invalid)?
            .to_owned(),
    })
}

fn encode_note_draft(draft: &NoteDraft) -> io::Result<Vec<u8>> {
    let path = if draft.note_path.is_absolute() {
        draft.note_path.clone()
    } else {
        std::env::current_dir()?.join(&draft.note_path)
    };
    let path = path.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Note path cannot be stored as text",
        )
    })?;
    serde_json::to_vec(&json!({
        "version": 1,
        "path": path,
        "saved_contents": draft.saved_contents,
        "contents": draft.contents,
    }))
    .map_err(io::Error::other)
}

pub fn write_note_draft(folder: &Path, draft: &NoteDraft) -> io::Result<PathBuf> {
    let data = encode_note_draft(draft)?;
    fs::create_dir_all(folder)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    for index in 0..100 {
        let name = format!("{now}-{}-{index}", std::process::id());
        let temporary = folder.join(format!("{name}.tmp"));
        let target = folder.join(format!("{name}.json"));
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let result = file.write_all(&data).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result.and_then(|()| fs::rename(&temporary, &target)) {
            return match fs::remove_file(&temporary) {
                Ok(()) => Err(error),
                Err(cleanup) => Err(io::Error::new(
                    error.kind(),
                    format!(
                        "{error}; could not remove temporary draft {}: {cleanup}",
                        temporary.display()
                    ),
                )),
            };
        }
        return Ok(target);
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Could not allocate a recovery draft",
    ))
}

pub fn replace_note_draft(path: &Path, draft: &NoteDraft) -> io::Result<()> {
    atomic_replace(path, &encode_note_draft(draft)?, None)
}

fn atomic_replace(
    path: &Path,
    data: &[u8],
    permissions: Option<fs::Permissions>,
) -> io::Result<()> {
    atomic_replace_with(path, permissions, |file| file.write_all(data))
}

fn atomic_replace_with(
    path: &Path,
    permissions: Option<fs::Permissions>,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "File path has no parent"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    for index in 0..100 {
        let temporary = folder.join(format!("replace-{}-{now}-{index}.tmp", std::process::id()));
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let result = protect_staged_file(path, &temporary)
            .and_then(|()| {
                if let Some(permissions) = &permissions {
                    file.set_permissions(permissions.clone())?;
                }
                Ok(())
            })
            .and_then(|()| write(&mut file))
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result {
            return Err(cleanup_staged_file(&temporary, error));
        }
        return replace_file(&temporary, path);
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Could not allocate a temporary file",
    ))
}

#[cfg(windows)]
fn protect_staged_file(target: &Path, temporary: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Security::Authorization::{SetNamedSecurityInfoW, SE_FILE_OBJECT};
    use windows_sys::Win32::Security::{
        GetFileSecurityW, GetSecurityDescriptorDacl, ACL, DACL_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION,
    };
    use windows_sys::Win32::Storage::FileSystem::{EncryptFileW, FILE_ATTRIBUTE_ENCRYPTED};

    let target_name: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
    let temporary_name: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
    if fs::metadata(target)?.file_attributes() & FILE_ATTRIBUTE_ENCRYPTED != 0
        && unsafe { EncryptFileW(temporary_name.as_ptr()) } == 0
    {
        return Err(io::Error::last_os_error());
    }

    let mut length = 0;
    let result = unsafe {
        GetFileSecurityW(
            target_name.as_ptr(),
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            0,
            &mut length,
        )
    };
    if result != 0 {
        return Err(io::Error::other(
            "Could not determine security descriptor size",
        ));
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(122) {
        return Err(error);
    }
    let mut descriptor = vec![0u32; (length as usize).div_ceil(size_of::<u32>())];
    if unsafe {
        GetFileSecurityW(
            target_name.as_ptr(),
            DACL_SECURITY_INFORMATION,
            descriptor.as_mut_ptr().cast(),
            length,
            &mut length,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let mut present = 0;
    let mut defaulted = 0;
    let mut dacl: *mut ACL = std::ptr::null_mut();
    if unsafe {
        GetSecurityDescriptorDacl(
            descriptor.as_mut_ptr().cast(),
            &mut present,
            &mut dacl,
            &mut defaulted,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    if present == 0 {
        return Err(io::Error::other("Original file has no DACL"));
    }
    let result = unsafe {
        SetNamedSecurityInfoW(
            temporary_name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            dacl,
            std::ptr::null(),
        )
    };
    if result != 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }
    Ok(())
}

#[cfg(not(windows))]
fn protect_staged_file(_target: &Path, _temporary: &Path) -> io::Result<()> {
    Ok(())
}

fn cleanup_staged_file(temporary: &Path, error: io::Error) -> io::Error {
    match fs::remove_file(temporary) {
        Ok(()) => error,
        Err(cleanup) => io::Error::new(
            error.kind(),
            format!(
                "{error}; could not remove temporary file {}: {cleanup}",
                temporary.display()
            ),
        ),
    }
}

#[cfg(windows)]
fn replace_file(temporary: &Path, target: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;

    let backup = temporary.with_extension("bak");
    match backup.try_exists() {
        Ok(false) => {}
        Ok(true) => {
            return Err(cleanup_staged_file(
                temporary,
                io::Error::new(io::ErrorKind::AlreadyExists, "Backup path already exists"),
            ));
        }
        Err(error) => return Err(cleanup_staged_file(temporary, error)),
    }
    let target_name: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
    let temporary_name: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
    let backup_name: Vec<u16> = backup.as_os_str().encode_wide().chain(Some(0)).collect();
    // A backup is needed because ReplaceFileW can fail after moving the original.
    let result = unsafe {
        ReplaceFileW(
            target_name.as_ptr(),
            temporary_name.as_ptr(),
            backup_name.as_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if result == 0 {
        return Err(replacement_failure(
            temporary,
            &backup,
            io::Error::last_os_error(),
        ));
    }
    fs::remove_file(&backup).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "File was saved, but backup {} could not be removed: {error}",
                backup.display()
            ),
        )
    })
}

#[cfg(windows)]
fn replacement_failure(temporary: &Path, backup: &Path, error: io::Error) -> io::Error {
    match backup.try_exists() {
        Ok(false) => cleanup_staged_file(temporary, error),
        Ok(true) | Err(_) => io::Error::new(
            error.kind(),
            format!(
                "{error}; replacement was interrupted. Check original backup {} and staged file {}",
                backup.display(),
                temporary.display()
            ),
        ),
    }
}

#[cfg(not(windows))]
fn replace_file(temporary: &Path, target: &Path) -> io::Result<()> {
    fs::rename(temporary, target).map_err(|error| cleanup_staged_file(temporary, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_folder_preparation_validates_before_creating_directories() {
        let directory = tempfile::tempdir().unwrap();
        let new_folder = directory.path().join("new-project");
        let projects = vec![Project {
            name: "New".into(),
            folder: new_folder.clone(),
            template_id: None,
        }];
        let relative = PathBuf::from("relative-project");

        assert!(prepare_project_folders(&projects, 1, std::slice::from_ref(&new_folder)).is_err());
        let error =
            prepare_project_folders(&projects, 0, &[new_folder.clone(), relative]).unwrap_err();
        assert!(error.to_string().contains("absolute path"));
        assert!(!new_folder.exists());
    }

    #[test]
    fn portable_initialization_creates_defaults_without_overwriting_custom_templates() {
        let directory = tempfile::tempdir().unwrap();
        initialize_default_templates(directory.path()).unwrap();
        let daily = directory.path().join("settings").join("daily-template.md");
        let entry = directory.path().join("settings").join("entry-template.md");
        assert_eq!(
            fs::read_to_string(&entry).unwrap(),
            include_str!("../packaging/defaults/entry-template.md")
        );
        fs::write(&daily, "custom template").unwrap();
        initialize_default_templates(directory.path()).unwrap();
        assert_eq!(fs::read_to_string(&daily).unwrap(), "custom template");
    }

    #[test]
    fn note_replacement_preserves_original_if_staging_fails() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("note.md");
        fs::write(&path, "original note").unwrap();

        let result = atomic_replace_with(&path, None, |file| {
            file.write_all(b"partial replacement")?;
            Err(io::Error::other("simulated write failure"))
        });

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original note");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        write_note(&path, "complete replacement").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "complete replacement");
    }

    #[cfg(unix)]
    #[test]
    fn note_staging_sets_permissions_before_writing() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("note.md");
        fs::write(&path, "original").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let permissions = fs::metadata(&path).unwrap().permissions();
        atomic_replace_with(&path, Some(permissions), |file| {
            assert_eq!(file.metadata()?.permissions().mode() & 0o777, 0o600);
            file.write_all(b"replacement")
        })
        .unwrap();
    }

    #[test]
    fn note_save_does_not_recreate_a_missing_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing.md");
        assert!(write_note(&path, "new contents").is_err());
        assert!(!path.exists());
    }

    #[cfg(windows)]
    #[test]
    fn note_save_does_not_replace_a_read_only_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("note.md");
        fs::write(&path, "original").unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions).unwrap();
        let result = write_note(&path, "replacement");
        let contents = fs::read_to_string(&path).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&path, permissions).unwrap();
        assert!(result.is_err());
        assert_eq!(contents, "original");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[cfg(windows)]
    #[test]
    fn interrupted_replacement_keeps_backup_and_staged_contents() {
        let directory = tempfile::tempdir().unwrap();
        let staged = directory.path().join("staged.tmp");
        let backup = directory.path().join("staged.bak");
        fs::write(&staged, "edited").unwrap();
        fs::write(&backup, "original").unwrap();
        let error = replacement_failure(&staged, &backup, io::Error::other("simulated failure"));
        assert!(error.to_string().contains("replacement was interrupted"));
        assert_eq!(fs::read_to_string(&staged).unwrap(), "edited");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "original");
    }

    #[cfg(windows)]
    #[test]
    fn staged_note_inherits_no_additional_directory_permissions() {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Security::{
            GetFileSecurityW, GetSecurityDescriptorControl, GetSecurityDescriptorDacl, ACL,
            DACL_SECURITY_INFORMATION,
        };

        fn security(path: &Path) -> (u16, Vec<u8>) {
            let name: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
            let mut size = 0;
            unsafe {
                GetFileSecurityW(
                    name.as_ptr(),
                    DACL_SECURITY_INFORMATION,
                    std::ptr::null_mut(),
                    0,
                    &mut size,
                );
            }
            let mut descriptor = vec![0u32; (size as usize).div_ceil(size_of::<u32>())];
            assert_ne!(
                unsafe {
                    GetFileSecurityW(
                        name.as_ptr(),
                        DACL_SECURITY_INFORMATION,
                        descriptor.as_mut_ptr().cast(),
                        size,
                        &mut size,
                    )
                },
                0
            );
            let mut control = 0;
            let mut revision = 0;
            assert_ne!(
                unsafe {
                    GetSecurityDescriptorControl(
                        descriptor.as_mut_ptr().cast(),
                        &mut control,
                        &mut revision,
                    )
                },
                0
            );
            let mut present = 0;
            let mut defaulted = 0;
            let mut dacl: *mut ACL = std::ptr::null_mut();
            assert_ne!(
                unsafe {
                    GetSecurityDescriptorDacl(
                        descriptor.as_mut_ptr().cast(),
                        &mut present,
                        &mut dacl,
                        &mut defaulted,
                    )
                },
                0
            );
            assert_ne!(present, 0);
            assert!(!dacl.is_null());
            let bytes =
                unsafe { std::slice::from_raw_parts(dacl.cast::<u8>(), (*dacl).AclSize as usize) }
                    .to_vec();
            (control, bytes)
        }

        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("note.md");
        let staged = directory.path().join("staged.tmp");
        fs::write(&target, "original").unwrap();
        fs::write(&staged, "").unwrap();
        protect_staged_file(&target, &staged).unwrap();
        let (_, target_dacl) = security(&target);
        let (control, staged_dacl) = security(&staged);
        assert_ne!(control & 0x1000, 0);
        assert_eq!(staged_dacl, target_dacl);
    }

    #[test]
    fn replacing_draft_keeps_one_recoverable_file() {
        let directory = tempfile::tempdir().unwrap();
        let mut draft = NoteDraft {
            note_path: directory.path().join("note.md"),
            saved_contents: "original".into(),
            contents: "first".into(),
        };
        let path = write_note_draft(directory.path(), &draft).unwrap();
        for contents in ["second", "third"] {
            draft.contents = contents.into();
            replace_note_draft(&path, &draft).unwrap();
            assert_eq!(
                list_note_drafts(directory.path()).unwrap(),
                vec![path.clone()]
            );
            assert_eq!(read_note_draft(&path).unwrap().contents, contents);
        }
    }

    #[cfg(windows)]
    #[test]
    fn failed_draft_replacement_preserves_original_and_removes_temporary_file() {
        use std::os::windows::fs::OpenOptionsExt;

        let directory = tempfile::tempdir().unwrap();
        let mut draft = NoteDraft {
            note_path: directory.path().join("note.md"),
            saved_contents: "original".into(),
            contents: "first".into(),
        };
        let path = write_note_draft(directory.path(), &draft).unwrap();
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        draft.contents = "second".into();
        assert!(replace_note_draft(&path, &draft).is_err());
        drop(lock);
        assert_eq!(read_note_draft(&path).unwrap().contents, "first");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn daily_note_uses_year_month_day_path_and_renders_date() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).expect("valid date");

        let (path, contents) = open_or_create_daily_note(
            directory.path(),
            date,
            "## {{DATE}}\n\n",
            DailyFormat::Markdown,
            &[],
        )
        .expect("daily note created");

        assert_eq!(path, directory.path().join("2026").join("11").join("26.md"));
        assert_eq!(contents, "## 2026-11-26\n\n");
    }

    #[test]
    fn opening_existing_note_never_replaces_its_contents() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).expect("valid date");
        let path = daily_note_path(directory.path(), date, DailyFormat::Markdown);
        fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
        fs::write(&path, "Existing journal text.\n").expect("write existing note");

        let (_, contents) = open_or_create_daily_note(
            directory.path(),
            date,
            "## {{DATE}}\n\n",
            DailyFormat::Markdown,
            &[],
        )
        .expect("existing note opened");

        assert_eq!(contents, "Existing journal text.\n");
    }

    #[test]
    fn text_daily_note_is_separate_and_reopens_without_replacing_contents() {
        let directory = tempfile::tempdir().unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let (path, contents) = open_or_create_daily_note(
            directory.path(),
            date,
            "Notes {{DATE}}\n",
            DailyFormat::Text,
            &[],
        )
        .unwrap();
        assert_eq!(
            path,
            directory.path().join("2026").join("11").join("26.txt")
        );
        assert_eq!(contents, "Notes 2026-11-26\n");
        fs::write(&path, "unchanged\r\n").unwrap();
        let (_, reopened) = open_or_create_daily_note(
            directory.path(),
            date,
            "replacement",
            DailyFormat::Text,
            &[],
        )
        .unwrap();
        assert_eq!(reopened, "unchanged\r\n");
        assert!(!daily_note_path(directory.path(), date, DailyFormat::Markdown).exists());
    }

    #[test]
    fn csv_daily_note_starts_empty_and_reopens_without_replacing_contents() {
        let directory = tempfile::tempdir().unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let (path, contents) = open_or_create_daily_note(
            directory.path(),
            date,
            "This Markdown template must not be used.",
            DailyFormat::Csv,
            &[],
        )
        .unwrap();
        assert_eq!(
            path,
            directory.path().join("2026").join("11").join("26.csv")
        );
        assert!(contents.is_empty());
        assert!(fs::read_to_string(&path).unwrap().is_empty());

        fs::write(&path, "Name,Value\nExample,1\n").unwrap();
        let (_, reopened) =
            open_or_create_daily_note(directory.path(), date, "replacement", DailyFormat::Csv, &[])
                .unwrap();
        assert_eq!(reopened, "Name,Value\nExample,1\n");
    }

    #[test]
    fn csv_daily_note_writes_configured_headers_with_csv_escaping() {
        let directory = tempfile::tempdir().unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let headers = vec!["Date".into(), "Time".into(), "Notes, Attendees".into()];
        let (path, contents) =
            open_or_create_daily_note(directory.path(), date, "", DailyFormat::Csv, &headers)
                .unwrap();

        assert_eq!(contents, "Date,Time,\"Notes, Attendees\"\n");
        assert_eq!(fs::read_to_string(path).unwrap(), contents);
    }

    #[test]
    fn existing_daily_note_opens_even_if_the_template_is_invalid() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).expect("valid date");
        let path = daily_note_path(directory.path(), date, DailyFormat::Markdown);
        fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
        fs::write(&path, "Keep this existing note.\n").expect("write existing note");

        let (_, contents) = open_or_create_daily_note(
            directory.path(),
            date,
            "{{UNKNOWN}}",
            DailyFormat::Markdown,
            &[],
        )
        .expect("existing note opens without using the template");

        assert_eq!(contents, "Keep this existing note.\n");
    }

    #[test]
    fn invalid_daily_template_does_not_create_a_note() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).expect("valid date");
        let path = daily_note_path(directory.path(), date, DailyFormat::Markdown);

        let error = open_or_create_daily_note(
            directory.path(),
            date,
            "{{UNKNOWN}}",
            DailyFormat::Markdown,
            &[],
        )
        .expect_err("invalid placeholders are rejected");

        assert!(error.to_string().contains("Supported placeholders"));
        assert!(!path.exists());
    }

    #[test]
    fn entry_is_appended_without_changing_existing_text() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 26).expect("valid date");
        let contents = add_entry(
            "## 2026-11-26\n\nExisting thought.",
            "### {{DATETIME}}\n\n",
            date,
            "09:30",
        );

        assert_eq!(
            contents,
            "## 2026-11-26\n\nExisting thought.\n\n### 2026-11-26 09:30\n\n"
        );
    }

    #[test]
    fn template_validation_accepts_supported_placeholders() {
        validate_template_placeholders("## {{DATE}}\n\n### {{DATETIME}}\n")
            .expect("supported placeholders are accepted");
    }

    #[test]
    fn template_validation_rejects_unknown_and_malformed_placeholders_with_guidance() {
        for template in ["{{PROJECT}}", "{{DATE", "DATETIME}}", "{{{{DATE}}"] {
            let error = validate_template_placeholders(template)
                .expect_err("invalid placeholders are rejected")
                .to_string();

            assert!(error.contains("Supported placeholders"));
            assert!(error.contains("save the template again"));
        }
    }

    #[test]
    fn saving_journal_root_preserves_other_settings() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let settings_path = directory.path().join("settings").join("settings.json");
        fs::create_dir_all(settings_path.parent().expect("settings directory"))
            .expect("create settings directory");
        fs::write(&settings_path, r#"{"Other":"preserve me"}"#).expect("write settings");

        save_journal_root(
            &settings_path,
            directory.path(),
            &directory.path().join("Notes"),
        )
        .expect("save journal root");

        let value: Value =
            serde_json::from_str(&fs::read_to_string(settings_path).expect("read settings"))
                .expect("valid settings json");
        assert_eq!(value["Other"], "preserve me");
        assert_eq!(
            value["Journal_Folder"],
            directory.path().join("Notes").to_string_lossy().as_ref()
        );
    }

    #[test]
    fn word_wrap_defaults_on_and_round_trips_without_losing_settings() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        fs::write(&settings_path, "// Header\n{\"Other\":\"keep\"}\n").unwrap();
        assert!(
            load_settings(&settings_path, directory.path())
                .unwrap()
                .word_wrap
        );
        save_word_wrap(&settings_path, false).unwrap();
        assert!(
            !load_settings(&settings_path, directory.path())
                .unwrap()
                .word_wrap
        );
        let contents = fs::read_to_string(&settings_path).unwrap();
        assert!(contents.starts_with("// Header\n"));
        assert_eq!(parse_settings(&contents).unwrap()["Other"], "keep");
        save_journal_root(
            &settings_path,
            directory.path(),
            &directory.path().join("notes"),
        )
        .unwrap();
        assert!(
            !load_settings(&settings_path, directory.path())
                .unwrap()
                .word_wrap
        );
        fs::write(&settings_path, r#"{"Word_Wrap":"no"}"#).unwrap();
        assert!(load_settings(&settings_path, directory.path()).is_err());
    }

    #[test]
    fn daily_csv_headers_load_as_an_optional_string_array_and_survive_settings_updates() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        fs::write(
            &settings_path,
            r#"{"Daily_CSV_Headers":["Date","Time","Notes"]}"#,
        )
        .unwrap();

        let settings = load_settings(&settings_path, directory.path()).unwrap();
        assert_eq!(
            settings.daily_csv_headers,
            ["Date", "Time", "Notes"].map(str::to_owned)
        );
        save_project_settings(&settings_path, directory.path(), &settings.projects, 0).unwrap();
        assert_eq!(
            load_settings(&settings_path, directory.path())
                .unwrap()
                .daily_csv_headers,
            ["Date", "Time", "Notes"].map(str::to_owned)
        );
    }

    #[test]
    fn application_settings_save_projects_word_wrap_and_csv_headers_together() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        fs::write(&settings_path, r#"{"Other":"keep","Word_Wrap":true}"#).unwrap();
        let projects = vec![Project {
            name: "Study".to_owned(),
            folder: directory.path().join("study"),
            template_id: Some(5),
        }];
        let headers = vec!["Date".to_owned(), "Topic".to_owned()];

        save_application_settings(
            &settings_path,
            directory.path(),
            &projects,
            0,
            false,
            &headers,
        )
        .unwrap();

        let settings = load_settings(&settings_path, directory.path()).unwrap();
        assert_eq!(settings.projects, projects);
        assert_eq!(settings.active_project, 0);
        assert!(!settings.word_wrap);
        assert_eq!(settings.daily_csv_headers, headers);
        let saved: Value = serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
        assert_eq!(saved["Other"], "keep");
    }

    #[test]
    fn default_csv_headers_are_written_to_settings_and_can_be_disabled() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        let defaults = ["Date", "Time", "Notes"].map(str::to_owned);

        assert_eq!(
            load_settings(&settings_path, directory.path())
                .unwrap()
                .daily_csv_headers,
            defaults
        );
        save_word_wrap(&settings_path, true).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
        assert_eq!(saved["Daily_CSV_Headers"], json!(defaults));

        fs::write(&settings_path, r#"{"Daily_CSV_Headers":[]}"#).unwrap();
        assert!(load_settings(&settings_path, directory.path())
            .unwrap()
            .daily_csv_headers
            .is_empty());
    }

    #[test]
    fn malformed_daily_csv_headers_are_reported() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        for contents in [
            r#"{"Daily_CSV_Headers":"Date,Time,Notes"}"#,
            r#"{"Daily_CSV_Headers":["Date",2,"Notes"]}"#,
        ] {
            fs::write(&settings_path, contents).unwrap();
            let error = match load_settings(&settings_path, directory.path()) {
                Ok(_) => panic!("malformed CSV header settings were accepted"),
                Err(error) => error,
            };
            assert!(error.to_string().contains("Daily_CSV_Headers"));
        }
    }

    #[test]
    fn existing_settings_with_line_comments_can_be_loaded_and_updated() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let settings_path = directory.path().join("settings.json");
        fs::write(
            &settings_path,
            "// User settings\n{\n  \"Journal_Folder\": \"old-notes\"\n}\n",
        )
        .expect("write settings");

        let loaded = load_settings(&settings_path, directory.path()).expect("load settings");
        assert_eq!(loaded.journal_root, PathBuf::from("old-notes"));

        save_journal_root(
            &settings_path,
            directory.path(),
            &directory.path().join("new-notes"),
        )
        .expect("update settings");
        let saved = fs::read_to_string(settings_path).expect("read settings");
        assert!(saved.starts_with("// User settings\n"));
        assert!(saved.contains("\"Journal_Folder\":"));
    }

    #[test]
    fn projects_round_trip_and_keep_legacy_settings() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let settings_path = directory.path().join("settings.json");
        fs::write(
            &settings_path,
            "// Keep comment\n{\"Journal_Folder\":\"old-notes\",\"Other\":42}",
        )
        .expect("write settings");
        let legacy = load_settings(&settings_path, directory.path()).expect("legacy settings");
        assert_eq!(legacy.projects[0].name, "Journal");
        assert_eq!(legacy.active_project, 0);

        let projects = vec![
            legacy.projects[0].clone(),
            Project {
                name: "Study".into(),
                folder: directory.path().join("Study"),
                template_id: None,
            },
        ];
        save_project_settings(&settings_path, directory.path(), &projects, 1).expect("save");
        let loaded = load_settings(&settings_path, directory.path()).expect("reload");
        assert_eq!(loaded.projects, projects);
        assert_eq!(loaded.active_project, 1);
        assert_eq!(loaded.journal_root, projects[1].folder);
        let saved = fs::read_to_string(settings_path).expect("read settings");
        assert!(saved.starts_with("// Keep comment\n"));
        assert_eq!(parse_settings(&saved).unwrap()["Other"], 42);
    }

    #[test]
    fn malformed_project_settings_report_an_error() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("settings.json");
        fs::write(&path, r#"{"Projects":[],"Active_Project":0}"#).expect("write settings");
        assert!(load_settings(&path, directory.path()).is_err());
        fs::write(
            &path,
            r#"{"Projects":[{"name":"A","folder":"a","template_id":1},{"name":"B","folder":"b","template_id":1}],"Active_Project":0}"#,
        )
        .unwrap();
        assert!(load_settings(&path, directory.path()).is_err());
    }

    #[test]
    fn journal_tree_lists_recognized_files_in_chronological_order() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let november = directory.path().join("2026").join("11");
        let october = directory.path().join("2026").join("10");
        fs::create_dir_all(&november).expect("create November folder");
        fs::create_dir_all(&october).expect("create October folder");
        fs::write(november.join("26.md"), "today").expect("write daily note");
        fs::write(november.join("11-summary.md"), "summary").expect("write summary");
        fs::write(november.join("readme.txt"), "not a journal note").expect("write text file");
        fs::write(november.join("26.csv"), "a,b").expect("write csv");
        fs::write(october.join("31.MD"), "previous month").expect("write uppercase extension");

        let tree = list_journal_tree(directory.path()).expect("list journal tree");

        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].name, "2026");
        assert_eq!(tree[0].months[0].name, "10");
        assert_eq!(tree[0].months[0].notes.len(), 1);
        assert_eq!(tree[0].months[1].name, "11");
        assert_eq!(tree[0].months[1].notes.len(), 4);
        assert_eq!(tree[0].months[1].notes[0].file_name().unwrap(), "26.csv");
        assert_eq!(tree[0].months[1].notes[1].file_name().unwrap(), "26.md");
        assert_eq!(
            tree[0].months[1].notes[3].file_name().unwrap(),
            "11-summary.md"
        );
    }

    #[test]
    fn journal_tree_sorts_years_and_months_chronologically() {
        let directory = tempfile::tempdir().expect("temporary directory");
        for (year, month, day) in [
            ("2024", "12", "31"),
            ("2026", "01", "01"),
            ("2026", "11", "26"),
        ] {
            let folder = directory.path().join(year).join(month);
            fs::create_dir_all(&folder).expect("create month folder");
            fs::write(folder.join(format!("{day}.md")), "note").expect("write note");
        }

        let tree = list_journal_tree(directory.path()).expect("list journal tree");

        assert_eq!(
            tree.iter()
                .map(|year| year.name.as_str())
                .collect::<Vec<_>>(),
            vec!["2024", "2026"]
        );
        assert_eq!(
            tree[1]
                .months
                .iter()
                .map(|month| month.name.as_str())
                .collect::<Vec<_>>(),
            vec!["01", "11"]
        );
    }

    #[test]
    fn search_matches_markdown_contents_case_insensitively() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let month = directory.path().join("2026").join("11");
        fs::create_dir_all(&month).expect("create month folder");
        let matching_note = month.join("26.md");
        fs::write(&matching_note, "Meeting notes\nFollow-up ACTION items").expect("write note");
        fs::write(month.join("25.md"), "Reading notes").expect("write other note");
        let text_note = month.join("26.txt");
        fs::write(&text_note, "ACTION in a text note").expect("write text note");
        fs::write(month.join("26.csv"), [0xff]).expect("write unrelated CSV");
        let tree = list_journal_tree(directory.path()).expect("list journal tree");

        let matches = search_journal_notes(&tree, "action").expect("search journal");
        let no_matches = search_journal_notes(&tree, "not present").expect("search journal");

        assert_eq!(matches, vec![matching_note, text_note]);
        assert!(no_matches.is_empty());
    }

    #[test]
    fn supplementary_csv_discovery_avoids_tree_duplicates() {
        let directory = tempfile::tempdir().unwrap();
        for path in [
            "root.csv",
            "other\\single.CSV",
            "2026\\11\\26.csv",
            "2026\\11\\nested\\data.csv",
        ] {
            let file = directory.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "value").unwrap();
        }
        let tree = list_journal_tree(directory.path()).unwrap();
        let files = list_supplementary_csv(directory.path()).unwrap();
        assert_eq!(
            tree.iter()
                .flat_map(|year| &year.months)
                .flat_map(|month| &month.notes)
                .filter(|path| path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("csv")))
                .count(),
            1
        );
        assert_eq!(
            files,
            vec![
                PathBuf::from("2026\\11\\nested\\data.csv"),
                PathBuf::from("other\\single.CSV"),
                PathBuf::from("root.csv"),
            ]
        );
    }

    #[test]
    fn template_files_can_be_loaded_and_saved() {
        let directory = tempfile::tempdir().expect("temporary directory");
        fs::create_dir_all(directory.path()).expect("create settings folder");
        fs::write(
            directory.path().join("daily-template.md"),
            "## {{DATE}}\n\n",
        )
        .expect("write daily template");
        fs::write(
            directory.path().join("entry-template.md"),
            "### {{DATETIME}}\n\n",
        )
        .expect("write entry template");

        let (daily, entry) = load_templates(directory.path()).expect("load templates");
        assert_eq!(daily, "## {{DATE}}\n\n");
        assert_eq!(entry, "### {{DATETIME}}\n\n");

        save_templates(
            directory.path(),
            "## {{DATE}}\n\nDaily sections",
            "### {{DATETIME}}\n\nEntry sections",
        )
        .expect("save templates");
        let (daily, entry) = load_templates(directory.path()).expect("reload templates");
        assert_eq!(daily, "## {{DATE}}\n\nDaily sections");
        assert_eq!(entry, "### {{DATETIME}}\n\nEntry sections");
    }
}
