use crate::store::SharedStore;
use protocol::{Command, Response};

pub fn handle_command(command: Command, store: &SharedStore) -> Response {
    match command {
        Command::Ping(_) => Response::Pong,
        Command::Set(cmd) => {
            let Ok(mut guard) = store.write() else {
                return Response::Error("Store lock poisoned".into());
            };
            guard.set(cmd.key, cmd.value);
            Response::Ok
        }
        Command::Get(cmd) => {
            let Ok(guard) = store.read() else {
                return Response::Error("Store lock poisoned".into());
            };
            match guard.get(&cmd.key) {
                Some(value) => Response::Value(value.clone()),
                None => Response::Nil,
            }
        }
    }
}
