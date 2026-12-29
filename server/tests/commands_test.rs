use protocol::{Command, Get, Ping, Response, Set};
use server::commands::handle_command;
use server::store::SharedStore;
use std::sync::Arc;

#[test]
fn ping_returns_pong() {
    assert_eq!(
        handle_command(Command::Ping(Ping), &SharedStore::default()),
        Response::Pong
    );
}

#[test]
fn set_and_get_binary_value() {
    let store = SharedStore::default();
    let key = vec![0xff, 0];
    let value = vec![0, 0x80, 0xff];
    let set = Command::Set(Set {
        key: key.clone(),
        value: value.clone(),
    });
    assert_eq!(handle_command(set, &store), Response::Ok);

    let response = handle_command(Command::Get(Get { key }), &store);
    assert!(store.try_write().is_ok());
    assert_eq!(response, Response::Value(value));
}

#[test]
fn missing_key_returns_nil() {
    let get = Command::Get(Get {
        key: b"missing".to_vec(),
    });
    assert_eq!(handle_command(get, &SharedStore::default()), Response::Nil);
}

#[test]
fn poisoned_store_returns_errors() {
    let store = SharedStore::default();
    let shared = Arc::clone(&store);
    let result = std::thread::spawn(move || {
        let _guard = shared.write().unwrap();
        panic!("poison the store");
    })
    .join();
    assert!(result.is_err());

    let key = b"name".to_vec();
    let set = Command::Set(Set {
        key: key.clone(),
        value: Vec::new(),
    });
    let get = Command::Get(Get { key });
    assert!(matches!(handle_command(set, &store), Response::Error(_)));
    assert!(matches!(handle_command(get, &store), Response::Error(_)));
}
