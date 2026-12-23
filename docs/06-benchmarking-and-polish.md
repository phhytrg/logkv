# Milestone 6: Benchmarking & Polish

## Goal

Measure real throughput and latency with `criterion`, understand your store's durability vs. speed trade-offs, and polish the developer experience.

## Step-by-Step Tasks

1. **Create `benches/kv_bench.rs`**
   Add these four core benchmarks using `criterion`:
   - `seq_writes_no_sync` — sequential inserts with `SyncPolicy::Never`
   - `seq_writes_always_sync` — sequential inserts with `SyncPolicy::Always` (shows `fsync` cost)
   - `random_reads` — random `get()` calls across a pre-populated dataset
   - `recovery_replay` — time to reopen a populated store with 10,000–100,000 keys

   Example skeleton:

   ```rust
   use criterion::{criterion_group, criterion_main, Criterion, BatchSize};
   use tempfile::tempdir;

   fn bench_seq_writes(c: &mut Criterion) {
       c.bench_function("seq_write_no_sync", |b| {
           b.iter_batched(
               || tempdir().unwrap(),
               |dir| {
                   // Open store and write 1,000 entries
                   let _ = dir;
               },
               BatchSize::SmallInput,
           );
       });
   }

   criterion_group!(benches, bench_seq_writes);
   criterion_main!(benches);
   ```

2. **Run and record baselines**

   ```bash
   cargo bench
   ```

   Document your numbers in the top-level `README.md` (CPU, SSD/NVMe, payload size, ops/sec, p50/p99 latency).

3. **Optional polish**
   - Add a small CLI binary (`src/main.rs`) supporting `set`, `get`, `rm`, and `compact` against a directory path.
   - Run `cargo clippy --all-targets` and `cargo fmt --check`.
   - Write doc comments (`///`) for public structs/methods and verify with `cargo test --doc`.

## Questions to Answer From Your Benchmarks

- How many times slower is `SyncPolicy::Always` vs. `SyncPolicy::Never` on your hardware?
- How much does `EveryN(100)` recover of the un-synced throughput?
- How does startup recovery time scale linearly with total log size (and how much faster would hint files make it)?

## Verification Checklist

- [ ] `cargo bench` produces HTML reports under `target/criterion/`.
- [ ] Baseline metrics are recorded in `README.md`.
- [ ] `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` all pass cleanly.
