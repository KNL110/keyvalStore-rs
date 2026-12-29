use crate::utils::validate_payload_size;
use crate::{Command, Header};
use std::io::{self, Read};

pub fn read_request(reader: &mut impl Read) -> io::Result<Option<Command>> {
    let Some(header) = Header::decode(reader)? else {
        return Ok(None);
    };

    let payload_size = usize::try_from(header.payload_size)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Payload too large"))?;
    validate_payload_size(header.opcode, payload_size)?;

    let mut payload = vec![0; payload_size];
    reader.read_exact(&mut payload)?;
    Command::decode(header.opcode, &payload).map(Some)
}
