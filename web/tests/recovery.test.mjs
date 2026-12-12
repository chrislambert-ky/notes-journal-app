import assert from "node:assert/strict";
import test from "node:test";
import { checkpointNote } from "../src/recovery.ts";

test("checkpoints newer edits made while a write is in flight", async () => {
  const state = { contents: "saved", pending: null };
  let note = { path: "note.md", savedContents: "saved", contents: "first", recoveryPath: null, conflict: false };
  const writes = [];
  let finishFirst;
  const firstWrite = new Promise((resolve) => { finishFirst = resolve; });
  const write = async (snapshot, previous) => {
    writes.push([snapshot.contents, previous]);
    if (writes.length === 1) await firstWrite;
    return { recoveryPath: "draft.json", conflict: false };
  };
  const apply = (snapshot, result) => {
    if (note?.path === snapshot.path) note = { ...note, ...result };
  };

  const flushing = checkpointNote(state, () => note, write, apply);
  note = { ...note, contents: "newer" };
  const secondFlush = checkpointNote(state, () => note, write, apply);
  finishFirst();
  await Promise.all([flushing, secondFlush]);

  assert.equal(note.contents, "newer");
  assert.deepEqual(writes, [["first", null], ["newer", "first"]]);
  assert.equal(state.contents, "newer");
});

test("removes a draft when edits are undone to saved contents", async () => {
  const state = { contents: "old edit", pending: null };
  let note = { path: "note.md", savedContents: "saved", contents: "saved", recoveryPath: "draft.json", conflict: false };
  const calls = [];
  await checkpointNote(
    state,
    () => note,
    async (snapshot, previous) => {
      calls.push([snapshot.contents, previous]);
      return { recoveryPath: null, conflict: false };
    },
    (_snapshot, result) => { note = { ...note, ...result }; },
  );
  assert.deepEqual(calls, [["saved", "old edit"]]);
  assert.equal(note.recoveryPath, null);
});

test("a failed checkpoint rejects and can be retried", async () => {
  const state = { contents: "saved", pending: null };
  let note = { path: "note.md", savedContents: "saved", contents: "edit", recoveryPath: null, conflict: false };
  await assert.rejects(
    checkpointNote(state, () => note, async () => { throw new Error("disk full"); }, () => {}),
    /disk full/,
  );
  assert.equal(state.pending, null);
  assert.equal(state.contents, "saved");
  await checkpointNote(
    state,
    () => note,
    async () => ({ recoveryPath: "draft.json", conflict: false }),
    (_snapshot, result) => { note = { ...note, ...result }; },
  );
  assert.equal(note.recoveryPath, "draft.json");
  assert.equal(state.contents, "edit");
});

test("keeps a reverted draft when the original file changed externally", async () => {
  const state = { contents: "edit", pending: null };
  let note = { path: "note.md", savedContents: "saved", contents: "saved", recoveryPath: "draft.json", conflict: false };
  let writes = 0;
  await checkpointNote(
    state,
    () => note,
    async () => {
      writes += 1;
      return { recoveryPath: "draft.json", conflict: true };
    },
    (_snapshot, result) => { note = { ...note, ...result }; },
  );
  assert.equal(writes, 1);
  assert.equal(note.conflict, true);
  assert.equal(note.recoveryPath, "draft.json");
});
