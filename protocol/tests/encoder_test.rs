use protocol::{Command, Get, Opcode, Ping, Set};

fn opc(opc: Opcode) -> u8 {
    opc as u8
}

#[test]
fn test_encode_ping() {
    let cmd = Command::Ping(Ping);

    assert_eq!(cmd.encode(), vec![opc(Opcode::Ping)]);
}

#[test]
fn test_encode_set() {
    let cmd = Command::Set(Set {
        key: b"name".to_vec(),
        value: b"John".to_vec(),
    });
    assert_eq!(
        cmd.encode(),
        vec![
            opc(Opcode::Set),
            0,
            0,
            0,
            4,
            b'n',
            b'a',
            b'm',
            b'e',
            0,
            0,
            0,
            4,
            b'J',
            b'o',
            b'h',
            b'n'
        ]
    );
}

#[test]
fn test_encode_get() {
    let cmd = Command::Get(Get {
        key: b"name".to_vec(),
    });

    assert_eq!(
        cmd.encode(),
        vec![opc(Opcode::Get), 0, 0, 0, 4, b'n', b'a', b'm', b'e']
    );
}
