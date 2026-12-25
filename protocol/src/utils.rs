use std::io::{self, Read};
use crate::{
    Command, Ping, Set, Get
};

const MAX_ARG_SIZE: usize = 1024 * 1024 * 64; // 64 MB

pub fn encode_command(command: &Command, buffer: &mut Vec<u8>) {
    match command {
        Command::Ping(_) => {}

        Command::Get(cmd) => encode_bytes(buffer, &cmd.key),

        Command::Set(cmd) => {
            encode_bytes(buffer, &cmd.key);
            encode_bytes(buffer, &cmd.value);
        }
    }
}

pub fn decode_command(command: &mut Command, data: &[u8]) -> io::Result<()> {
    let mut reader = data;

    match command {
        Command::Ping(_) => {
            *command = Command::Ping(Ping);
        }

        Command::Get(_) => {
            let key = decode_bytes(&mut reader)?;
            *command = Command::Get(Get { key });
        }

        Command::Set(_) => {
            let key = decode_bytes(&mut reader)?;
            let value = decode_bytes(&mut reader)?;
            *command = Command::Set(Set { key, value });
        }
    }
    Ok(())
}

fn encode_bytes(buffer: &mut Vec<u8>, data: &[u8]) {
    let len = data.len() as u32;

    buffer.extend_from_slice(&len.to_be_bytes());
    buffer.extend_from_slice(data);
}


fn decode_bytes(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut len_buffer = [0u8; 4];

    reader.read_exact(&mut len_buffer)?;

    let len = u32::from_be_bytes(len_buffer) as usize;

    if len > MAX_ARG_SIZE {
        return  Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Argument too large"
        ));
    }

    let mut buffer = vec![0u8; len];

    reader.read_exact(&mut buffer)?;

    Ok(buffer)
}
