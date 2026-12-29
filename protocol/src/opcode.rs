#[derive(Debug, Copy, Clone)]
pub enum Opcode {
    Ping = 0x01,
    Set = 0x02,
    Get = 0x03,
    Del = 0x04,
    Exists = 0x05,
    Expire = 0x06,
}

impl TryFrom<u8> for Opcode {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x01 => Ok(Self::Ping),
            0x02 => Ok(Self::Set),
            0x03 => Ok(Self::Get),
            0x04 => Ok(Self::Del),
            0x05 => Ok(Self::Exists),
            0x06 => Ok(Self::Expire),
            _ => Err(value),
        }
    }
}
