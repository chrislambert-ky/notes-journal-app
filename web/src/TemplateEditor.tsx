import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import ConfirmDialog from "./ConfirmDialog";

export type TemplateData = {
  target: number | null;
  projectName: string;
  folderPath: string;
  dailyTemplate: string;
  entryTemplate: string;
  projectSpecific: boolean;
};

type Props = {
  initial: TemplateData;
  onSave: (dailyTemplate: string, entryTemplate: string) => Promise<void>;
  onCancel: () => void;
  onDirtyChange: (dirty: boolean) => void;
};

function placeholdersAreValid(template: string) {
  const placeholders = template.match(/\{\{[^}]*\}\}|\{[^}]*\}/g) ?? [];
  return placeholders.every((placeholder) =>
    placeholder === "{{DATE}}" || placeholder === "{{DATETIME}}",
  );
}

export default function TemplateEditor({
  initial,
  onSave,
  onCancel,
  onDirtyChange,
}: Props) {
  const [daily, setDaily] = useState(initial.dailyTemplate);
  const [entry, setEntry] = useState(initial.entryTemplate);
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const [discardConfirmationOpen, setDiscardConfirmationOpen] = useState(false);
  const dailyRef = useRef<HTMLTextAreaElement>(null);
  const entryRef = useRef<HTMLTextAreaElement>(null);
  const dirty = daily !== initial.dailyTemplate || entry !== initial.entryTemplate;
  const valid = placeholdersAreValid(daily) && placeholdersAreValid(entry);

  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);
  useEffect(() => () => onDirtyChange(false), [onDirtyChange]);

  const insertPlaceholder = (
    editor: HTMLTextAreaElement | null,
    token: string,
    update: (value: string) => void,
  ) => {
    if (!editor) return;
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    const next = editor.value.slice(0, start) + token + editor.value.slice(end);
    update(next);
    requestAnimationFrame(() => {
      editor.focus();
      editor.setSelectionRange(start + token.length, start + token.length);
    });
  };

  const save = async () => {
    if (!valid) {
      setError("Use only {{DATE}} and {{DATETIME}} placeholders, with matching braces.");
      return;
    }
    setSaving(true);
    setError("");
    try {
      await onSave(daily, entry);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSaving(false);
    }
  };

  const cancel = () => {
    if (dirty) {
      setDiscardConfirmationOpen(true);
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
    <div className="app-shell settings-app template-app">
      <header className="topbar">
        <div className="topbar-left">
          <button className="quiet-button" onClick={cancel}>File <span className="material-symbols-rounded">expand_more</span></button>
          <span className="topbar-divider" />
          <span className="eyebrow">Journal folder</span>
          <span className="project-select static-project">{initial.projectName}</span>
        </div>
        <button className="secondary-button" onClick={cancel}>
          <span className="material-symbols-rounded" aria-hidden="true">settings</span> Settings
        </button>
      </header>

      <main className="settings-scroll" onKeyDown={handleKeyDown}>
        <div className="settings-content template-content">
          <header className="settings-page-header">
            <div className="settings-title-group">
              <button className="icon-button secondary-icon" aria-label="Back to settings" onClick={cancel}>
                <span className="material-symbols-rounded" aria-hidden="true">arrow_back</span>
              </button>
              <div>
                <div className="settings-title-line">
                  <h1>{initial.projectName}</h1>
                  <span className={`settings-dirty ${dirty ? "is-dirty" : "is-saved"}`}>
                    <span /> {dirty ? "Unsaved" : "Saved"}
                  </span>
                </div>
                <p>
                  {initial.projectSpecific ? "Project-specific copies" : "Using default templates"} · {initial.folderPath}
                </p>
              </div>
            </div>
            <div className="settings-page-actions">
              <button className="secondary-button" onClick={cancel} disabled={saving}>Discard</button>
              <button className="primary-button" onClick={() => void save()} disabled={!dirty || !valid || saving}>
                <span className="material-symbols-rounded" aria-hidden="true">save</span> Save templates
              </button>
            </div>
          </header>

          <div className={`template-validation ${valid ? "valid" : "invalid"}`} role={valid ? "status" : "alert"}>
            <span className="material-symbols-rounded" aria-hidden="true">{valid ? "info" : "error"}</span>
            <span>
              {error || "Supported placeholders: {{DATE}} and {{DATETIME}}. Template changes apply only to future notes and entries."}
            </span>
            <strong>{valid ? "Placeholders valid" : "Invalid placeholder"}</strong>
          </div>

          <div className="template-editors">
            <section className="template-card">
              <header className="template-card-header">
                <div><h2>Daily note template</h2><span>daily-template.md</span></div>
                <button className="secondary-button token-button" onClick={() => insertPlaceholder(dailyRef.current, "{{DATE}}", setDaily)}>
                  {"{{DATE}}"}
                </button>
              </header>
              <div className="template-source">
                <div className="template-line-numbers" aria-hidden="true">
                  {daily.split("\n").map((_, index) => <span key={index}>{index + 1}</span>)}
                </div>
                <textarea
                  ref={dailyRef}
                  aria-label="Daily note template source"
                  value={daily}
                  spellCheck={false}
                  onChange={(event) => { setDaily(event.target.value); setError(""); }}
                />
              </div>
              <footer>Applied to new YYYY\MM\DD.md and .txt notes <span>{daily.split("\n").length} lines</span></footer>
            </section>

            <section className="template-card">
              <header className="template-card-header">
                <div><h2>Entry template</h2><span>entry-template.md</span></div>
                <button className="secondary-button token-button" onClick={() => insertPlaceholder(entryRef.current, "{{DATETIME}}", setEntry)}>
                  {"{{DATETIME}}"}
                </button>
              </header>
              <div className="template-source">
                <div className="template-line-numbers" aria-hidden="true">
                  {entry.split("\n").map((_, index) => <span key={index}>{index + 1}</span>)}
                </div>
                <textarea
                  ref={entryRef}
                  aria-label="Entry template source"
                  value={entry}
                  spellCheck={false}
                  onChange={(event) => { setEntry(event.target.value); setError(""); }}
                />
              </div>
              <footer>Appended by Add entry and saved immediately <span>{entry.split("\n").length} lines</span></footer>
            </section>
          </div>
        </div>
      </main>
      {discardConfirmationOpen && (
        <ConfirmDialog
          title="Discard template changes?"
          message="Your unsaved daily-note and entry template edits will be lost."
          confirmLabel="Discard changes"
          destructive
          onCancel={() => setDiscardConfirmationOpen(false)}
          onConfirm={() => {
            setDiscardConfirmationOpen(false);
            onCancel();
          }}
        />
      )}
    </div>
  );
}
