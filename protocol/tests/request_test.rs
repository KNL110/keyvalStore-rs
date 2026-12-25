use protocol::{Command, Ping, Set, read_request};

#[test]
fn test_consecutive_requests() {
    let set = Command::Set(Set {
        key: b"name".to_vec(),
        value: b"knl".to_vec(),
    });

    let ping = Command::Ping(Ping);

    let mut data = set.encode();
    data.extend_from_slice(&ping.encode());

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

    assert!(matches!(
        read_request(&mut reader),
        Ok(None)
    ));
}

#[test]
fn test_incomplete_header() {
    let mut reader: &[u8] = &[0, 0];

    assert_eq!(
        read_request(&mut reader).unwrap_err().kind(),
        std::io::ErrorKind::UnexpectedEof
    );
}