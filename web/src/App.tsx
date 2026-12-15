import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";
import SettingsPage, { type SettingsData } from "./SettingsPage";
import TemplateEditor, { type TemplateData } from "./TemplateEditor";
import ConfirmDialog from "./ConfirmDialog";
import { highlightSource } from "./highlighting";
import { checkpointNote, type CheckpointResult } from "./recovery";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent as ReactMouseEvent,
  type KeyboardEvent as ReactKeyboardEvent,
  type SetStateAction,
} from "react";

type NoteItem = {
  name: string;
  path: string;
  kind: "md" | "txt" | "csv";
};

type MonthItem = {
  name: string;
  notes: NoteItem[];
};

type YearItem = {
  name: string;
  months: MonthItem[];
};

type Workspace = {
  projectName: string;
  projectPath: string;
  projects: SettingsData["projects"];
  activeProject: number;
  years: YearItem[];
  supplementaryCsv: string[];
  drafts: string[];
  recoveryError: string | null;
  wordWrap: boolean;
  trayAvailable: boolean;
};

type NoteState = {
  path: string;
  contents: string;
  savedContents: string;
  recoveryPath: string | null;
  recovered: boolean;
  conflict: boolean;
};

type SaveResult = {
  recoveryRemoved: boolean;
  recoveryWarning: string | null;
};

type EntryResult = SaveResult & {
  contents: string;
};

type CsvTableData = {
  rows: string[][];
  columnCount: number;
};

type CsvSort = {
  column: number;
  direction: "ascending" | "descending";
};

type EditorMode = "source" | "preview" | "table";
type ConfirmationKind = "csv-removal" | "note-discard" | "exit";

type TrayProjectSelection = {
  index: number;
  project: SettingsData["projects"][number];
};

const CSV_COLUMN_COLORS = ["#004ac6", "#394c84", "#943700", "#0369a1", "#475569"];

