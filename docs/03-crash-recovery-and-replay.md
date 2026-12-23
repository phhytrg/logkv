# Milestone 3: Crash Recovery & Startup Replay

## Goal

Rebuild the in-memory `KeyDir` reliably when reopening the database directory after either a clean shutdown or a mid-write crash.

## Recovery Algorithm

When calling `KvStore::open(dir, options)`:

1. Create `dir` if it does not exist.
2. Discover all segment files matching `*.log`, parse their numeric IDs, and sort them in ascending order (oldest -> newest).
3. For each segment file from oldest to newest:
   - Start at `offset = 0`.
   - Loop:
     - Attempt to decode the next record.
     - On `Ok(Some(record))`:
       - If `record.tombstone`, remove `record.key` from `KeyDir`.
       - Else, insert `LogPointer { file_id, offset, value_offset, value_len }` into `KeyDir`.
       - Advance `offset += record_byte_len`.
     - On `Ok(None)` (clean EOF at record boundary):
       - Stop scanning this file.
     - On `Err(KvError::UnexpectedEof)` or `Err(KvError::CorruptRecord)` **at the tail of the latest segment**:
       - Assume a torn write from a crash mid-append.
       - Truncate the active segment file back to the last valid `offset` using `file.set_len(offset)?` and `file.sync_all()?`.
       - Log a warning and finish recovery.
     - On corruption in the **middle** of a historical segment:
       - Surface the error loudly instead of silently discarding subsequent committed data.
4. Set the newest segment as the active writer (or create `00001.log` if the directory is empty).

## Handling Torn Writes vs. Mid-File Corruption

A simple heuristic for distinguishing the two:

- If an error occurs on the **newest** segment file, inspect whether it is safe to truncate back to the last valid offset.
- In production systems, you may expose a `RecoveryMode::Strict` (fail on any corruption) vs. `RecoveryMode::TruncateTail` (recover up to last valid record).

## Verification Checklist

- [ ] Reopening after a sequence of `set`, overwrite, and `remove` calls restores the exact same key-value state.
- [ ] Tombstones written in earlier sessions stay deleted after reopen.
- [ ] Appending random garbage bytes (or half a record) to the end of the active log simulates a crash; reopening truncates the partial tail and preserves all earlier committed records.
- [ ] Subsequent writes after recovery succeed and remain readable after another reopen.
