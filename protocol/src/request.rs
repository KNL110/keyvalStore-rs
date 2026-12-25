use crate::{Command, Header};
use std::io::{self, Read};

const MAX_PAYLOAD_SIZE: usize = 128 * 1024 * 1024;

pub fn read_request(reader: &mut impl Read) -> io::Result<Option<Command>> {
    let header = match Header::decode(reader)? {
        Some(header) => header,
        None => return Ok(None),
    };

    let payload_size = header.payload_size as usize;

    if payload_size > MAX_PAYLOAD_SIZE {
        return Err(
            io::Error::new(io::ErrorKind::InvalidData,"Payload too large")
        );
    }

    let mut payload = vec![0u8; payload_size];

    reader.read_exact(&mut payload)?;

    let command = Command::decode(header.opcode, &payload)?;

    Ok(Some(command))
}