function icon(name: string, extraClass = "") {
  return (
    <span className={`material-symbols-rounded ${extraClass}`} aria-hidden="true">
      {name}
    </span>
  );
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function noteKind(path: string): NoteItem["kind"] {
  const extension = path.split(".").pop()?.toLowerCase();
  return extension === "txt" || extension === "csv" ? extension : "md";
}

function formatName(kind: NoteItem["kind"]): string {
  return kind === "md" ? "Markdown" : kind.toUpperCase();
}

function folderExpansionForNote(path: string): Set<string> {
  const parts = path.split(/[\\/]/);
  const year = parts.at(-3);
  const month = parts.at(-2);
  return year && month ? new Set([year, `${year}/${month}`]) : new Set();
}

function App() {
  const [workspace, setWorkspace] = useState<Workspace | null>(null);
  const [note, setNoteState] = useState<NoteState | null>(null);
  const noteRef = useRef<NoteState | null>(null);
  const setNote = useCallback((value: SetStateAction<NoteState | null>) => {
    const next = typeof value === "function" ? value(noteRef.current) : value;
    noteRef.current = next;
    setNoteState(next);
  }, []);
  const [mode, setMode] = useState<EditorMode>("source");
  const [wordWrap, setWordWrap] = useState(true);
  const [searchText, setSearchText] = useState("");
  const [searchResults, setSearchResults] = useState<Set<string> | null>(null);
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const [status, setStatus] = useState("Opening the journal…");
  const [busy, setBusy] = useState(false);
  const [entryFocusPath, setEntryFocusPath] = useState<string | null>(null);
  const [createMenuOpen, setCreateMenuOpen] = useState(false);
  const [fileMenuOpen, setFileMenuOpen] = useState(false);
  const [projectMenuOpen, setProjectMenuOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsData, setSettingsData] = useState<SettingsData | null>(null);
  const [settingsDirty, setSettingsDirty] = useState(false);
  const [templateData, setTemplateData] = useState<TemplateData | null>(null);
  const [templateDirty, setTemplateDirty] = useState(false);
  const [confirmation, setConfirmation] = useState<ConfirmationKind | null>(null);
  const [lineScrollTop, setLineScrollTop] = useState(0);
  const [sourceScrollLeft, setSourceScrollLeft] = useState(0);
  const [csvTable, setCsvTable] = useState<CsvTableData | null>(null);
  const [csvError, setCsvError] = useState("");
  const [csvHeader, setCsvHeader] = useState(true);
  const [csvFilter, setCsvFilter] = useState("");
  const [csvSort, setCsvSort] = useState<CsvSort | null>(null);
  const [selectedCsvRows, setSelectedCsvRows] = useState<Set<number>>(new Set());
  const [selectedCsvColumns, setSelectedCsvColumns] = useState<Set<number>>(new Set());
  const [csvPending, setCsvPending] = useState(false);
  const [csvStructurePending, setCsvStructurePending] = useState(false);
  const [csvEditingRows, setCsvEditingRows] = useState<number[] | null>(null);
  const [csvColumnWidths, setCsvColumnWidths] = useState<number[]>([]);
  const editorRef = useRef<HTMLTextAreaElement>(null);
  const fileMenuRef = useRef<HTMLDivElement>(null);
  const initialNote = useRef<Promise<NoteState> | null>(null);
  const checkpoint = useRef({ contents: "", pending: null as Promise<void> | null });
  const csvSourceRef = useRef("");
  const csvQueueRef = useRef<Promise<void>>(Promise.resolve());
  const csvPendingCount = useRef(0);
  const csvResizeCleanup = useRef<(() => void) | null>(null);
  const dirty = note !== null && (note.contents !== note.savedContents || csvPending);
  const currentKind = note ? noteKind(note.path) : "md";
  const canPreview = currentKind === "md";
  const highlightedSource = useMemo(
    () => note ? highlightSource(note.contents, currentKind) : "&nbsp;",
    [currentKind, note?.contents],
  );
  const trayMenuKey = JSON.stringify([workspace?.projects, workspace?.activeProject]);

  useEffect(() => {
    if (busy || !entryFocusPath) return;
    const editor = editorRef.current;
    if (
      editor && note?.path === entryFocusPath && mode === "source" &&
      document.hasFocus() &&
      (document.activeElement === document.body || document.activeElement === editor)
    ) {
      editor.focus();
      editor.setSelectionRange(editor.value.length, editor.value.length);
      editor.scrollTop = editor.scrollHeight;
    }
    setEntryFocusPath(null);
  }, [busy, entryFocusPath, mode, note?.path]);

  useEffect(() => {
    if (!fileMenuOpen) return;
    const closeOnOutsideClick = (event: PointerEvent) => {
      if (event.target instanceof Node && !fileMenuRef.current?.contains(event.target)) {
        setFileMenuOpen(false);
      }
    };
    document.addEventListener("pointerdown", closeOnOutsideClick);
    return () => document.removeEventListener("pointerdown", closeOnOutsideClick);
  }, [fileMenuOpen]);

  useEffect(() => {
    if (note) csvSourceRef.current = note.contents;
  }, [note?.path]);

  useEffect(() => {
    if (!note || currentKind !== "csv" || mode !== "table") {
      setCsvTable(null);
      setCsvError("");
      return;
    }
    if (csvPending) return;
    let active = true;
    void invoke<CsvTableData>("parse_csv", { source: note.contents })
      .then((table) => {
        if (!active || csvPendingCount.current > 0) return;
        setCsvTable(table);
        setCsvError("");
      })
      .catch((error: unknown) => {
        if (!active || csvPendingCount.current > 0) return;
        setCsvTable(null);
        setCsvError(`Cannot display CSV table: ${errorText(error)}`);
      });
    return () => {
      active = false;
    };
  }, [currentKind, mode, note?.contents, note?.path, csvPending]);

  useEffect(() => {
    setCsvHeader(true);
    setCsvFilter("");
    setCsvSort(null);
    setCsvEditingRows(null);
    setSelectedCsvRows(new Set());
    setSelectedCsvColumns(new Set());
    setCsvColumnWidths([]);
  }, [note?.path]);

  useEffect(() => () => csvResizeCleanup.current?.(), []);

  const refreshWorkspace = useCallback(async () => {
    const data = await invoke<Workspace>("load_workspace");
    setWorkspace(data);
    setWordWrap(data.wordWrap);
  }, []);

  const loadPath = useCallback(async (path: string) => {
    const opened = await invoke<NoteState>("open_note", { path });
    checkpoint.current.contents = opened.contents;
    csvSourceRef.current = opened.contents;
    setNote(opened);
    setMode("source");
    setLineScrollTop(0);
    setStatus(
      opened.conflict
        ? "Draft restored, but the original file changed outside the app; saving is blocked."
        : opened.recovered
          ? "Draft restored. The original file is unchanged."
          : `Opened ${opened.path}`,
    );
    await refreshWorkspace();
  }, [refreshWorkspace]);

  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        initialNote.current ??= invoke<NoteState>("open_initial_note");
        const opened = await initialNote.current;
        const data = await invoke<Workspace>("load_workspace");
        if (!active) return;
        setWorkspace(data);
        setWordWrap(data.wordWrap);
        setNote(opened);
        checkpoint.current.contents = opened.contents;
        csvSourceRef.current = opened.contents;
        setExpanded(folderExpansionForNote(opened.path));
        setStatus(
          opened.conflict
            ? "Draft restored, but the original file changed outside the app; saving is blocked."
            : opened.recovered
              ? "Draft restored. The original file is unchanged."
              : `Opened ${opened.path}`,
        );
      } catch (error) {
        if (active) setStatus(`Could not open the journal: ${errorText(error)}`);
      }
    })();
    return () => {
      active = false;
    };
  }, []);

  const queueCsvOperation = useCallback((operation: (source: string) => Promise<string>, structural = false) => {
    if (!note || currentKind !== "csv") return Promise.resolve(false);
    const notePath = note.path;
    csvPendingCount.current += 1;
    setCsvPending(true);
    const queued = csvQueueRef.current
      .then(async () => {
        const updated = await operation(csvSourceRef.current);
        csvSourceRef.current = updated;
        if (structural) setCsvTable(null);
        setNote((current) =>
          current?.path === notePath
            ? { ...current, contents: updated }
            : current,
        );
        setCsvError("");
        return true;
      })
      .catch((error: unknown) => {
        const message = errorText(error);
        setCsvError(message);
        setStatus(`Could not edit CSV table: ${message}`);
        return false;
      })
      .finally(() => {
        csvPendingCount.current -= 1;
        if (csvPendingCount.current === 0) setCsvPending(false);
      });
    csvQueueRef.current = queued.then(() => undefined);
    return queued;
  }, [currentKind, note]);

  const editCsvCell = useCallback((row: number, column: number, value: string) => {
    setCsvTable((current) => {
      if (!current) return current;
      const rows = current.rows.map((fields) => [...fields]);
      while (rows[row] && rows[row].length <= column) rows[row].push("");
      if (rows[row]) rows[row][column] = value;
      return { ...current, rows };
    });
    void queueCsvOperation((source) =>
      invoke<string>("edit_csv_cell", { source, row, column, value }),
    );
  }, [queueCsvOperation]);

  const addCsvRow = useCallback(() => {
    setCsvStructurePending(true);
    void queueCsvOperation((source) => invoke<string>("add_csv_row", { source }), true)
      .finally(() => setCsvStructurePending(false));
  }, [queueCsvOperation]);

  const addCsvColumn = useCallback(() => {
    setCsvStructurePending(true);
    void queueCsvOperation((source) => invoke<string>("add_csv_column", { source }), true)
      .finally(() => setCsvStructurePending(false));
  }, [queueCsvOperation]);

  const removeSelectedCsv = useCallback(() => {
    if (selectedCsvRows.size === 0 && selectedCsvColumns.size === 0) return;
    setConfirmation("csv-removal");
  }, [selectedCsvColumns, selectedCsvRows]);

  const removeSelectedCsvConfirmed = useCallback(() => {
    setCsvStructurePending(true);
    void queueCsvOperation((source) =>
      invoke<string>("remove_csv_selection", {
        source,
        rows: [...selectedCsvRows],
        columns: [...selectedCsvColumns],
      }), true,
    ).then((succeeded) => {
      if (!succeeded) return;
      setSelectedCsvRows(new Set());
      setSelectedCsvColumns(new Set());
    }).finally(() => setCsvStructurePending(false));
    setConfirmation(null);
  }, [queueCsvOperation, selectedCsvColumns, selectedCsvRows]);

  const checkpointNow = useCallback(async (): Promise<boolean> => {
    await csvQueueRef.current;
    let changed = false;
    try {
      await checkpointNote(
        checkpoint.current,
        () => noteRef.current,
        async (snapshot, previousContents) => {
          const result = await invoke<CheckpointResult>("checkpoint_note", {
            ...snapshot,
            previousContents,
          });
          changed = true;
          return result;
        },
        (snapshot, result) => setNote((current) =>
          current?.path === snapshot.path
            ? {
                ...current,
                recoveryPath: result.recoveryPath,
                recovered: result.recoveryPath !== null && current.recovered,
                conflict: current.conflict || result.conflict,
              }
            : current,
        ),
      );
      if (changed) await refreshWorkspace();
      return true;
    } catch (error) {
      setStatus(`Could not save recovery data. Your edits are still open: ${errorText(error)}`);
      return false;
    }
  }, [refreshWorkspace, setNote]);

  const exitNow = useCallback(async () => {
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      await invoke("exit_app");
    } catch (error) {
      setStatus(`Could not exit Notes Journal: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [checkpointNow]);

  const requestExit = useCallback(async () => {
    if (busy) return;
    if (settingsDirty || templateDirty) {
      setConfirmation("exit");
      return;
    }
    await exitNow();
  }, [busy, exitNow, settingsDirty, templateDirty]);

  const discardNoteChangesNow = useCallback(async () => {
    if (!note || busy) return;
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      const current = noteRef.current;
      if (!current) return;
      const opened = await invoke<NoteState>("discard_note_changes", {
        path: current.path,
        recoveryPath: current.recoveryPath,
        expectedRecoveryContents: checkpoint.current.contents,
      });
      setNote(opened);
      checkpoint.current.contents = opened.contents;
      csvSourceRef.current = opened.contents;
      setMode("source");
      setStatus("Note changes discarded; the saved file was reloaded.");
      await refreshWorkspace();
    } catch (error) {
      setStatus(`Could not discard note changes: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, note, refreshWorkspace]);

  const discardNoteChanges = useCallback(() => {
    if (!note || busy) return;
    setConfirmation("note-discard");
  }, [busy, note]);

  const confirmPendingAction = useCallback(async () => {
    const pending = confirmation;
    setConfirmation(null);
    if (pending === "csv-removal") removeSelectedCsvConfirmed();
    else if (pending === "note-discard") await discardNoteChangesNow();
    else if (pending === "exit") await exitNow();
  }, [confirmation, discardNoteChangesNow, exitNow, removeSelectedCsvConfirmed]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    void listen("tray-exit-request", async () => {
      if (settingsDirty || templateDirty) {
        try {
          const window = getCurrentWindow();
          await window.unminimize();
          await window.show();
          await window.setFocus();
        } catch (error) {
          setStatus(`Could not show the exit confirmation: ${errorText(error)}`);
          return;
        }
      }
      await requestExit();
    })
      .then((dispose) => {
      if (disposed) dispose();
      else unlisten = dispose;
      })
      .catch((error: unknown) => setStatus(`Could not register tray exit action: ${errorText(error)}`));
    return () => {
    disposed = true;
    unlisten?.();
    };
  }, [requestExit, settingsDirty, templateDirty]);

  useEffect(() => {
    if (!note || (note.contents === checkpoint.current.contents
      && (note.contents !== note.savedContents || note.conflict))
      || (note.contents === note.savedContents && !note.conflict && !note.recoveryPath)) return;
    const timer = window.setTimeout(() => {
      void checkpointNow();
    }, 2000);
    return () => window.clearTimeout(timer);
  }, [checkpointNow, note]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    void getCurrentWindow()
      .onCloseRequested(async (event) => {
        event.preventDefault();
        if (busy) return;
        if (!workspace?.trayAvailable && (settingsDirty || templateDirty)) {
          setConfirmation("exit");
          return;
        }
        setBusy(true);
        try {
          if (!(await checkpointNow())) return;
          try {
            await invoke("close_window");
          } catch (error) {
            setStatus(`Could not close the app: ${errorText(error)}`);
          }
        } finally {
          setBusy(false);
        }
      })
      .then((dispose) => {
        if (disposed) dispose();
        else unlisten = dispose;
      })
      .catch((error: unknown) => setStatus(`Could not prepare window close: ${errorText(error)}`));
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [busy, checkpointNow, settingsDirty, templateDirty, workspace?.trayAvailable]);

  const requestOpen = useCallback(async (path: string) => {
    if (busy) return;
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      await loadPath(path);
    } catch (error) {
      setStatus(`Could not open note: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, loadPath]);

  const createToday = useCallback(async (format: NoteItem["kind"]) => {
    if (busy) return;
    setCreateMenuOpen(false);
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      const opened = await invoke<NoteState>("open_today", { format });
      checkpoint.current.contents = opened.contents;
      csvSourceRef.current = opened.contents;
      setNote(opened);
      setMode("source");
      setStatus(
        opened.recovered
          ? "Draft restored. The original file is unchanged."
          : `Today's ${formatName(format)} note is ready.`,
      );
      await refreshWorkspace();
    } catch (error) {
      setStatus(`Could not create or open today's note: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, refreshWorkspace]);

  const chooseFile = useCallback(async () => {
    if (busy) return;
    setFileMenuOpen(false);
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "Journal notes", extensions: ["md", "txt", "csv"] }],
      });
      if (typeof selected === "string") await requestOpen(selected);
    } catch (error) {
      setStatus(`Could not open file picker: ${errorText(error)}`);
    }
  }, [busy, requestOpen]);

  const save = useCallback(async () => {
    if (!note || busy) return;
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      const current = noteRef.current;
      if (!current) return;
      const contents = current.contents;
      const result = await invoke<SaveResult>("save_note", {
        path: current.path,
        expectedSavedContents: current.savedContents,
        contents,
      });
      const saved = {
        ...current,
        contents,
        savedContents: contents,
        recoveryPath: result.recoveryRemoved ? null : current.recoveryPath,
        recovered: !result.recoveryRemoved && current.recoveryPath !== null,
        conflict: false,
      };
      setNote(saved);
      checkpoint.current.contents = saved.contents;
      csvSourceRef.current = contents;
      setStatus(result.recoveryWarning ?? "Saved.");
      await refreshWorkspace();
    } catch (error) {
      setStatus(`Could not save note: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, note, refreshWorkspace]);

  const addEntry = useCallback(async (restoreEditorFocus = false) => {
    if (!note || currentKind === "csv" || busy) return;
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      const current = noteRef.current;
      if (!current) return;
      const result = await invoke<EntryResult>("add_entry", {
        path: current.path,
        expectedSavedContents: current.savedContents,
        contents: current.contents,
      });
      setNote({
        ...current,
        contents: result.contents,
        savedContents: result.contents,
        recoveryPath: result.recoveryRemoved ? null : current.recoveryPath,
        recovered: !result.recoveryRemoved && current.recoveryPath !== null,
        conflict: false,
      });
      checkpoint.current.contents = result.contents;
      if (restoreEditorFocus) setEntryFocusPath(current.path);
      setStatus(result.recoveryWarning ?? "Entry added and saved.");
      await refreshWorkspace();
    } catch (error) {
      setStatus(`Could not add entry: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, currentKind, note, refreshWorkspace]);

  const runSearch = useCallback(async () => {
    if (!searchText.trim()) {
      setSearchResults(null);
      setStatus("Search cleared.");
      return;
    }
    setBusy(true);
    try {
      const matches = await invoke<string[]>("search_notes", { query: searchText });
      setSearchResults(new Set(matches));
      setStatus(`${matches.length} matching ${matches.length === 1 ? "note" : "notes"}.`);
    } catch (error) {
      setStatus(`Search failed: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [searchText]);

  const openSettings = useCallback(async () => {
    if (busy) return;
    setBusy(true);
    try {
      if (!(await checkpointNow())) return;
      const settings = await invoke<SettingsData>("get_application_settings");
      setSettingsData(settings);
      setSettingsDirty(false);
      setProjectMenuOpen(false);
      setStatus("");
      setSettingsOpen(true);
    } catch (error) {
      setStatus(`Could not load settings: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow]);

  const saveSettings = useCallback(async (settings: SettingsData) => {
    const previousPath = workspace?.projectPath;
    setBusy(true);
    try {
      await invoke("save_application_settings", {
        projects: settings.projects,
        activeProject: settings.activeProject,
        wordWrap: settings.wordWrap,
        dailyCsvHeaders: settings.dailyCsvHeaders,
      });
      const updatedWorkspace = await invoke<Workspace>("load_workspace");
      const opened = updatedWorkspace.projectPath !== previousPath
        ? await invoke<NoteState>("open_latest_markdown")
        : null;
      setWorkspace(updatedWorkspace);
      setWordWrap(updatedWorkspace.wordWrap);
      setSettingsData(settings);
      if (opened) {
        setNote(opened);
        checkpoint.current.contents = opened.contents;
        csvSourceRef.current = opened.contents;
        setExpanded(folderExpansionForNote(opened.path));
        setSearchText("");
        setSearchResults(null);
      }
      setSettingsOpen(false);
      setSettingsDirty(false);
      setStatus("Settings saved.");
    } finally {
      setBusy(false);
    }
  }, [workspace?.projectPath]);

  const openTemplateEditor = useCallback(async (target: number | null) => {
    if (!(await checkpointNow())) return;
    setBusy(true);
    try {
      const templates = await invoke<TemplateData>("get_templates", { target });
      setTemplateData(templates);
      setTemplateDirty(false);
      setStatus("");
      setSettingsOpen(false);
    } catch (error) {
      setStatus(`Could not load templates: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [checkpointNow]);

  const saveTemplateEdits = useCallback(async (dailyTemplate: string, entryTemplate: string) => {
    if (!templateData) return;
    setBusy(true);
    try {
      await invoke("save_templates", {
        target: templateData.target,
        dailyTemplate,
        entryTemplate,
      });
      const settings = await invoke<SettingsData>("get_application_settings");
      setSettingsData(settings);
      setTemplateData(null);
      setTemplateDirty(false);
      setSettingsOpen(true);
      setStatus("Templates saved.");
    } finally {
      setBusy(false);
    }
  }, [templateData]);

  const cancelTemplateEdits = () => {
    setTemplateData(null);
    setTemplateDirty(false);
    setSettingsOpen(true);
  };

  const switchProject = useCallback(async (index: number) => {
    if (!workspace || index === workspace.activeProject) {
      setProjectMenuOpen(false);
      return;
    }
    if (busy) return;
    setBusy(true);
    setProjectMenuOpen(false);
    try {
      if (!(await checkpointNow())) return;
      const opened = await invoke<NoteState>("switch_project", { index });
      setNote(opened);
      checkpoint.current.contents = opened.contents;
      csvSourceRef.current = opened.contents;
      setMode("source");
      setLineScrollTop(0);
      setExpanded(folderExpansionForNote(opened.path));
      setSearchText("");
      setSearchResults(null);
      await refreshWorkspace();
      setStatus(`Switched to ${workspace.projects[index]?.name ?? "project"}.`);
    } catch (error) {
      setStatus(`Could not switch projects: ${errorText(error)}`);
    } finally {
      setBusy(false);
    }
  }, [busy, checkpointNow, refreshWorkspace, workspace]);

  useEffect(() => {
    if (!workspace?.trayAvailable) return;
    void invoke("refresh_tray_menu").catch((error: unknown) =>
      setStatus(`Could not update the tray project menu: ${errorText(error)}`),
    );
  }, [trayMenuKey, workspace?.trayAvailable]);

  useEffect(() => {
    let disposed = false;
    const unlisteners: Array<() => void> = [];
    const register = (promise: Promise<() => void>) => {
      void promise.then((unlisten) => {
        if (disposed) unlisten();
        else unlisteners.push(unlisten);
      }).catch((error: unknown) =>
        setStatus(`Could not register tray project actions: ${errorText(error)}`),
      );
    };
    register(listen<TrayProjectSelection>("tray-project-request", (event) => {
      const { index, project } = event.payload;
      const current = workspace?.projects[index];
      if (!current || current.name !== project.name || current.folder !== project.folder
        || current.templateId !== project.templateId) {
        setStatus("Could not switch projects: the project list changed. Open the tray menu again.");
        return;
      }
      if (settingsDirty || templateDirty || confirmation || busy) {
        setStatus("Could not switch projects: finish the current action and save or discard settings or template changes first.");
        return;
      }
      setSettingsOpen(false);
      setTemplateData(null);
      void switchProject(index);
    }));
    register(listen<string>("tray-project-error", (event) =>
      setStatus(`Could not switch projects: ${event.payload}`),
    ));
    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, [busy, confirmation, settingsDirty, switchProject, templateDirty, workspace]);

  const clearSearch = () => {
    setSearchText("");
    setSearchResults(null);
    setStatus("Search cleared.");
  };

  const toggleFolder = (key: string) => {
    setExpanded((previous) => {
      const next = new Set(previous);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const visibleYears = useMemo(() => {
    if (!workspace) return [];
    if (!searchResults) return workspace.years;
    return workspace.years
      .map((year) => ({
        ...year,
        months: year.months
          .map((month) => ({
            ...month,
            notes: month.notes.filter((item) => searchResults.has(item.path)),
          }))
          .filter((month) => month.notes.length > 0),
      }))
      .filter((year) => year.months.length > 0);
  }, [searchResults, workspace]);

  const visibleCsvRows = useMemo(() => {
    const rows = csvTable?.rows ?? [];
    if (csvEditingRows) return csvEditingRows.filter((index) => index < rows.length);
    const firstDataRow = csvHeader && rows.length > 0 ? 1 : 0;
    const filter = csvFilter.trim().toLowerCase();
    const indices = Array.from({ length: Math.max(0, rows.length - firstDataRow) }, (_, index) => index + firstDataRow)
      .filter((index) => !filter || rows[index].some((value) => value.toLowerCase().includes(filter)));
    if (csvSort) {
      indices.sort((left, right) => {
        const leftValue = rows[left][csvSort.column] ?? "";
        const rightValue = rows[right][csvSort.column] ?? "";
        const order = leftValue.toLowerCase().localeCompare(rightValue.toLowerCase());
        return csvSort.direction === "ascending" ? order : -order;
      });
    }
    return indices;
  }, [csvEditingRows, csvFilter, csvHeader, csvSort, csvTable]);

  const toggleCsvRow = (row: number) => {
    setSelectedCsvRows((current) => {
      const next = new Set(current);
      if (next.has(row)) next.delete(row);
      else next.add(row);
      return next;
    });
  };

  const toggleCsvColumn = (column: number) => {
    setSelectedCsvColumns((current) => {
      const next = new Set(current);
      if (next.has(column)) next.delete(column);
      else next.add(column);
      return next;
    });
  };

  const setCsvSortColumn = (column: number) => {
    setCsvSort((current) => {
      if (!current || current.column !== column) return { column, direction: "ascending" };
      if (current.direction === "ascending") return { column, direction: "descending" };
      return null;
    });
  };

  const startCsvColumnResize = (event: ReactMouseEvent<HTMLSpanElement>, column: number) => {
    event.preventDefault();
    csvResizeCleanup.current?.();
    const startX = event.clientX;
    const startWidth = csvColumnWidths[column] ?? 180;
    const onMove = (move: MouseEvent) => {
      const width = Math.max(90, startWidth + move.clientX - startX);
      setCsvColumnWidths((current) => {
        const next = [...current];
        next[column] = width;
        return next;
      });
    };
    const cleanup = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", cleanup);
      csvResizeCleanup.current = null;
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", cleanup, { once: true });
    csvResizeCleanup.current = cleanup;
  };

  const formatSelection = (action: string) => {
    const editor = editorRef.current;
    if (!editor || !note) return;
    const source = note.contents;
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    let insertStart = start;
    let insertEnd = end;
    let replacement = source.slice(start, end);

    if (action.startsWith("h")) {
      const lineStart = source.lastIndexOf("\n", start - 1) + 1;
      const nextBreak = source.indexOf("\n", end);
      const lineEnd = nextBreak === -1 ? source.length : nextBreak;
      const line = source.slice(lineStart, lineEnd);
      const text = line.replace(/^#{1,6}\s+/, "");
      const prefix = `${"#".repeat(Number(action.slice(1)))} `;
      insertStart = lineStart;
      insertEnd = lineEnd;
      replacement = `${prefix}${text}`;
    } else if (action === "bullet" || action === "numbered" || action === "task") {
      const lineStart = source.lastIndexOf("\n", start - 1) + 1;
      const nextBreak = source.indexOf("\n", end);
      const lineEnd = nextBreak === -1 ? source.length : nextBreak;
      const line = source.slice(lineStart, lineEnd);
      const prefix = action === "bullet" ? "- " : action === "numbered" ? "1. " : "- [ ] ";
      insertStart = lineStart;
      insertEnd = lineEnd;
      replacement = `${prefix}${line.replace(/^(?:[-*+] |\d+\. |- \[[ xX]\] )/, "")}`;
    } else {
      const delimiters: Record<string, [string, string]> = {
        bold: ["**", "**"],
        italic: ["*", "*"],
        strike: ["~~", "~~"],
        code: ["`", "`"],
        link: ["[", "](https://)"],
      };
      const [before, after] = delimiters[action] ?? ["", ""];
      if (!replacement && action === "link") replacement = "link text";
      insertStart = start;
      insertEnd = end;
      replacement = `${before}${replacement}${after}`;
    }

    const updated =
      source.slice(0, insertStart) + replacement + source.slice(insertEnd);
    setNote((current) => current?.path === note.path ? { ...current, contents: updated } : current);
    requestAnimationFrame(() => {
      editor.focus();
      editor.setSelectionRange(
        insertStart + replacement.length,
        insertStart + replacement.length,
      );
    });
  };

  const onEditorKeyDown = (event: ReactKeyboardEvent<HTMLTextAreaElement>) => {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
    const key = event.key.toLowerCase();
    if (key === "b" || key === "i" || key === "k") {
      event.preventDefault();
      formatSelection(key === "b" ? "bold" : key === "i" ? "italic" : "link");
    }
  };

  const onGlobalKeyDown = useCallback((event: KeyboardEvent) => {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
    const target = event.target as HTMLElement | null;
    const editingField = target instanceof HTMLInputElement && target.type !== "checkbox";
    if (event.key.toLowerCase() === "s" && (settingsOpen || templateData)) return;
    if (editingField && event.key.toLowerCase() !== "s") return;
    if (event.key.toLowerCase() === "s") {
      event.preventDefault();
      void save();
    } else if (event.key.toLowerCase() === "o") {
      event.preventDefault();
      void chooseFile();
    } else if (event.key.toLowerCase() === "q") {
      event.preventDefault();
      void requestExit();
    } else if (event.key === "Enter" && currentKind !== "csv") {
      event.preventDefault();
      void addEntry(target === editorRef.current);
    }
  }, [addEntry, chooseFile, currentKind, requestExit, save, settingsOpen, templateData]);

  useEffect(() => {
    window.addEventListener("keydown", onGlobalKeyDown);
    return () => window.removeEventListener("keydown", onGlobalKeyDown);
  }, [onGlobalKeyDown]);

  const noteStatus = note
    ? note.conflict
      ? "Conflict"
      : dirty
        ? "Unsaved"
        : "Saved"
    : "No note open";

  const exitConfirmation = confirmation === "exit" && (
    <ConfirmDialog
      title="Exit Notes Journal?"
      message="Unsaved project settings or template changes will be discarded."
      details="Unsaved note edits are checkpointed to recovery before exit."
      confirmLabel="Exit without saving"
      destructive
      onCancel={() => setConfirmation(null)}
      onConfirm={() => void confirmPendingAction()}
    />
  );
  const pageError = status.startsWith("Could not") && (
    <div className="busy-indicator error-status" role="alert">{status}</div>
  );

  if (templateData) {
    return (
      <>
        <TemplateEditor
          initial={templateData}
          onSave={saveTemplateEdits}
          onCancel={cancelTemplateEdits}
          onDirtyChange={setTemplateDirty}
        />
        {pageError}
        {exitConfirmation}
      </>
    );
  }

  if (settingsOpen && settingsData) {
    return (
      <>
        <SettingsPage
          initial={settingsData}
          onSave={saveSettings}
          onCancel={() => {
            setSettingsOpen(false);
            setSettingsDirty(false);
          }}
          onEditTemplates={(target) => void openTemplateEditor(target)}
          onDirtyChange={setSettingsDirty}
        />
        {pageError}
        {exitConfirmation}
      </>
    );
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-left">
          <div className="menu-anchor" ref={fileMenuRef}>
            <button className="quiet-button menu-trigger" aria-expanded={fileMenuOpen} onClick={() => setFileMenuOpen((open) => !open)}>
              File {icon("expand_more")}
            </button>
            {fileMenuOpen && (
              <div className="menu-popover" onClick={() => setFileMenuOpen(false)}>
                <button onClick={() => void chooseFile()}>{icon("folder_open")} Open… <kbd>Ctrl+O</kbd></button>
                <button onClick={() => void save()} disabled={!dirty}>{icon("save")} Save <kbd>Ctrl+S</kbd></button>
                <button
                  onClick={() => void discardNoteChanges()}
                  disabled={!note || busy || (!dirty && !note.recovered && !note.conflict)}
                >
                  {icon("undo")} Discard note changes…
                </button>
                <button
                  onClick={() => void requestExit()}
                >
                  {icon("logout")} Exit <kbd>Ctrl+Q</kbd>
                </button>
              </div>
            )}
          </div>
          <span className="topbar-divider" />
          <span className="eyebrow">Journal folder</span>
          <div className="menu-anchor">
            <button
              className="project-select"
              title={workspace?.projectPath ?? ""}
              aria-expanded={projectMenuOpen}
              onClick={() => setProjectMenuOpen(!projectMenuOpen)}
              disabled={busy || (workspace?.projects.length ?? 0) < 2}
            >
              {workspace?.projectName ?? "Journal"} {icon("expand_more")}
            </button>
            {projectMenuOpen && workspace && (
              <div className="menu-popover project-menu">
                {workspace.projects.map((project, index) => (
                  <button
                    key={`${project.folder}-${index}`}
                    className={index === workspace.activeProject ? "active-project-option" : ""}
                    onClick={() => void switchProject(index)}
                    disabled={busy}
                  >
                    {icon(index === workspace.activeProject ? "check_circle" : "folder")}
                    <span className="project-menu-label">
                      <strong>{project.name}</strong>
                      <small>{project.folder}</small>
                    </span>
                  </button>
                ))}
              </div>
            )}
          </div>
          <span className="folder-path">{workspace?.projectPath}</span>
        </div>
        <div className="topbar-actions">
          <button
            className="secondary-button"
            title="Manage projects and workspace settings"
            onClick={() => void openSettings()}
            disabled={busy}
          >
            {icon("settings")} Settings
          </button>
        </div>
      </header>

      <div className="workspace">
        <aside className="sidebar">
          <div className="sidebar-project-row">
            <div className="project-title">
              <span>{workspace?.projectName ?? "Journal"}</span>
              <div className="menu-anchor">
                <button
                  className="icon-button primary-icon"
                  aria-label="Create or open today's note"
                  title="New today's note (Markdown, TXT, CSV)"
                  onClick={() => setCreateMenuOpen(!createMenuOpen)}
                >
                  {icon("add")}
                </button>
                {createMenuOpen && (
                  <div className="menu-popover create-menu">
                    {(["md", "txt", "csv"] as const).map((format) => (
                      <button key={format} onClick={() => void createToday(format)}>
                        {icon(format === "csv" ? "table_chart" : "description")}
                        Today's {formatName(format)} note
                      </button>
                    ))}
                  </div>
                )}
              </div>
            </div>
            <button className="secondary-button compact" onClick={() => void refreshWorkspace()}>
              {icon("refresh")} Refresh
            </button>
          </div>

          <form
            className="search-panel"
            onSubmit={(event) => {
              event.preventDefault();
              void runSearch();
            }}
          >
            <label className="search-input">
              {icon("search")}
              <input
                type="search"
                placeholder="Search Markdown & TXT…"
                value={searchText}
                onChange={(event) => setSearchText(event.target.value)}
              />
            </label>
            <div className="search-actions">
              <button className="subtle-button" type="submit" disabled={busy}>Search</button>
              <button className="secondary-button compact" type="button" onClick={clearSearch}>Clear</button>
            </div>
            {searchResults && <span className="match-count">{searchResults.size} matching notes</span>}
          </form>

          <section className="sidebar-section drafts-section">
            <div className="section-heading">
              <span>Unsaved drafts</span>
              <span className="count-badge">{workspace?.drafts.length ?? 0}</span>
            </div>
            <div className="draft-list">
              {workspace?.drafts.map((path) => (
                <button key={path} className="draft-item" onClick={() => void requestOpen(path)}>
                  {icon(noteKind(path) === "csv" ? "table_chart" : "article", noteKind(path))}
                  <span>{path.split(/[\\/]/).slice(-3).join("\\")}</span>
                  <span className="unsaved-dot" aria-label="Unsaved draft" />
                </button>
              ))}
              {workspace?.drafts.length === 0 && <span className="empty-sidebar">No recovered drafts</span>}
            </div>
          </section>

          <nav className="tree-section" aria-label={searchResults ? "Search results" : "Journal entries"}>
            <div className="section-heading">{searchResults ? "Matching entries" : "Entries"}</div>
            <div className="tree-scroll">
              {visibleYears.map((year) => {
                const yearKey = year.name;
                const yearOpen = searchResults ? true : expanded.has(yearKey);
                return (
                  <div key={year.name}>
                    <button className="tree-row year-row" onClick={() => toggleFolder(yearKey)}>
                      {icon(yearOpen ? "folder_open" : "folder")}
                      <span>{year.name}</span>
                    </button>
                    {yearOpen && year.months.map((month) => {
                      const monthKey = `${year.name}/${month.name}`;
                      const monthOpen = searchResults ? true : expanded.has(monthKey);
                      return (
                        <div key={monthKey}>
                          <button className="tree-row month-row" onClick={() => toggleFolder(monthKey)}>
                            {icon(monthOpen ? "folder_open" : "folder")}
                            <span>{month.name}</span>
                          </button>
                          {monthOpen && month.notes.map((item) => (
                            <button
                              key={item.path}
                              className={`tree-row note-row ${note?.path === item.path ? "selected" : ""}`}
                              onClick={() => void requestOpen(item.path)}
                            >
                              {icon(item.kind === "csv" ? "table_chart" : item.kind === "txt" ? "description" : "article", item.kind)}
                              <span>{item.name}</span>
                              {note?.path === item.path && dirty && <span className="unsaved-dot" />}
                            </button>
                          ))}
                        </div>
                      );
                    })}
                  </div>
                );
              })}
              {visibleYears.length === 0 && (
                <p className="empty-tree">{searchResults ? "No notes match this search." : "No journal notes yet."}</p>
              )}
            </div>
          </nav>

          {workspace && workspace.supplementaryCsv.length > 0 && (
            <section className="sidebar-section other-csv">
              <div className="section-heading">Other CSV files</div>
              {workspace.supplementaryCsv.map((path) => (
                <button
                  key={path}
                  className="tree-row note-row"
                  onClick={() => void requestOpen(`${workspace.projectPath}\\${path}`)}
                >
                  {icon("table_chart", "csv")}
                  <span>{path}</span>
                </button>
              ))}
            </section>
          )}
          <div className="sidebar-footer">
            {workspace?.recoveryError && <span className="error-status">{workspace.recoveryError}</span>}
            <span>{workspace?.projectPath ?? "Loading journal folder…"}</span>
          </div>
        </aside>

        <main className="editor-pane">
          {note ? (
            <>
              <div className="note-header">
                <div className="note-heading">
                  <h1 title={note.path}>{note.path.split(/[\\/]/).slice(-3).join("\\")}</h1>
                  <button
                    className="icon-button quiet-icon"
                    title="Open containing folder in File Explorer"
                    aria-label="Open containing folder in File Explorer"
                    onClick={() => {
                      void invoke("open_containing_folder", { path: note.path })
                        .then(() => setStatus("Opened the containing folder in File Explorer."))
                        .catch((error: unknown) => setStatus(`Could not open the containing folder: ${errorText(error)}`));
                    }}
                  >
                    {icon("folder_open")}
                  </button>
                  <span className={`status-badge ${noteStatus.toLowerCase()}`}>
                    <span className="status-dot" /> {noteStatus}
                  </span>
                </div>
                <div className="note-actions">
                  {currentKind !== "csv" && (
                    <button className="secondary-button" onClick={() => void addEntry()} disabled={busy}>
                      {icon("schedule")} Add entry <kbd>Ctrl+Enter</kbd>
                    </button>
                  )}
                  <button className="primary-button" onClick={() => void save()} disabled={!dirty || busy || csvPending}>
                    {icon("save")} Save
                  </button>
                </div>
              </div>

              <div className="mode-row">
                <div className="segmented-control" role="tablist" aria-label="Editor mode">
                  <button
                    className={mode === "source" ? "active" : ""}
                    role="tab"
                    aria-selected={mode === "source"}
                    onClick={() => setMode("source")}
                  >
                    {icon("code")} Source
                  </button>
                  {currentKind === "csv" ? (
                    <button
                      className={mode === "table" ? "active" : ""}
                      role="tab"
                      aria-selected={mode === "table"}
                      onClick={() => setMode("table")}
                    >
                      {icon("table_chart")} Table
                    </button>
                  ) : canPreview && (
                    <button
                      className={mode === "preview" ? "active" : ""}
                      role="tab"
                      aria-selected={mode === "preview"}
                      onClick={() => setMode("preview")}
                    >
                      {icon("visibility")} Preview
                    </button>
                  )}
                </div>
                {mode === "source" && (
                  <label className="wrap-toggle">
                    <input
                      type="checkbox"
                      checked={wordWrap}
                      disabled={busy}
                      onChange={(event) => {
                        const next = event.target.checked;
                        setBusy(true);
                        void invoke("save_word_wrap", { wordWrap: next })
                          .then(() => {
                            setWordWrap(next);
                            setStatus("Word wrap preference saved.");
                          })
                          .catch((error: unknown) => setStatus(`Could not save Word wrap preference: ${errorText(error)}`))
                          .finally(() => setBusy(false));
                      }}
                    />
                    Word wrap
                  </label>
                )}
              </div>

              {mode === "source" && currentKind === "md" && (
                <div className="format-toolbar" aria-label="Markdown formatting">
                  <div className="format-actions">
                    {(["h1", "h2", "h3"] as const).map((heading) => (
                      <button key={heading} onClick={() => formatSelection(heading)} title={`Heading ${heading.slice(1)}`}>
                        {heading.toUpperCase()}
                      </button>
                    ))}
                    <span className="toolbar-divider" />
                    <button onClick={() => formatSelection("bold")} title="Bold (Ctrl+B)">{icon("format_bold")}</button>
                    <button onClick={() => formatSelection("italic")} title="Italic (Ctrl+I)">{icon("format_italic")}</button>
                    <button onClick={() => formatSelection("strike")} title="Strikethrough">{icon("format_strikethrough")}</button>
                    <button onClick={() => formatSelection("code")} title="Inline code">{icon("code")}</button>
                    <span className="toolbar-divider" />
                    <button onClick={() => formatSelection("bullet")} title="Bulleted list">{icon("format_list_bulleted")}</button>
                    <button onClick={() => formatSelection("numbered")} title="Numbered list">{icon("format_list_numbered")}</button>
                    <button onClick={() => formatSelection("task")} title="Checklist">{icon("checklist")}</button>
                    <span className="toolbar-divider" />
                    <button onClick={() => formatSelection("link")} title="Insert link (Ctrl+K)">{icon("link")}</button>
                  </div>
                </div>
              )}

              <section className={`editor-surface ${mode === "preview" ? "preview-surface" : mode === "table" ? "table-surface" : ""}`}>
                {mode === "preview" ? (
                  <article className="markdown-preview">
                    <ReactMarkdown
                      remarkPlugins={[remarkGfm]}
                      components={{
                        a: ({ node: _node, href, ...props }) => {
                          const openLink = (event: ReactMouseEvent<HTMLAnchorElement>) => {
                            event.preventDefault();
                            if (!href) {
                              setStatus("Could not open link: the link is empty or unsupported.");
                              return;
                            }
                            void invoke("open_web_link", { url: href })
                              .catch((error: unknown) => setStatus(`Could not open link: ${errorText(error)}`));
                          };
                          return (
                            <a
                              {...props}
                              href={href}
                              onClick={openLink}
                              onAuxClick={(event) => {
                                if (event.button === 1) openLink(event);
                              }}
                            />
                          );
                        },
                      }}
                    >
                      {note.contents}
                    </ReactMarkdown>
                  </article>
                ) : mode === "table" && currentKind === "csv" ? (
                  csvError ? (
                    <div className="csv-error-panel" role="alert">{csvError}</div>
                  ) : csvTable ? (
                    <div className="csv-table-editor">
                      <div className="csv-table-toolbar">
                        <div className="csv-table-filter">
                          {icon("filter_list")}
                          <input
                            type="search"
                            aria-label="Filter CSV rows"
                            placeholder="Filter rows…"
                            value={csvFilter}
                            onChange={(event) => setCsvFilter(event.target.value)}
                          />
                        </div>
                        <label className="csv-header-toggle">
                          <input
                            type="checkbox"
                            checked={csvHeader}
                            onChange={(event) => setCsvHeader(event.target.checked)}
                          />
                          First row is a header
                        </label>
                        <div className="csv-table-actions">
                          <button className="secondary-button compact" onClick={addCsvRow} disabled={csvPending || busy}>
                            {icon("add")} Add row
                          </button>
                          <button className="secondary-button compact" onClick={addCsvColumn} disabled={csvPending || busy}>
                            {icon("view_column")} Add column
                          </button>
                          <button
                            className="remove-project-button csv-delete-button"
                            onClick={removeSelectedCsv}
                            disabled={csvPending || busy || (selectedCsvRows.size === 0 && selectedCsvColumns.size === 0)}
                            title="Remove selected rows and columns"
                          >
                            {icon("delete")} {selectedCsvRows.size + selectedCsvColumns.size || "Remove"}
                          </button>
                        </div>
                      </div>
                      <div className="csv-grid-scroll">
                        <table className="csv-grid">
                          <colgroup>
                            <col style={{ width: 72 }} />
                            {Array.from({ length: csvTable.columnCount }, (_, column) => (
                              <col key={`csv-col-${column}`} style={{ width: csvColumnWidths[column] ?? 180 }} />
                            ))}
                          </colgroup>
                          <thead>
                            <tr>
                              <th className="csv-row-number">
                                <input
                                  type="checkbox"
                                  aria-label="Select visible CSV rows"
                                  checked={visibleCsvRows.length > 0 && visibleCsvRows.every((row) => selectedCsvRows.has(row))}
                                  disabled={csvPending || busy}
                                  onChange={(event) => setSelectedCsvRows((current) => {
                                    const next = new Set(current);
                                    if (event.target.checked) visibleCsvRows.forEach((row) => next.add(row));
                                    else visibleCsvRows.forEach((row) => next.delete(row));
                                    return next;
                                  })}
                                />
                                #
                              </th>
                              {Array.from({ length: csvTable.columnCount }, (_, column) => {
                                const heading = csvHeader && csvTable.rows.length > 0
                                  ? csvTable.rows[0][column] ?? ""
                                  : `Column ${column + 1}`;
                                const sorted = csvSort?.column === column;
                                return (
                                  <th
                                    key={`csv-column-${column}`}
                                    className={selectedCsvColumns.has(column) ? "selected-csv-column" : ""}
                                    style={{ width: csvColumnWidths[column] ?? 180 }}
                                  >
                                    <div className="csv-column-heading">
                                      <input
                                        type="checkbox"
                                        aria-label={`Select column ${heading || column + 1}`}
                                        checked={selectedCsvColumns.has(column)}
                                        onChange={() => toggleCsvColumn(column)}
                                        disabled={csvPending || busy}
                                      />
                                      {csvHeader && csvTable.rows.length > 0 ? (
                                        <input
                                          className="csv-heading-input"
                                          aria-label={`Header for column ${column + 1}`}
                                          value={heading}
                                          onChange={(event) => editCsvCell(0, column, event.target.value)}
                                          disabled={csvStructurePending || busy}
                                        />
                                      ) : <span style={{ color: CSV_COLUMN_COLORS[column % CSV_COLUMN_COLORS.length] }}>{heading}</span>}
                                      <button
                                        className={`csv-sort-button ${sorted ? "active" : ""}`}
                                        title={sorted ? `Sort ${csvSort.direction}` : `Sort ${heading}`}
                                        aria-label={`Sort ${heading}`}
                                        onClick={() => setCsvSortColumn(column)}
                                      >
                                        {icon(sorted ? (csvSort.direction === "ascending" ? "arrow_upward" : "arrow_downward") : "swap_vert")}
                                      </button>
                                    </div>
                                    <span
                                      className="csv-column-resizer"
                                      role="separator"
                                      aria-label={`Resize column ${column + 1}`}
                                      onMouseDown={(event) => startCsvColumnResize(event, column)}
                                    />
                                  </th>
                                );
                              })}
                            </tr>
                          </thead>
                          <tbody>
                            {visibleCsvRows.map((row) => (
                              <tr key={`csv-row-${row}`}>
                                <td className="csv-row-number">
                                  <input
                                    type="checkbox"
                                    aria-label={`Select CSV row ${row + 1}`}
                                    checked={selectedCsvRows.has(row)}
                                    onChange={() => toggleCsvRow(row)}
                                    disabled={csvPending || busy}
                                  />
                                  {row + 1}
                                </td>
                                {Array.from({ length: csvTable.columnCount }, (_, column) => (
                                  <td
                                    key={`csv-cell-${row}-${column}`}
                                    style={{ width: csvColumnWidths[column] ?? 180 }}
                                  >
                                    <input
                                      aria-label={`Row ${row + 1}, column ${column + 1}`}
                                      value={csvTable.rows[row]?.[column] ?? ""}
                                      style={{ color: CSV_COLUMN_COLORS[column % CSV_COLUMN_COLORS.length] }}
                                      onChange={(event) => editCsvCell(row, column, event.target.value)}
                                      onFocus={() => setCsvEditingRows(visibleCsvRows)}
                                      onBlur={() => setCsvEditingRows(null)}
                                      disabled={csvStructurePending || busy}
                                    />
                                  </td>
                                ))}
                              </tr>
                            ))}
                          </tbody>
                        </table>
                        {csvTable.rows.length === 0 && <p className="csv-empty-table">This CSV has no rows. Add a row to start editing.</p>}
                        {csvTable.rows.length > 0 && visibleCsvRows.length === 0 && <p className="csv-empty-table">No rows match this filter.</p>}
                      </div>
                    </div>
                  ) : <div className="csv-loading">Reading CSV…</div>
                ) : (
                  <div className="source-editor">
                    <div className="line-gutter" aria-hidden="true" style={{ transform: `translateY(-${lineScrollTop}px)` }}>
                      {note.contents.split("\n").map((_, index) => <span key={index}>{index + 1}</span>)}
                      {note.contents.endsWith("\n") && <span>{note.contents.split("\n").length}</span>}
                    </div>
                    <div className={`source-code-area ${wordWrap ? "wrapped" : "unwrapped"}`}>
                      <pre
                        className={`source-highlight ${wordWrap ? "wrapped" : "unwrapped"}`}
                        aria-hidden="true"
                        style={{ transform: `translate(${-sourceScrollLeft}px, ${-lineScrollTop}px)` }}
                        dangerouslySetInnerHTML={{ __html: highlightedSource }}
                      />
                      <textarea
                        ref={editorRef}
                        aria-label={`${formatName(currentKind)} source editor`}
                        spellCheck={currentKind !== "csv"}
                        value={note.contents}
                        wrap={wordWrap ? "soft" : "off"}
                        disabled={busy}
                        onChange={(event) => {
                          if (currentKind === "csv") csvSourceRef.current = event.target.value;
                          const contents = event.target.value;
                          setNote((current) => current?.path === note.path ? { ...current, contents } : current);
                        }}
                        onKeyDown={onEditorKeyDown}
                        onScroll={(event) => {
                          setLineScrollTop(event.currentTarget.scrollTop);
                          setSourceScrollLeft(event.currentTarget.scrollLeft);
                        }}
                      />
                    </div>
                  </div>
                )}
              </section>

              <footer className="status-strip">
                <span className={status.startsWith("Could not") || status.includes("blocked") ? "error-status" : ""}>{status}</span>
                <span>{note.conflict ? "External file conflict — saving is blocked" : note.recovered ? "Recovery data: settings\\recovery" : `${formatName(currentKind)} · ${note.contents.split("\n").length} lines`}</span>
              </footer>
            </>
          ) : (
            <div className="startup-state">
              {icon("edit_note")}
              <h1>Notes Journal</h1>
              <p>{status}</p>
              <button className="secondary-button" onClick={() => void createToday("md")}>Open today's note</button>
            </div>
          )}
        </main>
      </div>

      {busy && <div className="busy-indicator" role="status">Working…</div>}
      {confirmation === "csv-removal" && (
        <ConfirmDialog
          title="Remove selected CSV data?"
          message="The selected rows and columns will be removed from the unsaved table buffer."
          details="The file on disk will not change until you choose Save. A CSV must retain at least one column."
          confirmLabel="Remove selection"
          destructive
          onCancel={() => setConfirmation(null)}
          onConfirm={() => void confirmPendingAction()}
        />
      )}
      {confirmation === "note-discard" && (
        <ConfirmDialog
          title="Discard note changes?"
          message="The note will be reloaded from its saved file and the matching recovery draft will be removed."
          details="This cannot be undone. If the file changed outside Notes Journal, its current on-disk contents will be loaded."
          confirmLabel="Discard changes"
          destructive
          onCancel={() => setConfirmation(null)}
          onConfirm={() => void confirmPendingAction()}
        />
      )}
      {exitConfirmation}
    </div>
  );
}

export default App;
