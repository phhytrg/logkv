# Mini Log-Structured KV Store

A lightweight, embedded key-value database written in Rust, inspired by **Bitcask** and **RocksDB**. Built as a hands-on project to explore database storage internals, append-only Write-Ahead Logs (WAL), crash recovery, and background compaction.

---

## Features

- **Append-Only Write-Ahead Log (WAL):** Sequential disk writes with deterministic little-endian binary encoding.
- **In-Memory Index:** Fast $O(1)$ lookups mapping live keys to their exact on-disk `(file_id, value_offset, value_len)` locations.
- **Data Integrity:** Per-record `CRC32` checksums to detect silent corruption and torn writes.
- **Configurable Durability:** Optional `fsync` control per write or batch via `sync_data()`.
- **Crash Recovery:** Automatic startup log replay with safe truncation of partial/corrupt tail records.
- **Log Segmentation & Compaction:** Automatic segment rotation and background compaction to reclaim disk space from overwritten keys and tombstones.
- **Benchmarks:** Performance testing suite powered by `criterion`.

---

## Architecture & On-Disk Format

Every write (`set` or `remove`) is appended sequentially to the active segment file (e.g., `00001.log`).

### Binary Record Layout

```text
+---------------+---------------+---------------+---------------+---------------+---------+-----------+
|  CRC32 (u32)  | Timestamp(u64)| Key Len (u32) | Val Len (u32) | Tombstone(u8) |   Key   |   Value   |
|    4 bytes    |    8 bytes    |    4 bytes    |    4 bytes    |    1 byte     |  var B  |   var B   |
+---------------+---------------+---------------+---------------+---------------+---------+-----------+
```

- **CRC32:** Checksum computed over the header (excluding CRC itself) and payload.
- **Tombstone:** `0` for a live entry, `1` for a deleted key.
- **Hint Files (Optional):** Compacted segments may be accompanied by lightweight index snapshots to speed up startup recovery.

---

## Project Milestones

- [ ] **Milestone 1:** Binary Log Format & In-Memory Store (`get` / `set` / `remove`)
- [ ] **Milestone 2:** Durability & Checksums (`crc32fast`, `fsync`, custom errors)
- [ ] **Milestone 3:** Crash Recovery & Startup Replay (handling truncated tails)
- [ ] **Milestone 4:** Log Segmentation & Compaction (reclaiming stale bytes)
- [ ] **Milestone 5:** Concurrency & Background Compaction (thread-safe reads/writes)
- [ ] **Milestone 6:** Benchmarking & Polish (`criterion` suite & optional CLI)

---

## Tech Stack

- **Language:** Rust
- **Serialization:** `bytes` (little-endian encoding)
- **Checksums:** `crc32fast`
- **Error Handling:** `thiserror`
- **Testing:** `tempfile`
- **Benchmarking:** `criterion`

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)

### Build & Test

```bash
# Clone the repository
git clone https://github.com/your-username/mini-lsm-kv.git
cd mini-lsm-kv

# Build the project
cargo build

# Run the test suite
cargo test
```

### Example Usage

```rust
use mini_kv::{KvStore, WriteOptions};

fn main() -> mini_kv::Result<()> {
    let mut store = KvStore::open("./data")?;

    // Write a key-value pair
    store.set("hello".to_string(), "world".to_string())?;

    // Read a value
    if let Some(val) = store.get("hello")? {
        println!("hello => {}", val);
    }

    // Delete a key (appends a tombstone)
    store.remove("hello".to_string())?;

    Ok(())
}
```

### Benchmarks

Run the `criterion` benchmark suite to measure sequential write throughput, random read latency, and `fsync` overhead:

```bash
cargo bench
```

---

## Why This Project Matters

Understanding storage engine internals—how data hits disk, how checksums catch torn writes, and how compaction trades CPU/IO for space—makes debugging real-world systems like **Postgres**, **Kafka**, and **Redis** much more intuitive.

## License

MIT