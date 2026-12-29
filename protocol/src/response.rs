use crate::header::{HEADER_SIZE, MAX_PAYLOAD_SIZE, encode_header, read_header};
use std::io::{self, Read};

#[derive(Debug, PartialEq, Eq)]
pub enum Response {
    Ok,
    Pong,
    Value(Vec<u8>),
    Nil,
    Error(String),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum ResponseCode {
    Ok = 0x80,
    Pong = 0x81,
    Value = 0x82,
    Nil = 0x83,
    Error = 0x84,
}

impl TryFrom<u8> for ResponseCode {
    type Error = io::Error;

    fn try_from(code: u8) -> io::Result<Self> {
        match code {
            0x80 => Ok(Self::Ok),
            0x81 => Ok(Self::Pong),
            0x82 => Ok(Self::Value),
            0x83 => Ok(Self::Nil),
            0x84 => Ok(Self::Error),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid response code",
            )),
        }
    }
}

impl ResponseCode {
    fn validate_size(self, size: usize) -> io::Result<()> {
        if size > MAX_PAYLOAD_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Response too large",
            ));
        }
        if size != 0 && matches!(self, Self::Ok | Self::Pong | Self::Nil) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unexpected response payload",
            ));
        }
        Ok(())
    }
}

impl Response {
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let (code, payload): (_, &[u8]) = match self {
            Self::Ok => (ResponseCode::Ok, &[]),
            Self::Pong => (ResponseCode::Pong, &[]),
            Self::Value(value) => (ResponseCode::Value, value),
            Self::Nil => (ResponseCode::Nil, &[]),
            Self::Error(message) => (ResponseCode::Error, message.as_bytes()),
        };

        code.validate_size(payload.len())?;
        let size = u32::try_from(payload.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Response too large"))?;
        let mut buffer = Vec::with_capacity(HEADER_SIZE + payload.len());
        buffer.extend_from_slice(&encode_header(size, code as u8));
        buffer.extend_from_slice(payload);
        Ok(buffer)
    }

    pub fn decode(code: ResponseCode, payload: &[u8]) -> io::Result<Self> {
        code.validate_size(payload.len())?;
        Self::from_payload(code, payload.to_vec())
    }

    fn from_payload(code: ResponseCode, payload: Vec<u8>) -> io::Result<Self> {
        match code {
            ResponseCode::Ok => Ok(Self::Ok),
            ResponseCode::Pong => Ok(Self::Pong),
            ResponseCode::Value => Ok(Self::Value(payload)),
            ResponseCode::Nil => Ok(Self::Nil),
            ResponseCode::Error => String::from_utf8(payload)
                .map(Self::Error)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        }
    }
}

pub fn read_response(reader: &mut impl Read) -> io::Result<Option<Response>> {
    let Some((size, code)) = read_header(reader)? else {
        return Ok(None);
    };

    let code = ResponseCode::try_from(code)?;
    let size = usize::try_from(size)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Response too large"))?;
    code.validate_size(size)?;

    let mut payload = vec![0; size];
    reader.read_exact(&mut payload)?;
    Response::from_payload(code, payload).map(Some)
}
