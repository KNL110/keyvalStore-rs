use protocol::{Command, Get, Opcode, Ping, Set};

fn opc(opc: Opcode) -> u8 {
    opc as u8
}

#[test]
fn test_encode_ping() {
    let cmd = Command::Ping(Ping);

    assert_eq!(
        cmd.encode(), 
        vec![
            0,0,0,0,
            opc(Opcode::Ping)
        ]
    );
}

#[test]
fn test_encode_set() {
    let cmd = Command::Set(Set {
        key: b"name".to_vec(),
        value: b"knl".to_vec(),
    });

    assert_eq!(
        cmd.encode(),
        vec![
            0, 0, 0, 15,             // Payload size
            0x02,                    // Opcode
            0, 0, 0, 4,              // Key length
            b'n', b'a', b'm', b'e',  // Key
            0, 0, 0, 3,              // Value length
            b'k', b'n', b'l',        // Value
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
        vec![
            0,0,0,8,opc(Opcode::Get), 
            0, 0, 0, 4, 
            b'n', b'a', b'm', b'e'
        ]
    );
}
