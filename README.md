# redis-rs

redis-rs is a Redis-inspired in-memory key-value store written in Rust.
Its interactive client communicates with the server over TCP using a custom
binary protocol.

## Wire protocol

Each request starts with a 5-byte header followed by a payload.

```text
|<---- 5-byte header ---->|
| Payload size | Opcode   | Payload |
| 4 bytes      | 1 byte   | N bytes |
```

The first 4 bytes encode the payload size `N` in big-endian order. The opcode
identifies the command. The server then reads exactly `N` bytes of payload.

Redis uses [RESP](https://redis.io/docs/latest/develop/reference/protocol-spec/), which
encodes the command name and arguments as an array of bulk strings.

| Protocol | `PING` request | Reply |
| --- | --- | --- |
| redis-rs | `00 00 00 00 01` (hex) | `PONG` |
| Redis (RESP) | `*1\r\n$4\r\nPING\r\n` | `+PONG\r\n` |
