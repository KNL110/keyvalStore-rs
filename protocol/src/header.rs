use crate::Opcode;
use std::io::{self, Read};

pub const HEADER_SIZE: usize = 5;

#[derive(Debug)]
pub struct Header {
    pub payload_size: u32,
    pub opcode: Opcode,
}

impl Header {
    pub fn encode(&self) -> [u8; HEADER_SIZE] {
        let mut buffer = [0u8; HEADER_SIZE];

        buffer[..4].copy_from_slice(
            &self.payload_size.to_be_bytes()
        );

        buffer[4] = self.opcode as u8;

        buffer
    }

    pub fn decode(reader: &mut impl Read) -> io::Result<Self> {
        let mut buffer = [0u8; HEADER_SIZE];

        reader.read_exact(&mut buffer)?;

        let payload_size = u32::from_be_bytes(
            buffer[..4].try_into().unwrap()
        );

        let opcode = Opcode::try_from(buffer[4])
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid opcode",
                )
            })?;

        Ok(Self {
            payload_size,
            opcode,
        })
    }
}