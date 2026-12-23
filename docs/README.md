# Mini Log-Structured KV Store — Milestone Guides

Welcome to the step-by-step documentation for building a Bitcask-style embedded key-value store in Rust.

## Roadmap

1. [Milestone 1: Binary Log Format & In-Memory Store](./01-binary-log-format.md)
2. [Milestone 2: Durability & Checksums](./02-durability-and-checksums.md)
3. [Milestone 3: Crash Recovery & Startup Replay](./03-crash-recovery-and-replay.md)
4. [Milestone 4: Log Segmentation & Compaction](./04-segmentation-and-compaction.md)
5. [Milestone 5: Concurrency & Background Compaction](./05-concurrency-and-background-compaction.md)
6. [Milestone 6: Benchmarking & Polish](./06-benchmarking-and-polish.md)

## Recommended Crates

```toml
[dependencies]
bytes = "1"
crc32fast = "1"
thiserror = "1"
crossbeam-channel = "0.5"

[dev-dependencies]
tempfile = "3"
criterion = { version = "0.5", features = ["html_reports"] }