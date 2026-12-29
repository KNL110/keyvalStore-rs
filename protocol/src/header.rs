use crate::Opcode;
use std::io::{self, Read};

pub const HEADER_SIZE: usize = 5;
pub(crate) const MAX_PAYLOAD_SIZE: usize = 128 * 1024 * 1024;

#[derive(Debug)]
pub struct Header {
    pub payload_size: u32,
    pub opcode: Opcode,
}

impl Header {
    pub fn encode(&self) -> [u8; HEADER_SIZE] {
        encode_header(self.payload_size, self.opcode as u8)
    }

    pub fn decode(reader: &mut impl Read) -> io::Result<Option<Self>> {
        let Some((payload_size, code)) = read_header(reader)? else {
            return Ok(None);
        };

        let opcode = Opcode::try_from(code)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid opcode"))?;

        Ok(Some(Self {
            payload_size,
            opcode,
        }))
    }
}

pub(crate) fn encode_header(payload_size: u32, code: u8) -> [u8; HEADER_SIZE] {
    let mut buffer = [0u8; HEADER_SIZE];
    buffer[..4].copy_from_slice(&payload_size.to_be_bytes());
    buffer[4] = code;
    buffer
}

pub(crate) fn read_header(reader: &mut impl Read) -> io::Result<Option<(u32, u8)>> {
    let mut buffer = [0u8; HEADER_SIZE];

    // Only EOF before the first byte is a clean disconnect.
    loop {
        match reader.read(&mut buffer[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }

    reader.read_exact(&mut buffer[1..])?;
    let [a, b, c, d, code] = buffer;
    Ok(Some((u32::from_be_bytes([a, b, c, d]), code)))
}
