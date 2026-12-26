use crate::store::SharedStore;
use protocol::Command;

pub fn handle_command(command: Command, store: &SharedStore) {
    match command {
        Command::Ping(_) => {
            // Handle PING command
        }
        Command::Set(cmd) => {
            let mut guard = store.write().unwrap();
            guard.set(cmd.key, cmd.value);
        }
        Command::Get(cmd) => {
            let guard = store.read().unwrap();
            if let Some(_value) = guard.get(&cmd.key) {
                // Handl
            }
        }
    }
}
