use protocol::{Command, Get, Opcode, Ping, Set};

fn opc(opc: Opcode) -> u8 {
    opc as u8
}

#[test]
fn test_encode_ping() {
    let cmd = Command::Ping(Ping);

    assert_eq!(cmd.encode().unwrap(), vec![0, 0, 0, 0, opc(Opcode::Ping)]);
}

#[test]
fn test_encode_set() {
    let cmd = Command::Set(Set {
        key: b"name".to_vec(),
        value: b"knl".to_vec(),
    });

    assert_eq!(
        cmd.encode().unwrap(),
        vec![
            0, 0, 0, 15,   // Payload size
            0x02, // Opcode
            0, 0, 0, 4, // Key length
            b'n', b'a', b'm', b'e', // Key
            0, 0, 0, 3, // Value length
            b'k', b'n', b'l', // Value
        ]
    );
}

#[test]
fn test_encode_get() {
    let cmd = Command::Get(Get {
        key: b"name".to_vec(),
    });

    assert_eq!(
        cmd.encode().unwrap(),
        vec![
            0,
            0,
            0,
            8,
            opc(Opcode::Get),
            0,
            0,
            0,
            4,
            b'n',
            b'a',
            b'm',
            b'e'
        ]
    );
}

#[test]
fn reject_oversized_arguments_and_payloads() {
    const MAX_ARG: usize = 64 * 1024 * 1024;
    let get = Command::Get(Get {
        key: vec![0; MAX_ARG + 1],
    });
    assert!(get.encode().is_err());
    drop(get);

    // The two length prefixes also count toward the 128 MiB limit.
    let set = Command::Set(Set {
        key: vec![0; MAX_ARG],
        value: vec![0; MAX_ARG - 7],
    });
    assert!(set.encode().is_err());
}
