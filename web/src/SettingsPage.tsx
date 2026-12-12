import { useEffect, useMemo, useState, type KeyboardEvent } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import ConfirmDialog from "./ConfirmDialog";

export type ProjectData = {
  name: string;
  folder: string;
  templateId: number | null;
};

export type SettingsData = {
  projects: ProjectData[];
  activeProject: number;
  wordWrap: boolean;
  dailyCsvHeaders: string[];
  trayAvailable: boolean;
};

type Props = {
  initial: SettingsData;
  onSave: (settings: SettingsData) => Promise<void>;
  onCancel: () => void;
  onEditTemplates: (target: number | null) => void;
  onDirtyChange: (dirty: boolean) => void;
};

function initialRows(projects: ProjectData[]) {
  const rows = projects.map((project) => ({ ...project }));
  while (rows.length < 3) rows.push({ name: "", folder: "", templateId: null });
  return rows;
}

export default function SettingsPage({
  initial,
  onSave,
  onCancel,
  onEditTemplates,
  onDirtyChange,
}: Props) {
  const [projects, setProjects] = useState(() => initialRows(initial.projects));
  const [activeRow, setActiveRow] = useState(initial.activeProject);
  const [wordWrap, setWordWrap] = useState(initial.wordWrap);
  const [headersText, setHeadersText] = useState(initial.dailyCsvHeaders.join(", "));
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const [confirmation, setConfirmation] = useState<
    { kind: "remove-project"; index: number } | { kind: "discard-settings" } | null
  >(null);

  const settings = useMemo<SettingsData>(() => {
    const populated = projects
      .map((project, index) => ({ project, index }))
      .filter(({ project }) => project.name.trim() || project.folder.trim());
    const activeProject = Math.max(
      0,
      populated.findIndex(({ index }) => index === activeRow),
    );
    return {
      projects: populated.map(({ project }) => ({
        ...project,
        name: project.name.trim(),
        folder: project.folder.trim(),
      })),
      activeProject,
      wordWrap,
      dailyCsvHeaders: headersText
        .split(",")
        .map((header) => header.trim())
        .filter(Boolean),
      trayAvailable: initial.trayAvailable,
    };
  }, [activeRow, headersText, initial.trayAvailable, projects, wordWrap]);

  const dirty = JSON.stringify(settings) !== JSON.stringify(initial);
  const populatedCount = projects.filter((project) => project.name.trim() || project.folder.trim()).length;

  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);
  useEffect(() => () => onDirtyChange(false), [onDirtyChange]);

  const updateProject = (index: number, patch: Partial<ProjectData>) => {
    setProjects((current) =>
      current.map((project, row) => row === index ? { ...project, ...patch } : project),
    );
  };

  const addProject = () => {
    setProjects((current) => [...current, { name: "", folder: "", templateId: null }]);
  };

  const removeProject = (index: number) => {
    const project = projects[index];
    if (!project) return;
    const populated = Boolean(project.name.trim() || project.folder.trim());
    if (populated && populatedCount <= 1) return;
    if (populated) {
      setConfirmation({ kind: "remove-project", index });
      return;
    }
    removeProjectRow(index);
  };

  const removeProjectRow = (index: number) => {
    setProjects((current) => current.filter((_, row) => row !== index));
    setActiveRow((current) => {
      if (current === index) return Math.max(0, Math.min(index, projects.length - 2));
      return current > index ? current - 1 : current;
    });
  };

  const browseFolder = async (index: number) => {
    try {
      const path = await open({
        directory: true,
        multiple: false,
        title: "Choose an existing project folder",
      });
      if (typeof path === "string") updateProject(index, { folder: path });
    } catch (reason) {
      setError(`Could not open folder picker: ${reason instanceof Error ? reason.message : String(reason)}`);
    }
  };

  const save = async () => {
    setSaving(true);
    setError("");
    try {
      await onSave(settings);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSaving(false);
    }
  };

  const cancel = () => {
    if (dirty) {
      setConfirmation({ kind: "discard-settings" });
      return;
    }
    onCancel();
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      event.stopPropagation();
      void save();
    }
  };

  return (
    <div className="app-shell settings-app">
      <header className="topbar">
        <div className="topbar-left">
          <button className="quiet-button" onClick={cancel}>File <span className="material-symbols-rounded">expand_more</span></button>
          <span className="topbar-divider" />
          <span className="eyebrow">Journal folder</span>
          <span className="project-select static-project">{initial.projects[initial.activeProject]?.name ?? "Journal"}</span>
        </div>
        <span className="settings-app-title">Notes Journal</span>
      </header>

      <main className="settings-scroll" onKeyDown={handleKeyDown}>
        <div className="settings-content">
          <header className="settings-page-header">
            <div className="settings-title-group">
              <button className="icon-button secondary-icon" aria-label="Back to editor" onClick={cancel}>
                <span className="material-symbols-rounded" aria-hidden="true">arrow_back</span>
              </button>
              <div>
                <div className="settings-title-line">
                  <h1>Application settings</h1>
                  <span className={`settings-dirty ${dirty ? "is-dirty" : "is-saved"}`}>
                    <span /> {dirty ? "Unsaved" : "Saved"}
                  </span>
                </div>
                <p>Manage project folders, default CSV columns, and workspace preferences.</p>
              </div>
            </div>
            <div className="settings-page-actions">
              <button className="secondary-button" onClick={cancel} disabled={saving}>Discard changes</button>
              <button className="primary-button" onClick={() => void save()} disabled={!dirty || saving}>
                <span className="material-symbols-rounded" aria-hidden="true">save</span> Save settings
              </button>
            </div>
          </header>

          {error && <div className="settings-error" role="alert">{error}</div>}

          <section className="settings-card project-settings-card">
            <div className="settings-card-heading">
              <div>
                <h2>Project folders</h2>
                <p>Enter an absolute path or browse for an existing folder. Missing new project folders are created when settings are saved. Removing a project never deletes its files; at least one project must remain.</p>
              </div>
              <button className="secondary-button" onClick={addProject} disabled={saving}>
                <span className="material-symbols-rounded" aria-hidden="true">add</span> Add project row
              </button>
            </div>
            <div className="project-column-labels">
              <span>Project name</span><span>Folder path</span><span>Active</span><span>Template</span><span>Remove</span>
            </div>
            <div className="project-rows">
              {projects.map((project, index) => (
                <div className="project-settings-row" key={`project-${index}`}>
                  <input
                    aria-label={`Project ${index + 1} name`}
                    placeholder="Project name"
                    value={project.name}
                    onChange={(event) => updateProject(index, { name: event.target.value })}
                    disabled={saving}
                  />
                  <div className="folder-input-group">
                    <input
                      aria-label={`Project ${index + 1} folder path`}
                      placeholder="Enter path or browse…"
                      value={project.folder}
                      onChange={(event) => updateProject(index, { folder: event.target.value })}
                      disabled={saving}
                    />
                    <button className="secondary-button browse-button" onClick={() => void browseFolder(index)} disabled={saving}>Browse…</button>
                  </div>
                  <label className="active-project-radio" title="Set as active project">
                    <input
                      type="radio"
                      name="active-project"
                      checked={activeRow === index}
                      onChange={() => setActiveRow(index)}
                      disabled={saving || !project.name.trim() || !project.folder.trim()}
                    />
                    <span>{activeRow === index ? "Active" : "Set active"}</span>
                  </label>
                  <button
                    className="secondary-button project-template-button"
                    title={dirty ? "Save project settings before editing templates" : "Edit project templates"}
                    onClick={() => onEditTemplates(
                      projects
                        .slice(0, index)
                        .filter((row) => row.name.trim() || row.folder.trim()).length,
                    )}
                    disabled={saving || dirty || !project.name.trim() || !project.folder.trim()}
                  >
                    <span className="material-symbols-rounded" aria-hidden="true">edit_note</span> Template…
                  </button>
                  <button
                    className="remove-project-button"
                    onClick={() => removeProject(index)}
                    disabled={saving || (Boolean(project.name.trim() || project.folder.trim()) && populatedCount <= 1)}
                  >
                    Remove
                  </button>
                </div>
              ))}
            </div>
          </section>

          <div className="settings-two-column">
            <section className="settings-card">
              <h2>Daily CSV headers</h2>
              <p>Default columns for newly created daily CSV files. Existing CSV files are unchanged.</p>
              <label className="settings-field">
                <span>Comma-separated column headers</span>
                <input
                  className="monospace-input"
                  value={headersText}
                  onChange={(event) => setHeadersText(event.target.value)}
                  placeholder="Date, Time, Notes"
                  disabled={saving}
                />
              </label>
              <span className="settings-help">Leave empty to create daily CSV files without a header row.</span>
            </section>

            <section className="settings-card">
              <h2>Workspace &amp; recovery</h2>
              <label className="settings-choice">
                <input type="checkbox" checked={wordWrap} onChange={(event) => setWordWrap(event.target.checked)} disabled={saving} />
                <span><strong>Remember Word wrap preference</strong><small>Shared across Markdown, TXT, and CSV Source editors.</small></span>
              </label>
              <div className="settings-choice disabled-choice">
                <input type="checkbox" checked={initial.trayAvailable} readOnly disabled />
                <span>
                  <strong>Minimize to Windows notification area</strong>
                  <small>{initial.trayAvailable ? "Minimizing or closing hides the window. Use the tray icon to reopen or exit." : "Tray startup failed; the window stays on the taskbar."}</small>
                </span>
              </div>
            </section>
          </div>

          <section className="settings-card default-template-card">
            <div>
              <h2>Default templates</h2>
              <p>Edit the daily-note and entry layouts used by projects without custom templates. Changes apply only to future notes and entries.</p>
            </div>
            <button
              className="secondary-button"
              onClick={() => onEditTemplates(null)}
              disabled={saving || dirty}
            >
              <span className="material-symbols-rounded" aria-hidden="true">edit_note</span> Default templates…
            </button>
          </section>
        </div>
      </main>
      {confirmation?.kind === "remove-project" && (
        <ConfirmDialog
          title={`Remove ${projects[confirmation.index]?.name || "project"}?`}
          message="This project will be removed from Notes Journal settings."
          details="Its folder, journal files, and saved templates will not be deleted."
          confirmLabel="Remove project"
          destructive
          onCancel={() => setConfirmation(null)}
          onConfirm={() => {
            removeProjectRow(confirmation.index);
            setConfirmation(null);
          }}
        />
      )}
      {confirmation?.kind === "discard-settings" && (
        <ConfirmDialog
          title="Discard settings changes?"
          message="Your unsaved project and workspace changes will be lost."
          confirmLabel="Discard changes"
          destructive
          onCancel={() => setConfirmation(null)}
          onConfirm={() => {
            setConfirmation(null);
            onCancel();
          }}
        />
      )}
    </div>
  );
}
