# Milestone 4: Log Segmentation & Compaction

## Goal
Prevent unbounded disk growth from overwrites and tombstones by splitting the log into fixed-size immutable segments and compacting stale data.

## Step-by-Step Tasks

1. **Log segmentation (rotation)**
   - Add a `max_segment_size: u64` option (e.g., `16 * 1024 * 1024` for 16 MB; use smaller values like `4 KB` in unit tests).
   - Before each append, if `active_offset + encoded_len > max_segment_size`:
     - Sync and close/archive the current active segment into a map of immutable readers `HashMap<u64, File>`.
     - Increment `active_file_id` and create the next segment file (e.g., `00002.log`).
     - Reset `active_offset = 0`.

2. **Compaction pass (`compact()`)**
   Compaction only touches **immutable** (non-active) segments:
   - Allocate a new compacted segment ID (or temporary file e.g., `compact-<id>.log.tmp`).
   - Iterate through every entry in `KeyDir` (or scan old segments sequentially and check whether each entry matches the current `LogPointer` in `KeyDir`).
     - Scanning old segments sequentially avoids random reads and preserves locality!
     - Only copy a record if `key_dir.get(&key)` points to this exact `(file_id, offset)`.
     - Skip all tombstones (once all older segments containing the key are included in the compaction window).
   - Sync the new compacted file (`sync_all()`).
   - Atomically rename the temporary file to its final segment name (e.g., `00003.log`).
   - Update `KeyDir` pointers for all relocated keys to point to the new segment.
   - Delete the old compacted segment files (`std::fs::remove_file`).

3. **Safe tombstone removal**
   Never drop a tombstone during compaction if an *older* uncompacted segment still contains a live value for that key — otherwise, after a restart, the old live value would resurrect!
   - Either compact all immutable segments together up to a watermark, or keep tombstones until no older segment remains.

4. **Optional stretch: Hint files**
   Alongside each compacted segment `00003.log`, write a compact `00003.hint` file containing `(key_len, val_offset, val_len, timestamp, key)`. On startup replay, load the hint file directly instead of scanning full value payloads.

## Verification Checklist
- [ ] Writing enough data crosses `max_segment_size` and rolls over to `00002.log`, `00003.log`, etc.
- [ ] Overwriting the same key 10,000 times and calling `compact()` reduces total directory size dramatically.
- [ ] Deleted keys stay deleted after compaction and reopen (no resurrection bug).
- [ ] All live keys remain readable with identical values before and after compaction.