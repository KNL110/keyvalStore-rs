use protocol::{Command, Ping, Set, read_request};

#[test]
fn test_consecutive_requests() {
    let set = Command::Set(Set {
        key: b"name".to_vec(),
        value: b"knl".to_vec(),
    });

    let ping = Command::Ping(Ping);

    let mut data = set.encode().unwrap();
    data.extend_from_slice(&ping.encode().unwrap());

    let mut reader = data.as_slice();

    let first = read_request(&mut reader).unwrap().unwrap();
    let second = read_request(&mut reader).unwrap().unwrap();

    match first {
        Command::Set(cmd) => {
            assert_eq!(cmd.key, b"name");
            assert_eq!(cmd.value, b"knl");
        }
        _ => panic!("Expected SET"),
    }

    assert!(matches!(second, Command::Ping(_)));

    // Verify that no more requests remain
    assert!(matches!(read_request(&mut reader), Ok(None)));

    assert!(reader.is_empty());
}
#[test]
fn test_clean_eof() {
    let mut reader: &[u8] = &[];

    assert!(matches!(read_request(&mut reader), Ok(None)));
}

#[test]
fn test_incomplete_header() {
    let mut reader: &[u8] = &[0, 0];

    assert_eq!(
        read_request(&mut reader).unwrap_err().kind(),
        std::io::ErrorKind::UnexpectedEof
    );
}

#[test]
fn reject_invalid_argument_lengths() {
    use protocol::Opcode;
    use std::io::ErrorKind;

    // A valid length prefix must still fit in the remaining payload.
    let truncated = [4, 0, 0, 0];
    assert_eq!(
        Command::decode(Opcode::Get, &truncated).unwrap_err().kind(),
        ErrorKind::UnexpectedEof
    );

    let oversized = [4, 0, 0, 1];
    assert_eq!(
        Command::decode(Opcode::Get, &oversized).unwrap_err().kind(),
        ErrorKind::InvalidData
    );

    let truncated_value = [0, 0, 0, 0, 0, 0, 0, 2, 1];
    assert_eq!(
        Command::decode(Opcode::Set, &truncated_value)
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
}

#[test]
fn reject_impossible_request_sizes_before_read() {
    for header in [
        [0, 0, 0, 1, 0x01], // PING with payload
        [8, 0, 0, 1, 0x02], // SET above 128 MiB
        [4, 0, 0, 5, 0x03], // GET above 64 MiB plus length
    ] {
        assert_eq!(
            read_request(&mut header.as_slice()).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
    }
}
