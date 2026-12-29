use crate::header::MAX_PAYLOAD_SIZE;
use crate::{Command, Opcode};
use std::io::{self, Read};

const MAX_ARG_SIZE: usize = 64 * 1024 * 1024;
const LENGTH_SIZE: usize = size_of::<u32>();

pub(crate) fn validate_payload_size(opcode: Opcode, size: usize) -> io::Result<()> {
    let valid = match opcode {
        Opcode::Ping => size == 0,
        Opcode::Get => (LENGTH_SIZE..=LENGTH_SIZE + MAX_ARG_SIZE).contains(&size),
        Opcode::Set => (2 * LENGTH_SIZE..=MAX_PAYLOAD_SIZE).contains(&size),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unsupported command",
            ));
        }
    };
    if !valid {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid request payload size",
        ));
    }
    Ok(())
}

pub fn encode_command(command: &Command, buffer: &mut Vec<u8>) -> io::Result<()> {
    let args: &[&[u8]] = match command {
        Command::Ping(_) => &[],
        Command::Get(cmd) => &[&cmd.key],
        Command::Set(cmd) => &[&cmd.key, &cmd.value],
    };

    let mut size = 0;
    for arg in args {
        if arg.len() > MAX_ARG_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Argument too large",
            ));
        }
        size += LENGTH_SIZE + arg.len();
    }
    validate_payload_size(command.to_opcode(), size)?;

    buffer.reserve(size);
    for arg in args {
        let len = u32::try_from(arg.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Argument too large"))?;
        buffer.extend_from_slice(&len.to_be_bytes());
        buffer.extend_from_slice(arg);
    }
    Ok(())
}

pub fn decode_command(command: &mut Command, data: &[u8]) -> io::Result<()> {
    validate_payload_size(command.to_opcode(), data.len())?;
    let mut reader = data;

    match command {
        Command::Ping(_) => {}
        Command::Get(cmd) => {
            cmd.key = decode_bytes(&mut reader)?;
        }
        Command::Set(cmd) => {
            cmd.key = decode_bytes(&mut reader)?;
            cmd.value = decode_bytes(&mut reader)?;
        }
    }

    if !reader.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Unexpected trailing bytes",
        ));
    }
    Ok(())
}

fn decode_bytes(reader: &mut &[u8]) -> io::Result<Vec<u8>> {
    let mut len_buffer = [0; LENGTH_SIZE];
    reader.read_exact(&mut len_buffer)?;
    let len = usize::try_from(u32::from_be_bytes(len_buffer))
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Argument too large"))?;

    if len > MAX_ARG_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Argument too large",
        ));
    }

    let (bytes, rest) = reader
        .split_at_checked(len)
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "Incomplete argument"))?;
    *reader = rest;
    Ok(bytes.to_vec())
}
