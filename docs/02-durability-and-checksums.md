# Milestone 2: Durability & Checksums

## Goal
Protect stored data against torn writes, silent bit flips, and unexpected power loss by adding CRC32 verification, configurable `fsync` durability, and clean typed errors.

## Step-by-Step Tasks

1. **Define custom errors (`src/error.rs`)**
   Use `thiserror` to surface clear, actionable failure modes:
   ```rust
   use thiserror::Error;

   #[derive(Debug, Error)]
   pub enum KvError {
       #[error("I/O error: {0}")]
       Io(#[from] std::io::Error),
       #[error("corrupt record: expected crc {expected:#010x}, got {actual:#010x}")]
       CorruptRecord { expected: u32, actual: u32 },
       #[error("unexpected EOF at offset {offset}")]
       UnexpectedEof { offset: u64 },
       #[error("invalid tombstone flag: {0}")]
       InvalidTombstone(u8),
   }

   pub type Result<T> = std::result::Result<T, KvError>;
   ```

2. **Compute CRC32 on write**
   Using `crc32fast::Hasher`, hash every byte *after* the 4-byte `crc32` field (`timestamp`, `key_len`, `val_len`, `tombstone`, `key`, `value`):
   ```rust
   let mut hasher = crc32fast::Hasher::new();
   hasher.update(&buf[4..]);
   let crc = hasher.finalize();
   buf[..4].copy_from_slice(&crc.to_le_bytes());
   ```

3. **Verify CRC32 on read**
   On both `get()` (when reading the full record) and sequential replay:
   - Read the 4-byte expected CRC.
   - Read the remaining header + payload.
   - Recompute CRC32 and return `Err(KvError::CorruptRecord { expected, actual })` on mismatch.

4. **Add configurable `fsync` durability**
   ```rust
   #[derive(Debug, Clone, Copy)]
   pub enum SyncPolicy {
       /// OS decides when to flush (fastest, least durable).
       Never,
       /// Call sync_data() on every write (safest, slowest).
       Always,
       /// Call sync_data() after every N writes.
       EveryN(usize),
   }
   ```
   Call `file.sync_data()` (faster than `sync_all()` because it skips non-essential inode metadata when file size doesn't need extra barrier updates, though `sync_all()` is safe when extending files on some filesystems).

## Pitfalls to Watch Out For
- For `get()` to verify CRC32, you must read the full record (header + key + value), not just the value slice. Keep a fast path option if you later want to benchmark headerless value reads vs. full checksummed reads.
- Distinguish cleanly between `io::ErrorKind::UnexpectedEof` at a *record boundary* (normal end of file) vs. *mid-record* (truncated/torn write).

## Verification Checklist
- [ ] Flipping a single byte in the key, value, or header triggers `KvError::CorruptRecord`.
- [ ] `SyncPolicy::Always`, `EveryN(n)`, and `Never` all behave correctly.
- [ ] Errors propagate cleanly without `unwrap()` or panics on malformed disk data.