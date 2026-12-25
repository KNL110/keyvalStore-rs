use protocol::{Header, Opcode};

#[test]
fn test_header_encode() {
    let header = Header {
        payload_size: 15,
        opcode: Opcode::Set,
    };

    assert_eq!(
        header.encode(),
        [0, 0, 0, 15, 0x02]
    );
}

#[test]
fn test_header_decode() {
    let data = [0, 0, 0, 15, 0x02];
    let mut reader = data.as_slice();

    let header = Header::decode(&mut reader).unwrap().unwrap();

    assert_eq!(header.payload_size, 15);
    assert!(matches!(header.opcode, Opcode::Set));
}