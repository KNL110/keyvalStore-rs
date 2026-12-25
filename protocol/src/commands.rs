use crate::opcode::Opcode;
use crate::utils::match_command;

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
    pub fn opcode(&self) -> Opcode {
        match self {
            Self::Ping(_) => Opcode::Ping,
            Self::Set(_) => Opcode::Set,
            Self::Get(_) => Opcode::Get,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut buffer = Vec::new();

        buffer.push(self.opcode() as u8);
        match_command(self, &mut buffer);
        buffer
    }
}
