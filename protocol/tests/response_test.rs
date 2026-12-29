use protocol::{Response, ResponseCode, read_response};
use std::io::{self, ErrorKind, Read};

#[test]
fn round_trip_responses() {
    for (response, code) in [
        (Response::Ok, 0x80),
        (Response::Pong, 0x81),
        (Response::Value((0..=255).collect()), 0x82),
        (Response::Value(Vec::new()), 0x82),
        (Response::Nil, 0x83),
        (Response::Error("clé inconnue".into()), 0x84),
    ] {
        let frame = response.encode().unwrap();
        assert_eq!(frame[4], code);
        let decoded = Response::decode(ResponseCode::try_from(code).unwrap(), &frame[5..]).unwrap();
        assert_eq!(decoded, response);
        assert_eq!(
            read_response(&mut frame.as_slice()).unwrap(),
            Some(response)
        );
    }
}

#[test]
fn value_payload_is_unmodified() {
    let frame = Response::Value(vec![0, 0xff, 0x80]).encode().unwrap();
    assert_eq!(frame, [0, 0, 0, 3, 0x82, 0, 0xff, 0x80]);
}

#[test]
fn consecutive_responses_distinguish_empty_value_and_nil() {
    let mut data = Response::Value(Vec::new()).encode().unwrap();
    data.extend(Response::Nil.encode().unwrap());
    let mut reader = data.as_slice();
    assert_eq!(
        read_response(&mut reader).unwrap(),
        Some(Response::Value(Vec::new()))
    );
    assert_eq!(read_response(&mut reader).unwrap(), Some(Response::Nil));
    assert_eq!(read_response(&mut reader).unwrap(), None);
}

#[test]
fn invalid_response_code() {
    assert!(ResponseCode::try_from(0xff).is_err());
    let mut reader = &[0, 0, 0, 0, 0xff][..];
    assert_eq!(
        read_response(&mut reader).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn invalid_utf8_error() {
    assert!(Response::decode(ResponseCode::Error, &[0xff]).is_err());
    let mut reader = &[0, 0, 0, 1, 0x84, 0xff][..];
    assert_eq!(
        read_response(&mut reader).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn unexpected_payload_rejected_before_read() {
    for code in [ResponseCode::Ok, ResponseCode::Pong, ResponseCode::Nil] {
        assert!(Response::decode(code, &[1]).is_err());
        let mut reader = &[0, 0, 0, 1, code as u8][..];
        assert_eq!(
            read_response(&mut reader).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
}

#[test]
fn truncated_header_or_payload() {
    let frame = Response::Value(vec![1, 2, 3]).encode().unwrap();
    for len in 1..frame.len() {
        assert_eq!(
            read_response(&mut &frame[..len]).unwrap_err().kind(),
            ErrorKind::UnexpectedEof
        );
    }
}

#[test]
fn oversized_payload_rejected_before_read() {
    // 128 MiB + 1
    let mut reader = &[8, 0, 0, 1, 0x82][..];
    assert_eq!(
        read_response(&mut reader).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn clean_eof() {
    assert_eq!(read_response(&mut &[][..]).unwrap(), None);
}

#[test]
fn partial_reads() {
    struct OneByte<'a>(&'a [u8]);

    impl Read for OneByte<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let len = buf.len().min(1);
            self.0.read(&mut buf[..len])
        }
    }

    let response = Response::Value(vec![0, 0xff, 0xab]);
    let frame = response.encode().unwrap();
    assert_eq!(read_response(&mut OneByte(&frame)).unwrap(), Some(response));
}
