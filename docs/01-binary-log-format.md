# Milestone 1: Binary Log Format & In-Memory Store

## Goal

Define the on-disk binary record layout and build a working `get` / `set` / `remove` API backed by a single append-only log file and an in-memory hash index.

## On-Disk Record Layout

Every mutation is appended sequentially to the active log file using fixed little-endian header fields followed by variable-length key and value payloads:

| Field       | Size      | Type   | Description                                                                          |
| :---------- | :-------- | :----- | :----------------------------------------------------------------------------------- |
| `crc32`     | 4 bytes   | `u32`  | Checksum (computed over all fields after `crc32`; placeholder in M1, enforced in M2) |
| `timestamp` | 8 bytes   | `u64`  | Unix epoch timestamp in nanoseconds                                                  |
| `key_len`   | 4 bytes   | `u32`  | Byte length of `key`                                                                 |
| `val_len`   | 4 bytes   | `u32`  | Byte length of `value` (`0` for tombstones)                                          |
| `tombstone` | 1 byte    | `u8`   | `0` = live entry, `1` = deleted entry                                                |
| `key`       | `key_len` | `[u8]` | Raw key bytes                                                                        |
| `value`     | `val_len` | `[u8]` | Raw value bytes                                                                      |

Total header size: **21 bytes**.

## Core Data Structures

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct LogPointer {
    pub file_id: u64,
    pub offset: u64,
    pub value_offset: u64,
    pub value_len: u32,
}

pub type KeyDir = HashMap<Vec<u8>, LogPointer>;
```
