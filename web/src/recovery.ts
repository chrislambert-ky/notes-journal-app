export type RecoveryNote = {
  path: string;
  contents: string;
  savedContents: string;
  recoveryPath: string | null;
  conflict: boolean;
};

export type CheckpointResult = {
  recoveryPath: string | null;
  conflict: boolean;
};

export type CheckpointState = {
  contents: string;
  pending: Promise<void> | null;
};

export async function checkpointNote(
  state: CheckpointState,
  read: () => RecoveryNote | null,
  write: (note: RecoveryNote, previousContents: string | null) => Promise<CheckpointResult>,
  apply: (note: RecoveryNote, result: CheckpointResult) => void,
): Promise<void> {
  for (;;) {
    if (state.pending) {
      await state.pending;
      continue;
    }
    const note = read();
    if (!note) return;
    const clean = note.contents === note.savedContents && !note.conflict;
    if ((clean && !note.recoveryPath) || (!clean && note.contents === state.contents)) return;

    const operation = (async () => {
      const result = await write(note, note.recoveryPath ? state.contents : null);
      state.contents = note.contents;
      apply(note, result);
    })();
    state.pending = operation;
    try {
      await operation;
    } finally {
      if (state.pending === operation) state.pending = null;
    }
  }
}
