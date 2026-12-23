/*
crc32	4 bytes	u32	Checksum (computed over all fields after crc32; placeholder in M1, enforced in M2)
timestamp	8 bytes	u64	Unix epoch timestamp in nanoseconds
key_len	4 bytes	u32	Byte length of key
val_len	4 bytes	u32	Byte length of value (0 for tombstones)
tombstone	1 byte	u8	0 = live entry, 1 = deleted entry
key	key_len	[u8]	Raw key bytes
value	val_len	[u8]	Raw value bytes
 */
pub struct RecordHeader {
    crc32: u32,
    timestamp: u64,
    key_len: u32,
    val_len: u32,
    tombstone: u8,
}

pub struct Record {
    header: RecordHeader,
    key: Vec<u8>,
    value: Vec<u8>,
}
