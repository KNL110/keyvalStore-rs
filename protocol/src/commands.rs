use crate::header::{HEADER_SIZE, Header};
use crate::opcode::Opcode;
use crate::utils::{decode_command, encode_command};
use std::io;

#[derive(Debug)]
pub struct Ping;

#[derive(Debug)]
pub struct Set {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

#[derive(Debug)]
pub struct Get {
    pub key: Vec<u8>,
}

#[derive(Debug)]
pub enum Command {
    Ping(Ping),
    Set(Set),
    Get(Get),
}

impl Command {
    pub fn to_opcode(&self) -> Opcode {
        match self {
            Self::Ping(_) => Opcode::Ping,
            Self::Set(_) => Opcode::Set,
            Self::Get(_) => Opcode::Get,
        }
    }

    pub fn from_opcode(opcode: Opcode) -> Option<Self> {
        match opcode {
            Opcode::Ping => Some(Self::Ping(Ping)),
            Opcode::Set => Some(Self::Set(Set {
                key: Vec::new(),
                value: Vec::new(),
            })),
            Opcode::Get => Some(Self::Get(Get { key: Vec::new() })),
            _ => None,
        }
    }

    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let mut buffer = vec![0; HEADER_SIZE];
        encode_command(self, &mut buffer)?;

        let header = Header {
            payload_size: u32::try_from(buffer.len() - HEADER_SIZE)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Payload too large"))?,
            opcode: self.to_opcode(),
        };
        buffer[..HEADER_SIZE].copy_from_slice(&header.encode());
        Ok(buffer)
    }

    pub fn decode(opcode: Opcode, data: &[u8]) -> io::Result<Self> {
        let mut cmd = Self::from_opcode(opcode)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Unsupported command"))?;

        decode_command(&mut cmd, data)?;

        Ok(cmd)
    }
}
