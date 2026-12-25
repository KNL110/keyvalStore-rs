use crate::Command;

pub fn match_command(command: &Command, buffer: &mut Vec<u8>) {
    match command {
        Command::Ping(_) => {}

        Command::Get(cmd) => encode_bytes(buffer, &cmd.key),

        Command::Set(cmd) => {
            encode_bytes(buffer, &cmd.key);
            encode_bytes(buffer, &cmd.value);
        }
    }
}

fn encode_bytes(buffer: &mut Vec<u8>, data: &[u8]) {
    let len = data.len() as u32;

    buffer.extend_from_slice(&len.to_be_bytes());
    buffer.extend_from_slice(data);
}
