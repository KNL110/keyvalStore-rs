# redis-rs

redis-rs is a Redis-inspired in-memory key-value store written in Rust.
Its interactive client communicates with the server over TCP using a custom
binary protocol.

## Wire protocol

Each request and response starts with a 5-byte header followed by a payload.

```text
|<---- 5-byte header ---->|
| Payload size | Code     | Payload |
| 4 bytes      | 1 byte   | N bytes |
```

The first 4 bytes encode the payload size `N` in big-endian order. The payload
limit is 128 MiB in either direction.

| Request opcode | Payload |
| --- | --- |
| `01` PING | Empty |
| `02` SET | Key followed by value |
| `03` GET | Key |

Each key and value has a 4-byte big-endian length followed by up to 64 MiB of
raw bytes. Both length prefixes count toward the SET payload limit.

| Response code | Payload |
| --- | --- |
| `80` OK | Empty |
| `81` PONG | Empty |
| `82` Value | Raw bytes, possibly empty |
| `83` Nil | Empty (missing key) |
| `84` Error | UTF-8 message |

Redis uses [RESP](https://redis.io/docs/latest/develop/reference/protocol-spec/), which
encodes the command name and arguments as an array of bulk strings.

| Protocol | `PING` request | Reply |
| --- | --- | --- |
| redis-rs | `00 00 00 00 01` (hex) | `00 00 00 00 81` (hex) |
| Redis (RESP) | `*1\r\n$4\r\nPING\r\n` | `+PONG\r\n` |
