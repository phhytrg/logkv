# Milestone 5: Concurrency & Background Compaction

## Goal
Make the KV store safe to share across threads (`Clone + Send + Sync`) and move compaction onto a dedicated background thread so foreground reads stay responsive.

## Concurrency Architecture

```text
  Reader Threads ──┐
                   ├──► Arc<RwLock<KeyDir>>
  Writer Threads ──┤
                   ├──► Arc<Mutex<WriterState>>  (serializes appends + rotation)
  Compactor Thread ┘
                   └──► crossbeam_channel::Receiver<CompactCmd>